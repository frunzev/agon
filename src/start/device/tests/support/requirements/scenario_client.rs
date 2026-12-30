use orchestration_requirements::step_pattern::StepCaptures;

use crate::support::requirements::link_steps::require_name;
use crate::support::requirements::link_world::LinkWorld;
use crate::support::requirements::runners_steps::captured;

pub fn require_scenario_client(
    world: &LinkWorld,
    captures: &StepCaptures,
) -> Result<String, String> {
    let client_name = world.client_name.clone().unwrap_or_default();
    require_name(&captured(captures, 0)?, &client_name)?;
    Ok(client_name)
}
