mod server_standing;

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use agon_shared::answering::{RequestBodies, ServerError};
use agon_shared::changes::{Change, ChangeEffect};
use agon_shared::clock::Clock;
use agon_shared::encryption::{
    DeviceIdentity, PublicIdentity, RequestSignature,
};
use agon_shared::ids::DeviceId;
use chrono::{DateTime, Utc};
use tokio::sync::watch;

use super::account_setup::{SetupCodeClaim, prepare_setup_code};
use super::audit_log::{AuditEvent, append_audit_event, list_left_out};
use super::devices::keep_last_seen;
use super::events::append_notification;
use super::persistence::{StateStorage, encode_state};
use super::request_ledger::{Presence, RequestLedger};
use super::saved_growth::SavedGrowth;
use super::settings::ServerSettings;
use super::stored_state::StoredState;
use crate::devices::shared::{AuditEntryView, ServerStanding};
use crate::devices::{ReplicaCopyLedger, SetupCode};

pub type SharedServer = Arc<Server>;

const POISONED_STATE: &str = "the server state lock is poisoned";
const POISONED_LEDGER: &str = "the request ledger lock is poisoned";
const POISONED_SETUP_CODE: &str = "the setup code lock is poisoned";

#[derive(Debug)]
pub struct Server {
    state: Mutex<StoredState>,
    request_bodies: RequestBodies,
    request_ledger: Mutex<RequestLedger>,
    saved_growth: Mutex<SavedGrowth>,
    replica_copies: Mutex<ReplicaCopyLedger>,
    setup_code: Mutex<Option<SetupCode>>,
    newly_issued_setup_code: Option<String>,
    identity: DeviceIdentity,
    clock: Arc<dyn Clock>,
    storage: StateStorage,
    settings: ServerSettings,
    latest_sequence: watch::Sender<u64>,
    latest_revision: watch::Sender<u64>,
    accepts_writes: AtomicBool,
}

impl Server {
    pub fn open(
        settings: ServerSettings,
        clock: Arc<dyn Clock>,
    ) -> Result<Self, ServerError> {
        let storage = StateStorage::new(settings.data_directory.clone());
        let identity = storage.load_or_create_identity()?;
        let stored_state = storage.load_state()?;
        let prepared_setup = prepare_setup_code(&storage, &stored_state)?;
        let latest_sequence = watch::Sender::new(stored_state.latest_sequence);
        let latest_revision = watch::Sender::new(stored_state.revision);
        let accepts_writes =
            opens_as_active(&stored_state, &identity.device_id());
        let saved_bytes = encode_state(&stored_state)?.len();
        let mut request_ledger = RequestLedger::default();
        request_ledger.remember(&stored_state.counted_requests);
        Ok(Self {
            state: Mutex::new(stored_state),
            request_bodies: RequestBodies::default(),
            request_ledger: Mutex::new(request_ledger),
            saved_growth: Mutex::new(SavedGrowth::starting_at(saved_bytes)),
            replica_copies: Mutex::new(ReplicaCopyLedger::default()),
            setup_code: Mutex::new(prepared_setup.setup_code),
            newly_issued_setup_code: prepared_setup.newly_issued,
            identity,
            clock,
            storage,
            settings,
            latest_sequence,
            latest_revision,
            accepts_writes: AtomicBool::new(accepts_writes),
        })
    }

    #[must_use]
    pub fn now(&self) -> DateTime<Utc> {
        self.clock.now()
    }

    #[must_use]
    pub fn newly_issued_setup_code(&self) -> Option<&str> {
        self.newly_issued_setup_code.as_deref()
    }

    #[must_use]
    pub fn setup_code_path(&self) -> PathBuf {
        self.storage.setup_code_path()
    }

    pub(crate) fn request_bodies(&self) -> &RequestBodies {
        &self.request_bodies
    }

