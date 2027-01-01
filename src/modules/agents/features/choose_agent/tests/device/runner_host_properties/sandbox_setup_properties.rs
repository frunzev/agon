use std::fs;
use std::path::Path;

use agon_modules::agents::{
    SandboxEngine, SandboxReadiness, SandboxSettings, choose_local_image,
    describe_sandbox_problem, detect_sandbox, holds_template, prepare_sandbox,
    probe_sandbox, stop_engine,
};
use proptest::prelude::*;
use tempfile::TempDir;
use tokio::runtime::Runtime;

use crate::support::property_failure::fail;
use crate::support::simulated_engine::{EngineState, SimulatedEngine};

const SETUP_CASES: u32 = 3;
const PROGRAMS_FOLDER: &str = "programs";
const IMAGE_PATTERN: &str = "[a-z][a-z0-9-]{0,12}(/[a-z]{1,6})?:[a-z0-9]{1,6}";
const BUILDER_SITES: [&str; 2] = ["nodejs.org:443", "registry.npmjs.org:443"];

pub fn any_readiness() -> impl Strategy<Value = SandboxReadiness> {
    prop_oneof![
        Just(SandboxReadiness::Ready),
        Just(SandboxReadiness::NotSetUp),
        Just(SandboxReadiness::NotInstalled),
        "[a-z ]{1,20}".prop_map(SandboxReadiness::Failed),
    ]
}

fn sandbox_with(image: &str) -> SandboxSettings {
    SandboxSettings::Container {
        image: image.to_owned(),
        allowed_hosts: Vec::new(),
    }
}

struct SetupDesk {
    simulated: SimulatedEngine,
    engine: SandboxEngine,
    runtime: Runtime,
    _folders: TempDir,
}

impl SetupDesk {
    fn open(image: &str, state: EngineState) -> Result<Self, TestCaseError> {
        let simulated = SimulatedEngine::in_state(state).map_err(fail)?;
        let folders = TempDir::new().map_err(fail)?;
        let programs = folders.path().join(PROGRAMS_FOLDER);
        fs::create_dir(&programs).map_err(fail)?;
        simulated.install(&programs, None).map_err(fail)?;
        Ok(Self {
            engine: engine_in(folders.path(), image),
            simulated,
            runtime: Runtime::new().map_err(fail)?,
            _folders: folders,
        })
    }

    fn prepare(&self) -> Result<(), String> {
        let preparing = prepare_sandbox(&self.engine);
        let prepared = self.runtime.block_on(preparing);
        prepared.map_err(|problem| problem.to_string())
    }

    fn probe(&self) -> SandboxReadiness {
        self.runtime.block_on(probe_sandbox(&self.engine))
    }
}

impl Drop for SetupDesk {
    fn drop(&mut self) {
        let _stopped = self.runtime.block_on(stop_engine(&self.engine));
    }
}

fn engine_in(folder: &Path, image: &str) -> SandboxEngine {
    let programs = folder.join(PROGRAMS_FOLDER);
    SandboxEngine {
        search_path: Some(programs.display().to_string()),
        ..SandboxEngine::of_runner(folder, image.to_owned())
    }
}

