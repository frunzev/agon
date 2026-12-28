use std::io::{self, Write};
use std::path::Path;
use std::process::{Command, Output, Stdio};

use orchestration_hub::command_specification::CommandSpecification;
use orchestration_hub::guarded_git::{
    GitEnvironment, guard_git, guard_git_push,
};
use orchestration_hub::process_supervisor::{
    ProcessExit, SupervisorError, start_process,
};
use proptest::prelude::*;
use proptest::sample::subsequence;

use crate::planted_programs::plant_program;
use crate::process_and_cover_properties::process_support::{
    CaseOutcome, finish_within_time_limit,
};

const ASKING_CASES: u32 = 12;
const KEY_CASES: u32 = 3;
const NO_SHRINKING: u32 = 0;
const KEY_PROGRAM: &str = "ssh-keygen";
const WINDOW_VARIABLES: [&str; 2] = ["GIT_ASKPASS", "SSH_ASKPASS"];
const NO_OWN_SETTINGS: [(&str, &str); 2] = [
    ("GIT_CONFIG_NOSYSTEM", "1"),
    ("GIT_CONFIG_GLOBAL", "/dev/null"),
];
const NO_KEPT_SIGN_INS: &str = "credential.helper=";

fn ask_for_sign_in(
    host: &str,
    window: &Path,
    window_variables: &[&str],
    guard: GitEnvironment,
) -> io::Result<Output> {
    let window_setting = format!("core.askPass={}", window.display());
    let settings = ["-c", NO_KEPT_SIGN_INS, "-c", &window_setting];
    let mut git = Command::new("git");
    git.args(settings)
        .args(["credential", "fill"])
        .envs(NO_OWN_SETTINGS);
    for variable in window_variables {
        git.env(variable, window);
    }

    let mut asking = git
        .envs(guard)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    if let Some(input) = asking.stdin.as_mut() {
        write!(input, "protocol=https\nhost={host}\n\n")?;
    }
    asking.wait_with_output()
}

fn create_locked_key(key: &Path, passphrase: &str) -> io::Result<Output> {
    Command::new(KEY_PROGRAM)
        .args(["-q", "-t", "ed25519", "-N", passphrase, "-f"])
        .arg(key)
        .stdin(Stdio::null())
        .output()
}

fn open_key_in_a_terminal(
    key: &Path,
    guard: GitEnvironment,
) -> Result<ProcessExit, SupervisorError> {
    let mut opening = start_process(&CommandSpecification {
        program: KEY_PROGRAM.to_owned(),
        arguments: vec![
            "-y".to_owned(),
            "-f".to_owned(),
            key.display().to_string(),
        ],
        environment: guard,
        working_directory: None,
    })?;
    opening.wait_for_exit()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(ASKING_CASES))]

    #[test]
    fn test_guard_git_property_a_missing_sign_in_opens_no_window(
        host in "[a-z]{1,12}[.]invalid",
        window_variables in subsequence(WINDOW_VARIABLES.to_vec(), 0..=2),
    ) {
        for guard in [guard_git(), guard_git_push()] {
            let folder = tempfile::tempdir()?;
            let window = folder.path().join("window");
            let opened = folder.path().join("opened");
            plant_program(&window, &opened)?;

            let asking =
                ask_for_sign_in(&host, &window, &window_variables, guard)?;

            prop_assert!(!opened.exists(), "a window opened");
            prop_assert!(!asking.status.success());
            let problem = String::from_utf8_lossy(&asking.stderr);
            prop_assert!(problem.contains(&host), "{}", problem);
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: KEY_CASES,
        max_shrink_iters: NO_SHRINKING,
        ..ProptestConfig::default()
    })]

    #[test]
    fn test_guard_git_property_ssh_asks_for_nothing_in_a_terminal(
        passphrase in "[a-z]{5,20}",
    ) {
        let folder = tempfile::tempdir()?;
        let key = folder.path().join("key");
        let created = create_locked_key(&key, &passphrase)?;
        prop_assert!(created.status.success(), "{:?}", created);

        for guard in [guard_git(), guard_git_push()] {
            let locked_key = key.clone();
            finish_within_time_limit(move || -> CaseOutcome {
                let exit = open_key_in_a_terminal(&locked_key, guard)?;
                prop_assert_ne!(exit, ProcessExit::Succeeded);
                Ok(())
            })?;
        }
    }
}
