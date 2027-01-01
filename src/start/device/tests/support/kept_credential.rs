use std::fs;
use std::path::Path;

use crate::support::error_description::describe;
use crate::support::simulated_engine::SimulatedEngine;

const LOGIN_NOTE: &str = ".agon/login";

pub fn list_kept_secrets(
    engine: &SimulatedEngine,
) -> Result<Vec<String>, String> {
    let mut kept_secrets = Vec::new();
    for machine in engine.list_machines().map_err(describe)? {
        if machine.keeps_login() {
            let note = machine.home.join(LOGIN_NOTE);
            let secret = fs::read_to_string(note).map_err(describe)?;
            kept_secrets.push(secret);
        }
    }
    Ok(kept_secrets)
}

pub fn find_text_in_folder(
    folder: &Path,
    needle: &str,
) -> Result<bool, String> {
    for entry in fs::read_dir(folder).map_err(describe)? {
        let entry_path = entry.map_err(describe)?.path();
        if entry_path.is_symlink() {
            continue;
        }
        if entry_path.is_dir() {
            if find_text_in_folder(&entry_path, needle)? {
                return Ok(true);
            }
            continue;
        }
        let file_bytes = fs::read(&entry_path).map_err(describe)?;
        if String::from_utf8_lossy(&file_bytes).contains(needle) {
            return Ok(true);
        }
    }
    Ok(false)
}
