use crate::agents::shared::{
    AgentPlace, AgentSandbox, choose_place, find_sandbox_place,
};
use crate::workflows::StepLimits;

#[must_use]
pub fn choose_sandbox(
    sandboxes: &[AgentSandbox],
    wanted: Option<AgentPlace>,
) -> Option<&AgentSandbox> {
    let offers: Vec<AgentPlace> = sandboxes
        .iter()
        .filter_map(|sandbox| find_sandbox_place(sandbox.kind))
        .collect();
    let chosen_place = choose_place(&offers, wanted)?;
    sandboxes
        .iter()
        .find(|sandbox| find_sandbox_place(sandbox.kind) == Some(chosen_place))
}

#[must_use]
pub fn open_sandbox_for_step(
    sandbox: &AgentSandbox,
    limits: &StepLimits,
) -> AgentSandbox {
    let mut allowed_hosts = sandbox.allowed_hosts.clone();
    allowed_hosts.extend(limits.allowed_hosts.iter().cloned());
    AgentSandbox {
        allowed_hosts,
        ..sandbox.clone()
    }
}
