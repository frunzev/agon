use serde::{Deserialize, Serialize};

use super::sandbox_kind::SandboxKind;

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum AgentPlace {
    LocalProcess,
    Container,
}

#[must_use]
pub fn choose_place(
    offers: &[AgentPlace],
    wanted: Option<AgentPlace>,
) -> Option<AgentPlace> {
    let preferred_places = [wanted, Some(AgentPlace::Container)];
    for place in preferred_places.into_iter().flatten() {
        if offers.contains(&place) {
            return Some(place);
        }
    }
    if wanted.is_some() {
        return None;
    }
    offers.first().copied()
}

#[must_use]
pub fn find_sandbox_place(kind: SandboxKind) -> Option<AgentPlace> {
    match kind {
        SandboxKind::LocalProcess => Some(AgentPlace::LocalProcess),
        SandboxKind::Container => Some(AgentPlace::Container),
        SandboxKind::MicroVirtualMachine => None,
    }
}