    pub fn claim_setup_code(
        &self,
        offered_text: &str,
    ) -> Result<SetupCodeClaim<'_>, ServerError> {
        let setup_code = self
            .setup_code
            .lock()
            .map_err(|_| ServerError::Internal(POISONED_SETUP_CODE))?;
        SetupCodeClaim::verify(setup_code, &self.storage, offered_text)
    }

    pub fn read_setup_code(&self) -> Result<Option<String>, ServerError> {
        let setup_code = self
            .setup_code
            .lock()
            .map_err(|_| ServerError::Internal(POISONED_SETUP_CODE))?;
        Ok(setup_code.as_ref().map(SetupCode::display))
    }

    #[must_use]
    pub fn device_id(&self) -> DeviceId {
        self.identity.device_id()
    }

    #[must_use]
    pub fn public_identity(&self) -> PublicIdentity {
        self.identity.public_identity()
    }

    pub(crate) const fn identity(&self) -> &DeviceIdentity {
        &self.identity
    }

    #[must_use]
    pub fn settings(&self) -> &ServerSettings {
        &self.settings
    }

    pub fn snapshot_state(&self) -> Result<StoredState, ServerError> {
        let state = self.lock_state()?;
        Ok(state.clone())
    }

    pub fn read<Output>(
        &self,
        reader: impl FnOnce(&StoredState) -> Result<Output, ServerError>,
    ) -> Result<Output, ServerError> {
        let state = self.lock_state()?;
        reader(&state)
    }

    pub fn list_left_out_entries(
        &self,
    ) -> Result<Vec<AuditEntryView>, ServerError> {
        self.read(|state| Ok(list_left_out(state)))
    }

    #[must_use]
    pub fn standing(&self) -> ServerStanding {
        if self.accepts_writes.load(Ordering::SeqCst) {
            return ServerStanding::Active;
        }
        ServerStanding::Backup
    }

    pub fn apply<Outcome>(
        &self,
        acting_device: &DeviceId,
        change: impl FnOnce(
            &mut StoredState,
            DateTime<Utc>,
        ) -> Result<Change<Outcome>, ServerError>,
    ) -> Result<Outcome, ServerError> {
        let state = self.lock_state()?;
        if self.standing() == ServerStanding::Backup {
            return Err(ServerError::NotActive);
        }
        self.apply_locked(state, acting_device, change)
    }

    fn apply_locked<Outcome>(
        &self,
        state: MutexGuard<'_, StoredState>,
        acting_device: &DeviceId,
        change: impl FnOnce(
            &mut StoredState,
            DateTime<Utc>,
        ) -> Result<Change<Outcome>, ServerError>,
    ) -> Result<Outcome, ServerError> {
        let now = self.clock.now();
        let mut draft = state.clone();
        let applied = change(&mut draft, now)?;
        if matches!(applied.effect, ChangeEffect::Discarded) {
            return Ok(applied.outcome);
        }
        if let ChangeEffect::Recorded(record) = applied.effect {
            let audit_event = AuditEvent {
                acting_device,
                text: &record.event_text,
                detail: record.detail,
            };
            append_audit_event(&mut draft, &self.identity, &audit_event, now);
            append_notification(&mut draft, record.topic);
        }
        draft.revision = draft.revision.saturating_add(1);
        draft.counted_requests = self.lock_ledger()?.counted_requests();
        keep_last_seen(&mut draft, &self.presence_snapshot()?);
        let state_bytes = encode_state(&draft)?;
        self.lock_growth()?
            .count(acting_device, state_bytes.len(), now)?;
        self.replace_state(state, draft, &state_bytes)?;
        Ok(applied.outcome)
    }

    fn replace_state(
        &self,
        mut state: MutexGuard<'_, StoredState>,
        replacement: StoredState,
        state_bytes: &[u8],
    ) -> Result<(), ServerError> {
        self.storage.save_encoded_state(state_bytes)?;
        self.lock_growth()?.note_size(state_bytes.len());
        let latest_sequence = replacement.latest_sequence;
        let latest_revision = replacement.revision;
        *state = replacement;
        self.latest_sequence.send_replace(latest_sequence);
        self.latest_revision.send_replace(latest_revision);
        Ok(())
    }

    #[must_use]
    pub fn subscribe_to_changes(&self) -> watch::Receiver<u64> {
        self.latest_sequence.subscribe()
    }

    #[must_use]
    pub fn subscribe_to_revisions(&self) -> watch::Receiver<u64> {
        self.latest_revision.subscribe()
    }

    pub fn admit_request(
        &self,
        request_signature: &RequestSignature,
        now: DateTime<Utc>,
    ) -> Result<(), ServerError> {
        self.lock_ledger()?.admit(request_signature, now)
    }

    pub fn presence_snapshot(&self) -> Result<Presence, ServerError> {
        Ok(self.lock_ledger()?.presence())
    }

    pub fn note_working_runner(
        &self,
        runner_id: &DeviceId,
    ) -> Result<(), ServerError> {
        let now = self.now();
        self.lock_ledger()?.note_working_runner(runner_id, now);
        Ok(())
    }

    pub fn working_runners(&self) -> Result<Presence, ServerError> {
        Ok(self.lock_ledger()?.working_runners())
    }

    fn lock_ledger(
        &self,
    ) -> Result<MutexGuard<'_, RequestLedger>, ServerError> {
        self.request_ledger
            .lock()
            .map_err(|_| ServerError::Internal(POISONED_LEDGER))
    }

    fn lock_growth(&self) -> Result<MutexGuard<'_, SavedGrowth>, ServerError> {
        self.saved_growth
            .lock()
            .map_err(|_| ServerError::Internal(POISONED_LEDGER))
    }

    fn lock_state(&self) -> Result<MutexGuard<'_, StoredState>, ServerError> {
        self.state
            .lock()
            .map_err(|_| ServerError::Internal(POISONED_STATE))
    }
}

fn opens_as_active(state: &StoredState, server_id: &DeviceId) -> bool {
    let group = &state.server_group;
    match group.active_server_id() {
        None => true,
        Some(active_server_id) => {
            active_server_id == server_id && !group.has_backups()
        }
    }
}
