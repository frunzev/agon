use std::io::Error;
use std::time::Duration;

use super::engine_calls::{CallLimits, call_engine, call_engine_with_input};
use crate::agents::shared::{SandboxEngine, holds_template};

const CREATION_LIMIT: Duration = Duration::from_mins(30);
const NOT_SET_UP: &str = "the sandbox of the agents is not set up yet";

pub(super) async fn create_machine(
    engine: &SandboxEngine,
    name: &str,
) -> Result<(), Error> {
    let creation = engine.describe_creation(name);
    let limits = CallLimits {
        time: CREATION_LIMIT,
        ..CallLimits::default()
    };
    let created = call_engine_with_input(&creation, &[], limits).await;
    let Err(problem) = created else {
        return Ok(());
    };
    let needs_template = !engine.image.is_empty();
    if needs_template && matches!(is_prepared(engine).await, Ok(false)) {
        return Err(Error::other(NOT_SET_UP));
    }
    Err(problem)
}

pub async fn is_prepared(engine: &SandboxEngine) -> Result<bool, Error> {
    let listing = engine.describe_words(&["template", "ls", "--quiet"]);
    let templates = call_engine(&listing).await?;
    Ok(holds_template(&templates, &engine.image))
}
