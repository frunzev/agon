use std::env;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use orchestration_core::workflow::AgentKind;
use orchestration_hub::agent_command::{
    CLAUDE_PROGRAM, CODEX_PROGRAM, GEMINI_PROGRAM,
};
use orchestration_hub::subscription_folders::build_subscription_environment;
use proptest::prelude::*;
use proptest::sample::select;
use proptest::test_runner::TestCaseError;
use tempfile::TempDir;

use crate::program_environment_properties::fail;

const RUNNER_SCRIPT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/run_test_program.sh"
);
const STAND_IN_FOLDER: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/stand_in_bin");
const SEARCH_PATH_VARIABLE: &str = "PATH";
const HOME_VARIABLE: &str = "HOME";
const THREAD_COUNT_VARIABLE: &str = "RUST_TEST_THREADS";
const SYSTEM_SEARCH_PATH: &str = "/usr/bin:/bin";
const AGENT_PROGRAMS: [&str; 3] =
    [CLAUDE_PROGRAM, CODEX_PROGRAM, GEMINI_PROGRAM];
const AGENTS: [AgentKind; 3] = [
    AgentKind::ClaudeCode,
    AgentKind::Codex,
    AgentKind::GeminiCli,
];
const OWN_PLACE_VARIABLES: [&str; 6] = [
    "GIT_CONFIG_GLOBAL",
    "GIT_DIR",
    "GIT_INDEX_FILE",
    "GIT_WORK_TREE",
    "XDG_CONFIG_HOME",
    "ZDOTDIR",
];
const OWN_PROGRAM_FOLDER: &str = "bin";
const TEST_PROGRAM_FOLDERS: [&str; 2] = ["deps", "build/node/0a1b2c/out"];
const OTHER_FOLDER_PATTERN: &str = "[a-z]{5,8}";
const ANY_FOLDER_PATTERN: &str =
    "deps|build/[a-z]{1,8}/[0-9a-f]{16}/out|[a-z]{5,8}";
const TEST_PROGRAM_PATTERN: &str =
    "(node|requirements|runner|[a-z_]{1,12})-[0-9a-f]{16}";
const STARTED_PROGRAM: &str = "started-program";
const OWN_TEXT_PATTERN: &str = "own-text-[a-z0-9]{8}";
const OWN_PROGRAM_SCRIPT: &str = "#!/bin/sh\n: > \"$0-was-asked\"\n";
const ASKING_SCRIPT: &str = "#!/bin/sh
question=$1
shift
for agent in \"$@\"; do
  \"$agent\" \"$question\"
done
";
const SHOWING_SCRIPT: &str = "#!/bin/sh\nenv\nls -A \"$HOME\"\n";
const SHOWING_THREADS_SCRIPT: &str =
    "#!/bin/sh\nprintf '%s' \"$RUST_TEST_THREADS\"\n";
const REPEATING_SCRIPT: &str = "#!/bin/sh
exit_code=$1
shift
for argument in \"$@\"; do
  printf '<%s>' \"$argument\"
done
exit \"$exit_code\"
";
const EXECUTABLE_MODE: u32 = 0o755;
const STAND_IN_CASES: u32 = 8;
const MOST_ARGUMENTS: usize = 4;
const MOST_THREADS: u32 = 64;

#[derive(Debug)]
struct OwnComputer {
    home: TempDir,
}

impl OwnComputer {
    fn new() -> Result<Self, TestCaseError> {
        let home = TempDir::new().map_err(fail)?;
        Ok(Self { home })
    }

    fn install(
        &self,
        folder_name: &str,
        program: &str,
        script: &str,
    ) -> Result<PathBuf, TestCaseError> {
        let folder = self.home.path().join(folder_name);
        fs::create_dir_all(&folder).map_err(fail)?;
        let program_path = folder.join(program);
        fs::write(&program_path, script).map_err(fail)?;
        let executable = fs::Permissions::from_mode(EXECUTABLE_MODE);
        fs::set_permissions(&program_path, executable).map_err(fail)?;
        Ok(program_path)
    }

    fn start(&self, program_path: &Path) -> Command {
        let own_programs = self.home.path().join(OWN_PROGRAM_FOLDER);
        let search_path =
            format!("{}:{SYSTEM_SEARCH_PATH}", own_programs.display());
        let mut starting = Command::new(RUNNER_SCRIPT);
        starting
            .arg(program_path)
            .env_clear()
            .env(SEARCH_PATH_VARIABLE, search_path)
            .env(HOME_VARIABLE, self.home.path());
        starting
    }

    fn ask_every_agent_from(
        &self,
        folder_name: &str,
        question: &str,
    ) -> Result<(), TestCaseError> {
        let asking =
            self.install(folder_name, STARTED_PROGRAM, ASKING_SCRIPT)?;
        let mut starting = self.start(&asking);
        starting.arg(question).args(AGENT_PROGRAMS);
        starting.output().map_err(fail)?;
        Ok(())
    }

    fn list_asked_agents(&self) -> Vec<&'static str> {
        let own_programs = self.home.path().join(OWN_PROGRAM_FOLDER);
        let mut asked_agents = Vec::new();
        for agent in AGENT_PROGRAMS {
            if own_programs.join(format!("{agent}-was-asked")).exists() {
                asked_agents.push(agent);
            }
        }
        asked_agents
    }

    fn show_own_text_to(
        &self,
        folder_name: &str,
        own_text: &str,
    ) -> Result<String, TestCaseError> {
        fs::write(self.home.path().join(own_text), "").map_err(fail)?;
        let showing =
            self.install(folder_name, STARTED_PROGRAM, SHOWING_SCRIPT)?;
        let mut starting = self.start(&showing);
        for variable in list_own_variables() {
            starting.env(variable, own_text);
        }
        read_output(&mut starting)
    }
}

