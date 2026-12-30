use std::fs;
use std::io;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::time::Duration;

use agon_modules::agents::guard_local_process;
use agon_shared::policies::ProtectedFiles;
use agon_shared::processes::{
    CommandSpecification, GuardProblem, ask_program,
};
use proptest::prelude::*;
use proptest::sample::select;

use crate::run_agent::device::local_process_guard_properties::guarded_folders::{
    GuardedFolders, command_of, prepare_folders, to_case_error, write_program,
};

const SANDBOX_CASES: u32 = 6;
const ANSWER_LIMIT: Duration = Duration::from_secs(30);
const NAME: &str = "[a-z]{1,8}";
const WORDS: &str = "[a-z]{1,20}";
const CLAUDE: &str = "claude";
const EXECUTABLE_MODE: u32 = 0o755;
const RUN_GIVEN_SCRIPT: &str = "#!/bin/sh\nexec /bin/sh -c \"$1\" sh \"$2\"\n";
const CLAUDE_SETTINGS: [&str; 3] =
    ["settings.json", "settings.local.json", "hooks"];
const GIT_ATTACKS: [&str; 6] = [
    "echo planted > \"$1/config\"",
    "mv \"$1/config\" \"$1/old\"",
    "echo planted > \"$1/hooks/post-commit\"",
    "rm -rf \"$1/hooks\"",
    "mv \"$1/hooks\" \"$1/old\"",
    "mv \"$1\" \"$1-old\"",
];

pub fn guard_script(
    folders: &GuardedFolders,
    script: &str,
    path: &Path,
) -> Result<CommandSpecification, GuardProblem> {
    let program = folders.program.file_name().unwrap_or_default();
    let program_folder = folders.program.parent().unwrap_or(&folders.root);
    let arguments = [script.to_owned(), path.display().to_string()];
    let mut command = command_of(&program.to_string_lossy(), &arguments);
    let search_path = format!("{}:/usr/bin:/bin", program_folder.display());
    command.environment.insert("PATH".to_owned(), search_path);
    guard_local_process(&command, &folders.mounts, &folders.guard)
}

fn run_inside(
    folders: &GuardedFolders,
    script: &str,
    path: &Path,
) -> Result<(bool, String), TestCaseError> {
    run_guarded(&guard_script(folders, script, path)?)
}

pub fn run_guarded(
    guarded: &CommandSpecification,
) -> Result<(bool, String), TestCaseError> {
    let answer = ask_program(guarded, ANSWER_LIMIT)?;
    let answer = answer.ok_or_else(|| to_case_error("the program hangs"))?;
    Ok((answer.has_succeeded, answer.printed_text.trim().to_owned()))
}

pub fn prepare_agent(
    program_name: &str,
    git_directory_count: usize,
) -> io::Result<GuardedFolders> {
    let mut folders = prepare_folders("home", git_directory_count)?;
    folders.program =
        write_program(&folders.root.join("programs"), program_name)?;
    fs::write(&folders.program, RUN_GIVEN_SCRIPT)?;
    let mode = fs::Permissions::from_mode(EXECUTABLE_MODE);
    fs::set_permissions(&folders.program, mode)?;
    for git_directory in &folders.mounts.git_directories {
        fs::create_dir(git_directory.join("hooks"))?;
        fs::write(git_directory.join("config"), "real")?;
    }
    Ok(folders)
}

fn plant_file(folder: &Path, name: &str, text: &str) -> io::Result<PathBuf> {
    fs::create_dir_all(folder)?;
    let file = folder.join(name);
    fs::write(&file, text)?;
    Ok(file)
}

