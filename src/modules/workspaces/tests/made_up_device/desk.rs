use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use agon_modules::workspaces::{
    AccountDevices, AccountServer, AccountUpdates, AccountWorkspaces,
    CreateWorkspaceRequest, DeviceProblem, KeySafe, KeyTrust, OwnKeys,
    ProjectPlaces, RenameWorkspaceRequest, RequestMethod, SealedWorkspaceKey,
    ServerRequest, SharedSkills, TrustedSenders, Workspace, WorkspaceDevice,
    WorkspaceKeyring, WorkspaceProofs,
};
use agon_shared::encryption::{DeviceIdentity, WorkspaceKey, seal_text};
use agon_shared::ids::WorkspaceId;
use agon_shared::policies::{ApprovalPolicy, ProtectedFiles};
use proptest::prelude::TestCaseError;
use tokio::runtime::Builder;

use super::records::{ListedDevice, Records, Trust};
use super::samples::{
    chain_at, describe_device, fail, hand_chain, new_identity,
};

pub const SHARED_SKILL: &str = "write short sentences";
const REFUSAL: &str = "refused";

#[derive(Clone, Debug)]
pub struct MadeUpDesk {
    pub identity: Arc<DeviceIdentity>,
    records: Arc<Mutex<Records>>,
}

#[derive(Debug)]
pub struct MadeUpSession {
    desk: MadeUpDesk,
    keyring: WorkspaceKeyring,
}

impl MadeUpDesk {
    pub fn holding(
        held: &[(WorkspaceId, usize)],
    ) -> Result<Self, TestCaseError> {
        let identity = new_identity()?;
        let mut device = describe_device(&identity);
        let mut sealed_keys = Vec::new();
        let mut workspaces = Vec::new();
        for (workspace_id, generation) in held {
            let chain = chain_at(*generation)?;
            let key = hand_chain(&identity, &identity, *workspace_id, &chain)?;
            device.workspaces.push(*workspace_id);
            let proof = key.membership_proof.clone();
            device.workspace_proofs.insert(*workspace_id, proof);
            sealed_keys.push(key);
            workspaces.push(describe_workspace(*workspace_id, "work"));
        }
        let own_listing = ListedDevice {
            view: device.clone(),
            is_let_in: true,
            is_removed_here: false,
        };
        let records = Records {
            saved: AccountWorkspaces {
                device,
                workspaces,
                sealed_keys,
                needing_new_key: Vec::new(),
                key_revision: 0,
            },
            listed: vec![own_listing],
            trust: Trust::default(),
            refusals: VecDeque::new(),
            requests: Vec::new(),
            reports: Vec::new(),
            project_workspaces: Vec::new(),
            takeovers: 0,
            refreshes: 0,
            is_asked_after_takeover: true,
            hides_new_workspaces: false,
        };
        Ok(Self {
            identity: Arc::new(identity),
            records: Arc::new(Mutex::new(records)),
        })
    }

    pub fn records(&self) -> MutexGuard<'_, Records> {
        self.records.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn list_requests(&self) -> Vec<(RequestMethod, String)> {
        let records = self.records();
        let requests = records.requests.iter();
        requests
            .map(|request| (request.method, request.path.clone()))
            .collect()
    }

    pub fn open_keyring(&self) -> Result<WorkspaceKeyring, DeviceProblem> {
        let keys = self.records().saved.sealed_keys.clone();
        WorkspaceKeyring::open_sealed_keys(&self.identity, &keys)
    }
}

pub fn describe_workspace(id: WorkspaceId, name: &str) -> Workspace {
    Workspace {
        id,
        name: name.to_owned(),
        app_server_address: String::new(),
        approval_policy: ApprovalPolicy::default(),
        protected_files: ProtectedFiles::default(),
        proofs: WorkspaceProofs::default(),
    }
}

pub fn wait_for<Answer>(
    work: impl Future<Output = Answer>,
) -> Result<Answer, TestCaseError> {
    let runtime = Builder::new_current_thread().build().map_err(fail)?;
    Ok(runtime.block_on(work))
}