proptest! {
    #[test]
    fn test_describe_sandbox_problem_property_only_a_ready_one_has_none(
        image in IMAGE_PATTERN,
        readiness in any_readiness(),
    ) {
        let problem = describe_sandbox_problem(
            &sandbox_with(&image),
            &|probed_image: &str| {
                assert_eq!(probed_image, image);
                readiness.clone()
            },
        );

        let is_ready = readiness == SandboxReadiness::Ready;
        prop_assert_eq!(problem.is_none(), is_ready);
        if let SandboxReadiness::Failed(reason) = readiness {
            prop_assert!(problem.unwrap_or_default().ends_with(&reason));
        }
    }

    #[test]
    fn test_describe_sandbox_problem_property_the_computer_needs_none(
        readiness in any_readiness(),
    ) {
        let problem = describe_sandbox_problem(
            &SandboxSettings::LocalProcess,
            &|_image: &str| readiness.clone(),
        );

        prop_assert_eq!(problem, None);
    }

    #[test]
    fn test_choose_local_image_property_a_chosen_name_is_kept(
        image in IMAGE_PATTERN,
    ) {
        prop_assert_eq!(choose_local_image(sandbox_with(&image)), image);
    }

    #[test]
    fn test_holds_template_property_finds_exactly_the_wanted_name(
        image in IMAGE_PATTERN,
        other in IMAGE_PATTERN,
        names_registry in any::<bool>(),
    ) {
        let registry = if names_registry { "docker.io/" } else { "" };
        let printed = format!("docker.io/library/first:1\n{registry}{image}\n");

        prop_assert!(holds_template(&printed, &image));
        prop_assert_eq!(holds_template(&printed, &other), other == image);
    }

    #[test]
    fn test_holds_template_property_a_missing_tag_means_latest(
        name in "[a-z][a-z0-9-]{0,12}",
    ) {
        let printed = format!("docker.io/library/{name}:latest\n");

        prop_assert!(holds_template(&printed, &name));
        let other_tag = format!("{name}:2");
        prop_assert!(!holds_template(&printed, &other_tag));
    }
}

#[test]
fn test_choose_local_image_property_agents_on_the_computer_get_the_default() {
    let image = choose_local_image(SandboxSettings::LocalProcess);

    assert_eq!(choose_local_image(detect_sandbox()), image);
}

#[test]
fn test_probe_sandbox_property_a_missing_program_is_told()
-> Result<(), TestCaseError> {
    let folders = TempDir::new().map_err(fail)?;
    let engine = engine_in(folders.path(), "agents:1");
    let runtime = Runtime::new().map_err(fail)?;

    let readiness = runtime.block_on(probe_sandbox(&engine));

    assert_eq!(readiness, SandboxReadiness::NotInstalled);
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SETUP_CASES))]

    #[test]
    fn test_prepare_sandbox_property_the_wanted_one_is_ready_afterwards(
        image in IMAGE_PATTERN,
    ) {
        let desk = SetupDesk::open(&image, EngineState::NotSetUp)?;
        prop_assert_eq!(desk.probe(), SandboxReadiness::NotSetUp);

        prop_assert_eq!(desk.prepare(), Ok(()));

        prop_assert_eq!(desk.probe(), SandboxReadiness::Ready);
        let templates = desk.simulated.list_templates().map_err(fail)?;
        prop_assert_eq!(templates, vec![image]);
        let left = desk.simulated.list_machines().map_err(fail)?;
        prop_assert!(left.is_empty(), "{:?}", left);
        for creation in desk.simulated.read_creations().map_err(fail)? {
            prop_assert_eq!(creation.sites, BUILDER_SITES);
        }
    }

    #[test]
    fn test_prepare_sandbox_property_a_failed_setup_leaves_nothing(
        image in IMAGE_PATTERN,
        exit_code in 1_u8..=255,
    ) {
        let desk = SetupDesk::open(&image, EngineState::NotSetUp)?;
        desk.simulated.let_installing_fail(exit_code).map_err(fail)?;

        let prepared = desk.prepare();

        prop_assert!(prepared.is_err());
        prop_assert_eq!(desk.probe(), SandboxReadiness::NotSetUp);
        let left = desk.simulated.list_machines().map_err(fail)?;
        prop_assert!(left.is_empty(), "{:?}", left);
    }

    #[test]
    fn test_probe_sandbox_property_a_broken_one_says_why(
        image in IMAGE_PATTERN,
    ) {
        let desk = SetupDesk::open(&image, EngineState::Broken)?;

        let readiness = desk.probe();

        let is_told = matches!(
            &readiness,
            SandboxReadiness::Failed(reason) if reason.contains("refuses")
        );
        prop_assert!(is_told, "{:?}", readiness);
    }
}
