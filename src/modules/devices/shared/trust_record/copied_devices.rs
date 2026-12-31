use std::collections::BTreeSet;

use super::TrustRecord;
use crate::devices::shared::Device;

impl TrustRecord {
    #[must_use]
    pub fn judge_copied(&self, copied: Vec<Device>) -> Vec<Device> {
        let mut regardless_of_removals = Self {
            removed: BTreeSet::new(),
            ..self.clone()
        };
        regardless_of_removals.learn_grants(&copied);

        let mut judged = Vec::new();
        for device in copied {
            let ever_proven = regardless_of_removals.restore_proven(&device);
            let proven = if device.revoked {
                ever_proven.clone()
            } else {
                self.restore_proven(&device)
            };
            judged.push(proven.unwrap_or_else(|| {
                withdraw_approval(device, ever_proven.is_some())
            }));
        }
        judged
    }

    fn restore_proven(&self, copied: &Device) -> Option<Device> {
        let known = self.proven.get(&copied.id)?;
        let restored = Device {
            role: known.role,
            grant: Some(known.grant.clone()),
            ..copied.clone()
        };
        self.is_proven(&restored).then_some(restored)
    }
}

fn withdraw_approval(device: Device, was_let_in_once: bool) -> Device {
    let approver = device.approved_by.unwrap_or_else(|| device.id.clone());
    Device {
        approved_by: Some(approver),
        grant: None,
        peer_address: device.peer_address.filter(|_| was_let_in_once),
        ..device
    }
}
