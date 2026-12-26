use orchestration_core::agent_place::{AgentPlace, find_sandbox_place};
use orchestration_core::step_limits::StepLimits;

use crate::agent_sandbox::AgentSandbox;

#[must_use]
pub fn choose_sandbox(
    sandboxes: &[AgentSandbox],
    wanted: Option<AgentPlace>,
) -> Option<&AgentSandbox> {
    let Some(wanted_place) = wanted else {
        return sandboxes.first();
    };
    sandboxes
        .iter()
        .find(|sandbox| find_sandbox_place(sandbox.kind) == Some(wanted_place))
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
