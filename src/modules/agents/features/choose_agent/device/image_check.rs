use std::io::ErrorKind;

use crate::agents::shared::{
    SandboxEngine, SandboxSettings, ensure_valid_image, is_prepared,
    start_engine,
};

const NOT_SET_UP: &str = "The sandbox of the agents is not set up yet. Set \
    up the sandbox once, then agents can work in it.";
const NOT_INSTALLED: &str = "Docker Sandboxes is not installed, so no agent \
    can work here. On a Mac, run \"brew trust docker/tap\" and \"brew \
    install docker/tap/sbx\" once in the terminal, then set up the sandbox.";
const INTEL_MAC: &str = "The sandbox of the agents needs a Mac with an \
    Apple chip, so no agent can work here.";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SandboxReadiness {
    Ready,
    NotSetUp,
    NotInstalled,
    Failed(String),
}

pub fn describe_sandbox_problem(
    sandbox: &SandboxSettings,
    probe: &dyn Fn(&str) -> SandboxReadiness,
) -> Option<String> {
    let SandboxSettings::Container { image, .. } = sandbox else {
        return None;
    };
    if let Err(problem) = ensure_valid_image(image) {
        return Some(problem.to_string());
    }
    match probe(image) {
        SandboxReadiness::Ready => None,
        SandboxReadiness::NotSetUp => Some(NOT_SET_UP.to_owned()),
        SandboxReadiness::NotInstalled => {
            let is_intel_mac =
                cfg!(all(target_os = "macos", target_arch = "x86_64"));
            let problem = if is_intel_mac {
                INTEL_MAC
            } else {
                NOT_INSTALLED
            };
            Some(problem.to_owned())
        }
        SandboxReadiness::Failed(reason) => Some(format!(
            "The sandbox of the agents does not work, so no agent can work \
             here: {reason}"
        )),
    }
}

pub async fn probe_sandbox(engine: &SandboxEngine) -> SandboxReadiness {
    let started = start_engine(engine).await;
    let prepared = match started {
        Ok(()) => is_prepared(engine).await,
        Err(problem) if problem.kind() == ErrorKind::NotFound => {
            return SandboxReadiness::NotInstalled;
        }
        Err(problem) => Err(problem),
    };
    match prepared {
        Ok(true) => SandboxReadiness::Ready,
        Ok(false) => SandboxReadiness::NotSetUp,
        Err(problem) => SandboxReadiness::Failed(problem.to_string()),
    }
}
