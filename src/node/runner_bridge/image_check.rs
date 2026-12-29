use std::collections::BTreeMap;
use std::time::Duration;

use orchestration_hub::command_specification::CommandSpecification;
use orchestration_hub::program_questions::{ProgramAnswer, ask_program};
use orchestration_hub::sandbox::ensure_valid_image;

use crate::runner_settings::{ContainerEngineChoice, SandboxSettings};

pub(crate) const ENGINE_ANSWER_LIMIT: Duration = Duration::from_secs(5);
const DOCKER_PROGRAM: &str = "docker";
const PODMAN_PROGRAM: &str = "podman";
const DOCKER_NAME: &str = "Docker";
const PODMAN_NAME: &str = "Podman";
const INFO_SUBCOMMAND: &str = "info";
const IMAGE_SUBCOMMAND: &str = "image";
const INSPECT_SUBCOMMAND: &str = "inspect";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImageProbeOutcome {
    Present,
    Missing,
    EngineStopped,
    EngineFailed(String),
}

pub fn describe_image_problem(
    sandbox: &SandboxSettings,
    probe: &dyn Fn(&str, &str) -> ImageProbeOutcome,
) -> Option<String> {
    let SandboxSettings::Container { engine, image, .. } = sandbox else {
        return None;
    };
    if ensure_valid_image(image).is_err() {
        return Some(format!("The runner image name {image:?} is not valid"));
    }
    let engine_name = name_engine(*engine);
    match probe(name_engine_program(*engine), image) {
        ImageProbeOutcome::Present => None,
        ImageProbeOutcome::Missing => Some(format!(
            "{engine_name} is missing the image agents run in. Ask Agon to \
             build it, or let agents run without {engine_name}."
        )),
        ImageProbeOutcome::EngineStopped => Some(format!(
            "{engine_name} is not running — start {engine_name} and wait \
             until it is ready"
        )),
        ImageProbeOutcome::EngineFailed(reason) => Some(format!(
            "{engine_name} could not be run ({reason}) — install \
             {engine_name}"
        )),
    }
}

#[must_use]
pub fn probe_local_image(
    engine_program: &str,
    image: &str,
) -> ImageProbeOutcome {
    let engine_check = run_quietly(engine_program, &[INFO_SUBCOMMAND]);
    match engine_check {
        Ok(Some(answer)) if answer.has_succeeded => {}
        Ok(_) => return ImageProbeOutcome::EngineStopped,
        Err(problem) => return ImageProbeOutcome::EngineFailed(problem),
    }

    let image_arguments = [IMAGE_SUBCOMMAND, INSPECT_SUBCOMMAND, image];
    match run_quietly(engine_program, &image_arguments) {
        Ok(Some(answer)) if answer.has_succeeded => ImageProbeOutcome::Present,
        Ok(Some(_)) => ImageProbeOutcome::Missing,
        Ok(None) => ImageProbeOutcome::EngineStopped,
        Err(problem) => ImageProbeOutcome::EngineFailed(problem),
    }
}

fn run_quietly(
    engine_program: &str,
    arguments: &[&str],
) -> Result<Option<ProgramAnswer>, String> {
    let question = CommandSpecification {
        program: engine_program.to_owned(),
        arguments: arguments.iter().map(ToString::to_string).collect(),
        environment: BTreeMap::new(),
        working_directory: None,
    };
    ask_program(&question, ENGINE_ANSWER_LIMIT)
        .map_err(|problem| problem.to_string())
}

pub(super) fn name_engine_program(
    engine: ContainerEngineChoice,
) -> &'static str {
    match engine {
        ContainerEngineChoice::Docker => DOCKER_PROGRAM,
        ContainerEngineChoice::Podman => PODMAN_PROGRAM,
    }
}

pub(crate) fn name_engine(engine: ContainerEngineChoice) -> &'static str {
    match engine {
        ContainerEngineChoice::Docker => DOCKER_NAME,
        ContainerEngineChoice::Podman => PODMAN_NAME,
    }
}
