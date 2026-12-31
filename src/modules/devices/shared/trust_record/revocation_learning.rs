use std::collections::BTreeSet;

use agon_shared::encryption::device_id_for;
use agon_shared::ids::DeviceId;

use super::TrustRecord;
use crate::devices::shared::{Device, SignedRevocation};

impl TrustRecord {
    pub fn accept_revocations(
        &mut self,
        own_id: &DeviceId,
        revocations: &[SignedRevocation],
    ) {
        for revocation in self.list_proven_revocations(own_id, revocations) {
            self.remove(&revocation.device_id);
            self.forget_hidden_devices(own_id, revocation);
        }
    }

    pub fn forget_own_removal(&mut self, own_id: &DeviceId) {
        self.removed.remove(own_id);
    }

    #[must_use]
    pub fn list_kept_devices(
        &self,
        leaving_id: &DeviceId,
    ) -> BTreeSet<DeviceId> {
        let known_ids = self.proven.keys();
        known_ids
            .filter(|known_id| {
                *known_id != leaving_id && !self.is_removed(known_id)
            })
            .cloned()
            .collect()
    }

    fn forget_hidden_devices(
        &mut self,
        own_id: &DeviceId,
        revocation: &SignedRevocation,
    ) {
        let Some(kept_devices) = &revocation.kept_devices else {
            return;
        };
        let revoker_id = &revocation.revoked_by;
        let mut let_in_by = vec![revocation.device_id.clone()];
        while let Some(approver_id) = let_in_by.pop() {
            let hidden_ids: Vec<DeviceId> = self
                .list_let_in_by(&approver_id)
                .filter(|hidden_id| {
                    *hidden_id != own_id
                        && *hidden_id != revoker_id
                        && *hidden_id != &approver_id
                        && !kept_devices.contains(hidden_id)
                        && !self.is_removed(hidden_id)
                })
                .cloned()
                .collect();
            for hidden_id in hidden_ids {
                self.proven.remove(&hidden_id);
                let_in_by.push(hidden_id);
            }
        }
    }

    fn list_let_in_by(
        &self,
        approver_id: &DeviceId,
    ) -> impl Iterator<Item = &DeviceId> {
        self.proven.iter().filter_map(move |(device_id, known)| {
            let approver_key = &known.grant.approver_signing_public_key;
            (device_id_for(approver_key) == *approver_id).then_some(device_id)
        })
    }

    pub fn learn_revocations(
        &mut self,
        own_id: &DeviceId,
        listed: &[Device],
        revocations: &[SignedRevocation],
    ) {
        loop {
            self.accept_revocations(own_id, revocations);
            let mut learned = self.clone();
            learned.learn_grants(listed);

            let mut independently_revoked =
                learned.list_proven_revocations(own_id, revocations);
            independently_revoked.retain(|revocation| {
                !self.is_removed(&revocation.device_id)
                    && !learned.owes_revoker_to_revoked(self, revocation)
            });
            if independently_revoked.is_empty() {
                learned.accept_revocations(own_id, revocations);
                *self = learned;
                return;
            }
            for revocation in independently_revoked {
                self.remove(&revocation.device_id);
            }
        }
    }

    fn list_proven_revocations<'listed>(
        &self,
        own_id: &DeviceId,
        revocations: &'listed [SignedRevocation],
    ) -> Vec<&'listed SignedRevocation> {
        let mut proven_revocations = Vec::new();
        for revocation in revocations {
            let revoker_key = self.find_client_key(&revocation.revoked_by);
            let is_proven =
                revoker_key.is_some_and(|key| revocation.is_signed_with(key));
            if is_proven && &revocation.device_id != own_id {
                proven_revocations.push(revocation);
            }
        }
        proven_revocations
    }

    fn owes_revoker_to_revoked(
        &self,
        earlier: &Self,
        revocation: &SignedRevocation,
    ) -> bool {
        let mut passed = BTreeSet::new();
        let mut current = revocation.revoked_by.clone();
        while !earlier.proven.contains_key(&current) {
            let Some(known) = self.proven.get(&current) else {
                return true;
            };
            let approver =
                device_id_for(&known.grant.approver_signing_public_key);
            let is_circle = !passed.insert(current);
            if is_circle || approver == revocation.device_id {
                return true;
            }
            current = approver;
        }
        false
    }
}
