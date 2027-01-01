use std::io::Error;
use std::time::Duration;

use crate::agents::shared::{
    CallLimits, MachineRemovals, SandboxEngine, SandboxMachine, call_engine,
    call_engine_with_input, choose_local_image, ensure_valid_image,
    name_builder_sandbox,
};
use crate::devices::{Node, NodeError};

const INSTALLING_SCRIPT: &str = include_str!("install_agents.sh");
const BUILDER_HOSTS: [&str; 2] = ["nodejs.org", "registry.npmjs.org"];
const BUILD_LIMIT: Duration = Duration::from_mins(30);

pub(crate) async fn build_runner_image(node: &Node) -> Result<(), NodeError> {
    let settings = node
        .runner_state()
        .settings_in_effect()
        .ok_or(NodeError::RunnerUnavailable)?;
    let image = choose_local_image(settings.sandbox);
    let engine = SandboxEngine::of_runner(node.data_directory(), image);
    prepare_sandbox(&engine).await
}

pub async fn prepare_sandbox(engine: &SandboxEngine) -> Result<(), NodeError> {
    let removals = MachineRemovals::default();
    let prepared = prepare_with_builder(engine, &removals).await;
    removals.wait_until_done().await;
    prepared.map_err(|problem| NodeError::ImageNotBuilt(problem.to_string()))
}

async fn prepare_with_builder(
    engine: &SandboxEngine,
    removals: &MachineRemovals,
) -> Result<(), Error> {
    ensure_valid_image(&engine.image).map_err(Error::other)?;
    let builder_engine = SandboxEngine {
        image: String::new(),
        ..engine.clone()
    };
    let builder = SandboxMachine::create(
        &builder_engine,
        name_builder_sandbox(),
        &BUILDER_HOSTS.map(str::to_owned),
        removals,
    )
    .await?;
    let limits = CallLimits {
        time: BUILD_LIMIT,
        ..CallLimits::default()
    };
    let installing =
        engine.describe_script(builder.name(), INSTALLING_SCRIPT, &[]);
    call_engine_with_input(&installing, &[], limits).await?;
    call_engine(&engine.describe_stop(builder.name())).await?;
    let saving = ["template", "save", builder.name(), &engine.image];
    let saving = engine.describe_words(&saving);
    call_engine_with_input(&saving, &[], limits).await?;
    Ok(())
}