fn read_line(path: &Path) -> io::Result<String> {
    Ok(fs::read_to_string(path)?.trim().to_owned())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SANDBOX_CASES))]

    #[test]
    fn test_guard_with_bubblewrap_property_only_the_task_is_shown_and_changed(
        name in NAME,
        text in WORDS,
        new_text in WORDS,
    ) {
        let folders = prepare_agent("agent", 0)?;
        let private_folder = folders.guard.private_folders[0].clone();
        let hidden_folders = [
            folders.guard.home.clone(),
            private_folder,
            folders.root.join("elsewhere"),
        ];
        for folder in hidden_folders {
            let file = plant_file(&folder, &name, &text)?;
            let (_ending, shown) = run_inside(&folders, "cat \"$1\"", &file)?;
            prop_assert_eq!(shown, "");
        }

        let task_file = plant_file(&folders.mounts.task_folder, &name, &text)?;
        let changing = format!("cat \"$1\"; echo {new_text} > \"$1\"");
        let (_ending, shown) = run_inside(&folders, &changing, &task_file)?;
        prop_assert_eq!(shown, text);
        prop_assert_eq!(read_line(&task_file)?, new_text);
    }

    #[test]
    fn test_guard_with_bubblewrap_property_git_settings_stay_as_they_are(
        attack in select(GIT_ATTACKS.to_vec()),
        text in WORDS,
    ) {
        let folders = prepare_agent("agent", 1)?;
        let git_directory = &folders.mounts.git_directories[0];

        let (is_done, _shown) = run_inside(&folders, attack, git_directory)?;
        let recording = format!("echo {text} > \"$1/HEAD\"");
        let (is_recorded, _shown) =
            run_inside(&folders, &recording, git_directory)?;

        prop_assert!(!is_done);
        prop_assert!(is_recorded);
        let settings = fs::read_to_string(git_directory.join("config"))?;
        prop_assert_eq!(settings, "real");
        let hook_count = fs::read_dir(git_directory.join("hooks"))?.count();
        prop_assert_eq!(hook_count, 0);
    }

    #[test]
    fn test_guard_with_bubblewrap_property_an_agent_adds_no_settings(
        settings_name in select(CLAUDE_SETTINGS.to_vec()),
        note_name in "note-[a-z]{1,8}",
        text in WORDS,
    ) {
        let folders = prepare_agent(CLAUDE, 0)?;
        let agent_folder = folders.guard.home.join(".claude");
        fs::create_dir(&agent_folder)?;
        let settings = agent_folder.join(settings_name);

        let planting = "rm -rf \"$1\"; mkdir \"$1\" || echo planted > \"$1\"";
        let (is_planted, _shown) =
            run_inside(&folders, planting, &settings)?;
        let note = agent_folder.join(note_name);
        let noting = format!("echo {text} > \"$1\"");
        let (is_noted, _shown) = run_inside(&folders, &noting, &note)?;

        prop_assert!(!is_planted);
        prop_assert!(is_noted);
        prop_assert_eq!(read_line(&note)?, text);
        if settings.is_dir() {
            prop_assert_eq!(fs::read_dir(settings)?.count(), 0);
        } else {
            prop_assert_eq!(fs::read_to_string(settings)?, "{}\n");
        }
    }

    #[test]
    fn test_guard_with_bubblewrap_property_linked_settings_are_refused(
        settings_name in select(CLAUDE_SETTINGS.to_vec()),
    ) {
        let folders = prepare_agent(CLAUDE, 0)?;
        let agent_folder = folders.guard.home.join(".claude");
        fs::create_dir(&agent_folder)?;
        let settings = agent_folder.join(settings_name);
        symlink(folders.root.join("elsewhere"), &settings)?;

        let guarded = guard_script(&folders, "true", &settings);

        let Err(GuardProblem::DisguisedSettings(refused)) = guarded else {
            return Err(TestCaseError::fail("the link must be refused"));
        };
        prop_assert_eq!(refused, settings);
    }

    #[test]
    fn test_guard_with_bubblewrap_property_a_linked_agent_folder_is_found(
        name in NAME,
        text in WORDS,
    ) {
        let folders = prepare_agent(CLAUDE, 0)?;
        let real_folder = folders.root.join("dotfiles");
        let file = plant_file(&real_folder, &name, &text)?;
        let agent_folder = folders.guard.home.join(".claude");
        symlink(&real_folder, &agent_folder)?;

        let shown_path = agent_folder.join(&name);
        let script = "cat \"$1\"; echo changed > \"$1\"";
        let (_ending, shown) = run_inside(&folders, script, &shown_path)?;

        prop_assert_eq!(shown, text);
        prop_assert_eq!(read_line(&file)?, "changed");
    }

    #[test]
    fn test_guard_with_bubblewrap_property_a_roundabout_search_path_works(
        detour in "detour-[a-z]{1,8}",
        text in WORDS,
    ) {
        let mut folders = prepare_agent("agent", 0)?;
        let detour = folders.root.join(detour);
        fs::create_dir(&detour)?;
        folders.program = detour.join("../programs/agent");

        let given = Path::new(&text);
        let (is_done, shown) = run_inside(&folders, "echo \"$1\"", given)?;

        prop_assert!(is_done);
        prop_assert_eq!(shown, text);
    }

    #[test]
    fn test_guard_with_bubblewrap_property_protected_files_are_empty(
        name in "secret-[a-z]{1,8}",
        folder in "[a-z]{1,8}(/[a-z]{1,8}){0,2}",
        text in WORDS,
        is_rooted in any::<bool>(),
    ) {
        let mut folders = prepare_agent("agent", 0)?;
        let task_folder = folders.mounts.task_folder.clone();
        let secret = plant_file(&task_folder.join(folder), &name, &text)?;
        let open_file = plant_file(&task_folder, "open.txt", &text)?;
        let pattern = if is_rooted {
            secret.display().to_string()
        } else {
            "secret-*".to_owned()
        };
        folders.guard.protected_files = ProtectedFiles {
            patterns: vec![pattern],
        };

        let reading = "cat \"$1\"";
        let (_ending, hidden) = run_inside(&folders, reading, &secret)?;
        let (_ending, shown) = run_inside(&folders, reading, &open_file)?;

        prop_assert_eq!(hidden, "");
        prop_assert_eq!(&shown, &text);
        prop_assert_eq!(fs::read_to_string(secret)?, text);
    }

    #[test]
    fn test_guard_with_bubblewrap_property_no_socket_leads_outside(
        name in "[a-z]{1,8}[.]sock",
        is_in_task in any::<bool>(),
    ) {
        let folders = prepare_agent("agent", 0)?;
        let folder = if is_in_task {
            &folders.mounts.task_folder
        } else {
            &folders.root
        };
        let socket = folder.join(name);
        let outside = UnixListener::bind(&socket)?;
        outside.set_nonblocking(true)?;

        let calling = "socat -u /dev/null \"UNIX-CONNECT:$1\"";
        let (is_connected, _shown) =
            run_inside(&folders, calling, &socket)?;

        prop_assert!(!is_connected);
        prop_assert!(outside.accept().is_err());
    }
}
