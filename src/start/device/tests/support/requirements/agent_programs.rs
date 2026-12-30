use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use crate::support::error_description::describe;

const FAKE_AGENT_FOLDER: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/requirements_bin"
);
pub const INSTALLED_AGENTS_FOLDER_NAME: &str = "installed-agents";
const GEMINI_PROGRAM: &str = "gemini";
const GEMINI_FOLDER_NAME: &str = ".gemini";
const GEMINI_LOGIN_FILE_NAME: &str = "oauth_creds.json";
const LOGIN_MARK_SUFFIX: &str = "-logged-in";
const PATH_SEPARATOR: &str = ":";
const EXECUTABLE_MODE: u32 = 0o755;

pub fn install_agent(home: &Path, program: &str) -> Result<(), String> {
    let folder = home.join(INSTALLED_AGENTS_FOLDER_NAME);
    fs::create_dir_all(&folder).map_err(describe)?;
    let fake_agents = Path::new(FAKE_AGENT_FOLDER);
    let stored_name = format!("{program}.sh");
    let stored_program = fake_agents.join(stored_name);
    if stored_program.is_file() {
        let installed_program = folder.join(program);
        fs::copy(stored_program, installed_program).map_err(describe)?;
    }
    Ok(())
}

pub fn install_program(
    home: &Path,
    program: &str,
    script: &str,
) -> Result<(), String> {
    let folder = home.join(INSTALLED_AGENTS_FOLDER_NAME);
    fs::create_dir_all(&folder).map_err(describe)?;
    let installed_program = folder.join(program);
    fs::write(&installed_program, script).map_err(describe)?;
    let executable = fs::Permissions::from_mode(EXECUTABLE_MODE);
    fs::set_permissions(installed_program, executable).map_err(describe)
}

pub fn break_logout(home: &Path, program: &str) -> Result<(), String> {
    let script = format!(
        "#!/bin/sh\ncase \"$*\" in *logout*) exit 1 ;; esac\n\
         exec \"{FAKE_AGENT_FOLDER}/{program}\" \"$@\"\n"
    );
    install_program(home, program, &script)
}

pub fn log_agent_in(home: &Path, program: &str) -> Result<(), String> {
    let mark = locate_login_mark(home, program);
    let folder = mark.parent().ok_or("the login mark has no folder")?;
    fs::create_dir_all(folder).map_err(describe)?;
    fs::write(mark, "").map_err(describe)
}

pub fn is_agent_logged_in(home: &Path, program: &str) -> bool {
    locate_login_mark(home, program).is_file()
}

fn locate_login_mark(home: &Path, program: &str) -> PathBuf {
    if program == GEMINI_PROGRAM {
        return home.join(GEMINI_FOLDER_NAME).join(GEMINI_LOGIN_FILE_NAME);
    }
    home.join(format!(".{program}"))
        .join(format!("{program}{LOGIN_MARK_SUFFIX}"))
}

pub fn build_search_path(home: &Path, inherited_path: &str) -> String {
    let installed_agents = home.join(INSTALLED_AGENTS_FOLDER_NAME);
    let mut folders = vec![
        installed_agents.display().to_string(),
        FAKE_AGENT_FOLDER.to_owned(),
    ];
    for folder in inherited_path.split(PATH_SEPARATOR) {
        if !Path::new(folder).join(GEMINI_PROGRAM).exists() {
            folders.push(folder.to_owned());
        }
    }
    folders.join(PATH_SEPARATOR)
}