fn read_output(starting: &mut Command) -> Result<String, TestCaseError> {
    let shown = starting.output().map_err(fail)?;
    String::from_utf8(shown.stdout).map_err(fail)
}

fn read_thread_count(starting: &mut Command) -> Result<u32, TestCaseError> {
    read_output(starting)?.parse().map_err(fail)
}

fn list_own_variables() -> Vec<String> {
    let mut variables = OWN_PLACE_VARIABLES.map(str::to_owned).to_vec();
    for agent in AGENTS {
        let environment =
            build_subscription_environment(agent, Path::new(STAND_IN_FOLDER));
        variables.extend(environment.into_keys());
    }
    variables
}

fn find_program(program: &str) -> Option<PathBuf> {
    let search_path = env::var_os(SEARCH_PATH_VARIABLE)?;
    env::split_paths(&search_path)
        .map(|folder| folder.join(program))
        .find(|path| path.is_file())
}

fn any_test_program_folder() -> impl Strategy<Value = &'static str> {
    select(TEST_PROGRAM_FOLDERS.to_vec())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(STAND_IN_CASES))]

    #[test]
    fn test_find_program_property_this_run_sees_only_stand_ins(
        program in select(AGENT_PROGRAMS.to_vec()),
    ) {
        let stand_in = Path::new(STAND_IN_FOLDER).join(program);
        let home = env::home_dir().ok_or_else(|| fail("no home"))?;

        prop_assert_eq!(find_program(program), Some(stand_in));
        prop_assert!(home.starts_with(env::temp_dir()), "{:?}", home);
    }

    #[test]
    fn test_run_test_program_property_only_a_test_misses_the_own_agents(
        question in "[a-z-]{1,8}",
        test_folder in any_test_program_folder(),
        other_folder in OTHER_FOLDER_PATTERN,
    ) {
        let computer = OwnComputer::new()?;
        for agent in AGENT_PROGRAMS {
            computer.install(OWN_PROGRAM_FOLDER, agent, OWN_PROGRAM_SCRIPT)?;
        }

        computer.ask_every_agent_from(test_folder, &question)?;
        let asked_by_a_test = computer.list_asked_agents();
        computer.ask_every_agent_from(&other_folder, &question)?;
        let asked_by_another = computer.list_asked_agents();

        prop_assert!(asked_by_a_test.is_empty(), "{:?}", asked_by_a_test);
        prop_assert_eq!(asked_by_another, AGENT_PROGRAMS.to_vec());
    }

    #[test]
    fn test_run_test_program_property_a_test_sees_nothing_of_the_owner(
        own_text in OWN_TEXT_PATTERN,
        test_folder in any_test_program_folder(),
    ) {
        let computer = OwnComputer::new()?;

        let shown_text = computer.show_own_text_to(test_folder, &own_text)?;

        prop_assert!(shown_text.contains(STAND_IN_FOLDER), "{}", shown_text);
        prop_assert!(!shown_text.contains(&own_text), "{}", shown_text);
    }

    #[test]
    fn test_run_test_program_property_other_programs_keep_everything(
        own_text in OWN_TEXT_PATTERN,
        other_folder in OTHER_FOLDER_PATTERN,
    ) {
        let computer = OwnComputer::new()?;

        let shown_text =
            computer.show_own_text_to(&other_folder, &own_text)?;

        let shown_lines: Vec<&str> = shown_text.lines().collect();
        for variable in list_own_variables() {
            let own_line = format!("{variable}={own_text}");
            prop_assert!(shown_lines.contains(&own_line.as_str()));
        }
        prop_assert!(shown_lines.contains(&own_text.as_str()));
        prop_assert!(!shown_text.contains(STAND_IN_FOLDER));
        prop_assert!(!shown_text.contains(THREAD_COUNT_VARIABLE));
    }

    #[test]
    fn test_run_test_program_property_keeps_arguments_and_outcome(
        folder_name in ANY_FOLDER_PATTERN,
        arguments in prop::collection::vec("[ -~]{0,12}", 0..=MOST_ARGUMENTS),
        exit_code in 0_i32..=255,
    ) {
        let computer = OwnComputer::new()?;
        let repeating =
            computer.install(&folder_name, STARTED_PROGRAM, REPEATING_SCRIPT)?;

        let repeated = computer
            .start(&repeating)
            .arg(exit_code.to_string())
            .args(&arguments)
            .output()
            .map_err(fail)?;

        let mut expected_parts = Vec::new();
        for argument in &arguments {
            expected_parts.push(format!("<{argument}>"));
        }
        let repeated_text =
            String::from_utf8(repeated.stdout).map_err(fail)?;
        prop_assert_eq!(repeated.status.code(), Some(exit_code));
        prop_assert_eq!(repeated_text, expected_parts.concat());
    }

    #[test]
    fn test_run_test_program_property_a_given_thread_count_is_kept(
        program in TEST_PROGRAM_PATTERN,
        test_folder in any_test_program_folder(),
        given_count in 1..=MOST_THREADS,
    ) {
        let computer = OwnComputer::new()?;
        let test_program =
            computer.install(test_folder, &program, SHOWING_THREADS_SCRIPT)?;
        let mut starting = computer.start(&test_program);

        let usual_count = read_thread_count(&mut starting)?;
        starting.env(THREAD_COUNT_VARIABLE, given_count.to_string());
        let kept_count = read_thread_count(&mut starting)?;

        prop_assert!(usual_count > 0);
        prop_assert_eq!(kept_count, given_count);
    }
}
