use std::collections::BTreeSet;
use std::env;
use std::path::Path;
use std::thread;

use crate::agents::shared::{ENGINE_PROGRAM, SandboxSettings};
use crate::tasks::RunnerSettings;

const SEARCH_PATH_VARIABLE: &str = "PATH";
const XCODE_PROGRAM: &str = "xcodebuild";
const PROBED_PROGRAMS: [&str; 2] = [XCODE_PROGRAM, ENGINE_PROGRAM];
const XCODE_LABEL: &str = "xcode";
const SYSTEM_LABELS: [(&str, &str); 1] = [("macos", "mac")];
const PROCESSOR_LABELS: [(&str, &str); 2] =
    [("aarch64", "arm64"), ("x86_64", "x64")];
const PROCESSORS_PER_SLOT: usize = 2;
const FEWEST_SLOTS: u32 = 1;
const DEFAULT_IMAGE: &str = "agon-agents:sandbox-1";
#[cfg(unix)]
const ANY_EXECUTE_BITS: u32 = 0o111;
pub const DEFAULT_ALLOWED_HOSTS: [&str; 8] = [
    "api.anthropic.com",
    "api.openai.com",
    "github.com",
    "claude.ai",
    "platform.claude.com",
    "console.anthropic.com",
    "chatgpt.com",
    "auth.openai.com",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostFacts {
    pub operating_system: String,
    pub architecture: String,
    pub processor_count: usize,
    pub programs_found: BTreeSet<String>,
}

#[must_use]
pub fn read_host_facts() -> HostFacts {
    let processor_count =
        thread::available_parallelism().map_or(1, std::num::NonZero::get);
    let mut programs_found = BTreeSet::new();
    for program in PROBED_PROGRAMS {
        if is_program_on_path(program) {
            programs_found.insert(program.to_owned());
        }
    }
    HostFacts {
        operating_system: env::consts::OS.to_owned(),
        architecture: env::consts::ARCH.to_owned(),
        processor_count,
        programs_found,
    }
}

#[must_use]
pub fn detect_runner_settings(facts: &HostFacts) -> RunnerSettings {
    let half_of_processors = facts.processor_count / PROCESSORS_PER_SLOT;
    let slot_capacity = u32::try_from(half_of_processors)
        .unwrap_or(u32::MAX)
        .max(FEWEST_SLOTS);
    RunnerSettings {
        labels: describe_labels(facts),
        slot_capacity,
        sandbox: detect_sandbox(),
        clone_url_template: None,
        passed_environment: Vec::new(),
    }
}

fn describe_labels(facts: &HostFacts) -> Vec<String> {
    let mut candidates = vec![
        translate(&facts.operating_system, &SYSTEM_LABELS),
        translate(&facts.architecture, &PROCESSOR_LABELS),
    ];
    if facts.programs_found.contains(XCODE_PROGRAM) {
        candidates.push(XCODE_LABEL.to_owned());
    }
    let mut labels = Vec::new();
    for candidate in candidates {
        if !labels.contains(&candidate) {
            labels.push(candidate);
        }
    }
    labels
}

fn translate(name: &str, translations: &[(&str, &str)]) -> String {
    let translated = translations
        .iter()
        .find(|(original, _label)| *original == name)
        .map_or(name, |(_original, label)| label);
    translated.to_owned()
}

#[must_use]
pub fn choose_local_image(sandbox: SandboxSettings) -> String {
    match sandbox {
        SandboxSettings::LocalProcess => DEFAULT_IMAGE.to_owned(),
        SandboxSettings::Container { image, .. } => image,
    }
}

#[must_use]
pub fn detect_sandbox() -> SandboxSettings {
    SandboxSettings::Container {
        image: DEFAULT_IMAGE.to_owned(),
        allowed_hosts: DEFAULT_ALLOWED_HOSTS.map(str::to_owned).to_vec(),
    }
}

pub fn is_program_on_path(program: &str) -> bool {
    let Some(search_path) = env::var_os(SEARCH_PATH_VARIABLE) else {
        return false;
    };
    env::split_paths(&search_path)
        .any(|folder| is_executable_file(&folder.join(program)))
}

#[cfg(unix)]
fn is_executable_file(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;

    path.metadata().is_ok_and(|metadata| {
        metadata.is_file()
            && metadata.permissions().mode() & ANY_EXECUTE_BITS != 0
    })
}

#[cfg(not(unix))]
fn is_executable_file(path: &Path) -> bool {
    path.is_file()
}
