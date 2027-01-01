use std::path::Path;
use std::sync::MutexGuard;
use std::sync::atomic::Ordering;

use agon_shared::answering::ServerError;
use agon_shared::ids::DeviceId;

use super::Server;
use crate::devices::shared::{
    ReplicaCopy, ServerGroup, ServerGroupView, ServerMember, ServerStanding,
    ServerTerm, StateStorage, StoredState, TrustRecord, admit_member,
    decode_stored_state, encode_state, found_group, record_takeover,
};
use crate::devices::{
    ReplicaCopyLedger, SeparateWork, accept_copy, collect_separate_work,
    list_returning_devices, remember_revocations,
};

const POISONED_REPLICA_COPIES: &str = "the replica copy lock is poisoned";

impl Server {
    pub fn seed_replica(
        data_directory: &Path,
        replica_bytes: &[u8],
        source_server_id: &DeviceId,
        trust: &TrustRecord,
    ) -> Result<TrustRecord, ServerError> {
        let storage = StateStorage::new(data_directory.to_path_buf());
        let identity = storage.load_or_create_identity()?;
        let offered = parse_replica(replica_bytes)?;
        let current = StoredState::default();
        let accepted =
            accept_copy(&current, offered, source_server_id, trust)?;
        let lists_this_server = accepted
            .state
            .server_group
            .find_member(&identity.device_id())
            .is_some();
        if !lists_this_server {
            return Err(ServerError::Conflict(
                "the copy does not list this app server".to_owned(),
            ));
        }
        storage.save_state(&accepted.state)?;
        Ok(accepted.trust)
    }

    pub fn install_replica(
        &self,
        replica_bytes: &[u8],
        source_server_id: &DeviceId,
        trust: &TrustRecord,
    ) -> Result<TrustRecord, ServerError> {
        let offered = parse_replica(replica_bytes)?;
        let state = self.lock_state()?;
        if self.standing() == ServerStanding::Active {
            return Err(ServerError::Conflict(
                "an active app server takes no copies".to_owned(),
            ));
        }
        let accepted = accept_copy(&state, offered, source_server_id, trust)?;
        self.lock_ledger()?
            .remember(&accepted.state.counted_requests);
        let state_bytes = encode_state(&accepted.state)?;
        self.replace_state(state, accepted.state, &state_bytes, None)?;
        Ok(accepted.trust)
    }

    pub fn find_separate_work(
        &self,
        replica_bytes: &[u8],
    ) -> Result<Option<SeparateWork>, ServerError> {
        let offered = parse_replica(replica_bytes)?;
        let state = self.lock_state()?;
        let own_server_id = self.device_id();
        let own_term = state.server_group.term.as_ref();
        let offered_term = offered.server_group.term.as_ref();
        let has_led_until_now =
            own_term.is_some_and(|term| term.server_id == own_server_id);
        let is_led_by_another =
            offered_term.is_some_and(|term| term.server_id != own_server_id);
        if !has_led_until_now || !is_led_by_another {
            return Ok(None);
        }
        collect_separate_work(&state, &offered).map(Some)
    }

    pub fn keep_state_aside(&self) -> Result<(), ServerError> {
        self.read(|state| self.storage.keep_state_aside(state))
    }

    pub fn find_returning_devices(
        &self,
        replica_bytes: &[u8],
        trust: &TrustRecord,
    ) -> Result<Vec<DeviceId>, ServerError> {
        let offered = parse_replica(replica_bytes)?;
        let state = self.lock_state()?;
        let remembered = remember_revocations(&state, trust);
        Ok(list_returning_devices(&offered, &remembered))
    }

    pub fn take_over(&self, term: &ServerTerm) -> Result<(), ServerError> {
        self.lead_with(term, None)
    }

    pub fn replace_leader(
        &self,
        term: &ServerTerm,
        removed_leader: &DeviceId,
    ) -> Result<(), ServerError> {
        self.lead_with(term, Some(removed_leader))
    }

    fn lead_with(
        &self,
        term: &ServerTerm,
        removed_leader: Option<&DeviceId>,
    ) -> Result<(), ServerError> {
        let state = self.lock_state()?;
        let server_id = self.device_id();
        self.apply_locked(state, &term.claimed_by, |draft, now| {
            record_takeover(draft, term, &server_id, removed_leader, now)
        })?;
        self.accepts_writes.store(true, Ordering::SeqCst);
        Ok(())
    }

    pub fn step_down(&self) -> Result<(), ServerError> {
        let _state = self.lock_state()?;
        self.accepts_writes.store(false, Ordering::SeqCst);
        Ok(())
    }

    pub fn resume_as_active(&self) -> Result<(), ServerError> {
        let state = self.lock_state()?;
        let names_this_server =
            state.server_group.active_server_id() == Some(&self.device_id());
        if !names_this_server {
            return Err(ServerError::Conflict(
                "the server term names another app server".to_owned(),
            ));
        }
        self.accepts_writes.store(true, Ordering::SeqCst);
        Ok(())
    }

    pub fn found_group(
        &self,
        founder: &ServerMember,
        term: &ServerTerm,
    ) -> Result<ServerGroup, ServerError> {
        let server_id = self.device_id();
        self.apply(&founder.membership.device_id, |state, _now| {
            found_group(state, founder, term, &server_id)
        })
    }

    pub fn register_member(
        &self,
        caller: &DeviceId,
        member: &ServerMember,
    ) -> Result<ServerGroup, ServerError> {
        self.apply(caller, |state, now| {
            admit_member(state, caller, member, now)
        })
    }

    pub fn describe_group(&self) -> Result<ServerGroupView, ServerError> {
        let state = self.lock_state()?;
        let replica_copies = self.lock_replica_copies()?;
        let copies = replica_copies.copies_of_members(&state.server_group);
        Ok(ServerGroupView {
            group: state.server_group.clone(),
            standing: self.standing(),
            revision: state.revision,
            copies,
            offline_devices: state.offline_devices.clone(),
            requested_backups: state.requested_backups.clone(),
            revocations: state.signed_revocations.values().cloned().collect(),
        })
    }

    pub fn record_copy_request(
        &self,
        device_id: &DeviceId,
        verified_revision: u64,
    ) -> Result<(), ServerError> {
        let copy_request = ReplicaCopy {
            device_id: device_id.clone(),
            verified_revision,
            verified_at: self.now(),
        };
        let mut replica_copies = self.lock_replica_copies()?;
        replica_copies.record(copy_request);
        Ok(())
    }

    fn lock_replica_copies(
        &self,
    ) -> Result<MutexGuard<'_, ReplicaCopyLedger>, ServerError> {
        self.replica_copies
            .lock()
            .map_err(|_| ServerError::Internal(POISONED_REPLICA_COPIES))
    }
}

fn parse_replica(replica_bytes: &[u8]) -> Result<StoredState, ServerError> {
    decode_stored_state(replica_bytes).map_err(|problem| {
        ServerError::Invalid(format!("the copy is unreadable: {problem}"))
    })
}
