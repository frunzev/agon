use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use orchestration_core::agent_place::AgentPlace;

const CONTAINER_FIRST: [AgentPlace; 2] =
    [AgentPlace::Container, AgentPlace::LocalProcess];
const CONTAINER_NOTE_ENDING: &str = ".in-a-container";
const THIS_COMPUTER_NOTE_ENDING: &str = ".on-this-computer";

pub fn note_task_place(
    task_folder: &Path,
    place: AgentPlace,
) -> io::Result<()> {
    fs::write(locate_place_note(task_folder, place), "")
}

pub fn read_task_place(task_folder: &Path) -> io::Result<Option<AgentPlace>> {
    for place in CONTAINER_FIRST {
        if locate_place_note(task_folder, place).try_exists()? {
            return Ok(Some(place));
        }
    }
    Ok(None)
}

pub(crate) fn forget_task_place(task_folder: &Path) -> io::Result<()> {
    for place in CONTAINER_FIRST {
        let removal = fs::remove_file(locate_place_note(task_folder, place));
        if let Err(problem) = removal
            && problem.kind() != ErrorKind::NotFound
        {
            return Err(problem);
        }
    }
    Ok(())
}

fn locate_place_note(task_folder: &Path, place: AgentPlace) -> PathBuf {
    let ending = match place {
        AgentPlace::Container => CONTAINER_NOTE_ENDING,
        AgentPlace::LocalProcess => THIS_COMPUTER_NOTE_ENDING,
    };
    let mut note_path = task_folder.as_os_str().to_owned();
    note_path.push(ending);
    PathBuf::from(note_path)
}
