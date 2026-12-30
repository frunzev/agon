use std::collections::{BTreeMap, BTreeSet};

use agon_shared::encryption::{SecurityError, device_id_for};
use agon_shared::ids::{DeviceId, WorkspaceId};
use serde::{Deserialize, Serialize};

use super::device_grant::{DeviceGrant, GrantedDevice};
use super::device_grant_signing::verify_device_grant;
use super::device_record::{Device, DeviceRole};
use super::signed_revocation::SignedRevocation;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct ProvenDevice {
    signing_public_key: Vec<u8>,
    role: DeviceRole,
    grant: DeviceGrant,
}

impl ProvenDevice {
    fn granted_by(device: &Device, grant: &DeviceGrant) -> Self {
        Self {
            signing_public_key: device.signing_public_key.clone(),
            role: device.role,
            grant: grant.clone(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrustRecord {
    proven: BTreeMap<DeviceId, ProvenDevice>,
    removed: BTreeSet<DeviceId>,
    #[serde(default)]
    revoked_here: BTreeSet<DeviceId>,
    #[serde(default)]
    newest_key_generations: BTreeMap<WorkspaceId, u64>,
}

impl TrustRecord {
    pub fn begin_with(first: &Device) -> Result<Self, SecurityError> {
        let grant = first.grant.as_ref().filter(|grant| {
            grant.approver_signing_public_key == first.signing_public_key
        });
        let grant = grant.ok_or(SecurityError::SignerMismatch)?;
        if first.role == DeviceRole::Runner || !has_own_identifier(first) {
            return Err(SecurityError::SignerMismatch);
        }
        verify_device_grant(grant, &GrantedDevice::from(first))?;

        let first_device = ProvenDevice::granted_by(first, grant);
        Ok(Self {
            proven: BTreeMap::from([(first.id.clone(), first_device)]),
            removed: BTreeSet::new(),
            revoked_here: BTreeSet::new(),
            newest_key_generations: BTreeMap::new(),
        })
    }

    #[must_use]
    pub fn is_trusted_client(&self, device_id: &DeviceId) -> bool {
        self.find_client_key(device_id).is_some()
    }

    #[must_use]
    pub fn find_client_key(&self, device_id: &DeviceId) -> Option<&[u8]> {
        let known = self.proven.get(device_id)?;
        let is_client = known.role != DeviceRole::Runner;
        let is_trusted = is_client && !self.is_removed(device_id);
        is_trusted.then_some(known.signing_public_key.as_slice())
    }

    #[must_use]
    pub fn is_removed(&self, device_id: &DeviceId) -> bool {
        self.removed.contains(device_id)
    }

    pub fn remove(&mut self, device_id: &DeviceId) {
        self.removed.insert(device_id.clone());
    }

    pub fn revoke_here(&mut self, device_id: &DeviceId) {
        self.remove(device_id);
        self.revoked_here.insert(device_id.clone());
    }

    #[must_use]
    pub fn find_lost_revocations(&self, listed: &[Device]) -> Vec<DeviceId> {
        listed
            .iter()
            .filter(|device| !device.revoked)
            .filter(|device| self.revoked_here.contains(&device.id))
            .map(|device| device.id.clone())
            .collect()
    }

    pub fn remember_key(&mut self, workspace_id: WorkspaceId, seen: u64) {
        let newest = self.newest_key_generations.entry(workspace_id);
        let newest = newest.or_insert(seen);
        *newest = seen.max(*newest);
    }

    #[must_use]
    pub fn is_outdated_key(
        &self,
        workspace_id: WorkspaceId,
        generation: u64,
    ) -> bool {
        self.newest_key_generations
            .get(&workspace_id)
            .is_some_and(|newest| generation < *newest)
    }

    #[must_use]
    pub fn without_own_notes(&self) -> Self {
        Self {
            revoked_here: BTreeSet::new(),
            newest_key_generations: BTreeMap::new(),
            ..self.clone()
        }
    }

    pub fn keep_proven(&mut self, listed: Vec<Device>) -> Vec<Device> {
        for device in &listed {
            if device.revoked {
                self.removed.insert(device.id.clone());
            }
        }
        self.learn_grants(&listed);

        let mut proven_devices = Vec::new();
        for device in listed {
            if self.is_proven(&device) {
                let revoked = self.is_removed(&device.id);
                proven_devices.push(Device { revoked, ..device });
            }
        }
        proven_devices
    }

    pub fn learn_grants(&mut self, listed: &[Device]) {
        while self.learn_from(listed) {}
    }

    pub fn accept_revocations(
        &mut self,
        own_id: &DeviceId,
        revocations: &[SignedRevocation],
    ) {
        let mut revoked_ids = Vec::new();
        for revocation in revocations {
            let revoker_key = self.find_client_key(&revocation.revoked_by);
            let is_proven =
                revoker_key.is_some_and(|key| revocation.is_signed_with(key));
            if is_proven && &revocation.device_id != own_id {
                revoked_ids.push(revocation.device_id.clone());
            }
        }
        for device_id in &revoked_ids {
            self.remove(device_id);
        }
    }

    fn learn_from(&mut self, listed: &[Device]) -> bool {
        let mut has_learned = false;
        for device in listed {
            if let Some(grant) = self.find_new_grant(device) {
                let newly_proven = ProvenDevice::granted_by(device, grant);
                self.proven.insert(device.id.clone(), newly_proven);
                has_learned = true;
            }
        }
        has_learned
    }

    fn find_new_grant<'device>(
        &self,
        device: &'device Device,
    ) -> Option<&'device DeviceGrant> {
        let grant = device.grant.as_ref()?;
        let known = self.proven.get(&device.id);
        let is_newer = known
            .is_none_or(|known| grant.granted_at > known.grant.granted_at);
        let approver = device_id_for(&grant.approver_signing_public_key);
        let is_acceptable = is_newer
            && has_own_identifier(device)
            && self.is_trusted_client(&approver)
            && verify_device_grant(grant, &GrantedDevice::from(device))
                .is_ok();
        is_acceptable.then_some(grant)
    }

    fn is_proven(&self, device: &Device) -> bool {
        let known = self.proven.get(&device.id);
        let is_known_grant = known
            .is_some_and(|known| device.grant.as_ref() == Some(&known.grant));
        is_known_grant
            && known.is_some_and(|known| {
                let granted_device = GrantedDevice::from(device);
                verify_device_grant(&known.grant, &granted_device).is_ok()
            })
    }
}

fn has_own_identifier(device: &Device) -> bool {
    device_id_for(&device.signing_public_key) == device.id
}
