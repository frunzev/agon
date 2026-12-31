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
    let Some(wanted_place) = wanted else {
        return offers.first().copied();
    };
    if offers.contains(&wanted_place) {
        return Some(wanted_place);
    }
    offers
        .contains(&AgentPlace::Container)
        .then_some(AgentPlace::Container)
}

#[must_use]
pub fn find_sandbox_place(kind: SandboxKind) -> Option<AgentPlace> {
    match kind {
        SandboxKind::LocalProcess => Some(AgentPlace::LocalProcess),
        SandboxKind::Container => Some(AgentPlace::Container),
        SandboxKind::MicroVirtualMachine => None,
    }
}
