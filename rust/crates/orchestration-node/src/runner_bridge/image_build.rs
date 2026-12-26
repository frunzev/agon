use std::io::Write;
use std::process::{Command, Stdio};

use tokio::task::spawn_blocking;

use super::host_detection::{detect_container_sandbox, read_host_facts};
use super::image_check::name_engine_program;
use crate::node::Node;
use crate::node_error::NodeError;
use crate::runner_settings::SandboxSettings;

const RUNNER_DOCKERFILE: &str =
    include_str!("../../../../../runner-image/Dockerfile");
const BUILD_SUBCOMMAND: &str = "build";
const TAG_OPTION: &str = "--tag";
const DOCKERFILE_FROM_INPUT: &str = "-";
const UNKNOWN_BUILD_PROBLEM: &str = "the build ended without a reason";

pub(crate) async fn build_runner_image(node: &Node) -> Result<(), NodeError> {
    let settings = node
        .runner_state()
        .settings_in_effect()
        .ok_or(NodeError::RunnerUnavailable)?;
    let container = match settings.sandbox {
        SandboxSettings::LocalProcess => {
            detect_container_sandbox(&read_host_facts())
        }
        container @ SandboxSettings::Container { .. } => container,
    };
    let SandboxSettings::Container { engine, image, .. } = container else {
        return Err(NodeError::RunnerUnavailable);
    };

    let engine_program = name_engine_program(engine);
    spawn_blocking(move || build_local_image(engine_program, &image)).await?
}

pub fn build_local_image(
    engine_program: &str,
    image: &str,
) -> Result<(), NodeError> {
    let mut building = Command::new(engine_program)
        .args([BUILD_SUBCOMMAND, TAG_OPTION, image, DOCKERFILE_FROM_INPUT])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|problem| describe_failure(&problem))?;
    let written = building
        .stdin
        .take()
        .map(|mut input| input.write_all(RUNNER_DOCKERFILE.as_bytes()));
    let finished = building
        .wait_with_output()
        .map_err(|problem| describe_failure(&problem))?;
    if !finished.status.success() {
        let report = String::from_utf8_lossy(&finished.stderr);
        return Err(NodeError::ImageNotBuilt(find_last_line(&report)));
    }
    written
        .transpose()
        .map_err(|problem| describe_failure(&problem))?;
    Ok(())
}

fn describe_failure(problem: &std::io::Error) -> NodeError {
    NodeError::ImageNotBuilt(problem.to_string())
}

fn find_last_line(report: &str) -> String {
    let last_line = report.lines().rfind(|line| !line.trim().is_empty());
    last_line.unwrap_or(UNKNOWN_BUILD_PROBLEM).trim().to_owned()
}