impl AccountServer for MadeUpSession {
    async fn ask(
        &self,
        request: ServerRequest,
    ) -> Result<Vec<u8>, DeviceProblem> {
        let mut records = self.desk.records();
        records.requests.push(request.clone());
        if let Some(status) = records.refusals.pop_front() {
            return Err(DeviceProblem::ServerRejected {
                status,
                message: REFUSAL.to_owned(),
            });
        }
        match (request.method, request.path.as_str()) {
            (RequestMethod::Get, _) => {
                Ok(serde_json::to_vec(&records.saved.workspaces)?)
            }
            (RequestMethod::Post, "/workspaces") => {
                let created: CreateWorkspaceRequest<Vec<String>> =
                    serde_json::from_slice(&request.body)?;
                let id = created.sealed_workspace_key.workspace_id;
                if !records.hides_new_workspaces {
                    let workspace = describe_workspace(id, &created.name);
                    records.saved.workspaces.push(workspace);
                }
                Ok(Vec::new())
            }
            (RequestMethod::Put, path) if path.ends_with("/name") => {
                let renamed: RenameWorkspaceRequest =
                    serde_json::from_slice(&request.body)?;
                let mut workspace = records.saved.workspaces[0].clone();
                workspace.name = renamed.name;
                Ok(serde_json::to_vec(&workspace)?)
            }
            _ => Ok(Vec::new()),
        }
    }
}

impl AccountDevices for MadeUpSession {
    type Device = ListedDevice;

    async fn list_devices(&self) -> Result<Vec<ListedDevice>, DeviceProblem> {
        Ok(self.desk.records().listed.clone())
    }

    fn keep_proven(
        &self,
        mut listed: Vec<ListedDevice>,
    ) -> Result<Vec<ListedDevice>, DeviceProblem> {
        listed.retain(|device| device.is_let_in);
        for device in &mut listed {
            device.view.is_revoked |= device.is_removed_here;
        }
        Ok(listed)
    }

    fn describe(&self, device: &ListedDevice) -> WorkspaceDevice {
        device.view.clone()
    }
}

impl OwnKeys for MadeUpSession {
    fn identity(&self) -> &DeviceIdentity {
        &self.desk.identity
    }

    fn keyring(&self) -> &WorkspaceKeyring {
        &self.keyring
    }
}

impl SharedSkills for MadeUpSession {
    type Skills = Vec<String>;

    async fn share_skills_with(
        &self,
        workspace_key: &WorkspaceKey,
    ) -> Result<Vec<String>, DeviceProblem> {
        Ok(vec![seal_text(workspace_key, SHARED_SKILL)?])
    }
}

impl ProjectPlaces for MadeUpSession {
    async fn list_project_workspaces(
        &self,
    ) -> Result<Vec<WorkspaceId>, DeviceProblem> {
        Ok(self.desk.records().project_workspaces.clone())
    }
}

impl KeySafe for MadeUpDesk {
    fn load_workspaces(&self) -> Result<AccountWorkspaces, DeviceProblem> {
        Ok(self.records().saved.clone())
    }

    fn save_workspaces(
        &self,
        workspaces: &AccountWorkspaces,
    ) -> Result<(), DeviceProblem> {
        self.records().saved = workspaces.clone();
        Ok(())
    }
}

impl KeyTrust for MadeUpDesk {
    fn read_trusted_senders(
        &self,
    ) -> Result<impl TrustedSenders, DeviceProblem> {
        Ok(self.records().trust.clone())
    }

    fn remember_keys(
        &self,
        held_keys: &[SealedWorkspaceKey],
    ) -> Result<(), DeviceProblem> {
        let mut records = self.records();
        for held in held_keys {
            let newest =
                records.trust.newest.entry(held.workspace_id).or_default();
            *newest = held.generation.max(*newest);
        }
        Ok(())
    }
}

impl AccountUpdates for MadeUpDesk {
    type Session = MadeUpSession;

    fn open_session(&self) -> Result<MadeUpSession, DeviceProblem> {
        Ok(MadeUpSession {
            desk: self.clone(),
            keyring: self.open_keyring()?,
        })
    }

    async fn pause_updates(&self) -> impl Send {}

    async fn take_over_account(
        &self,
        _session: &MadeUpSession,
    ) -> Result<AccountWorkspaces, DeviceProblem> {
        let mut records = self.records();
        records.takeovers += 1;
        if !records.is_asked_after_takeover {
            records.saved.needing_new_key.clear();
        }
        Ok(records.saved.clone())
    }

    async fn refresh_account(
        &self,
        _session: &MadeUpSession,
    ) -> Result<AccountWorkspaces, DeviceProblem> {
        let mut records = self.records();
        records.refreshes += 1;
        Ok(records.saved.clone())
    }

    fn report_unchanged_key(&self, problem: &DeviceProblem) {
        self.records().reports.push(problem.to_string());
    }
}
