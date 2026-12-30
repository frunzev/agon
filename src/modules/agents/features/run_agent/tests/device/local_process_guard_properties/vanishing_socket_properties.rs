use std::fs;
use std::io;
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};

use proptest::collection::btree_set;
use proptest::prelude::*;

use crate::run_agent::device::local_process_guard_properties::bubblewrap_properties::{
    guard_script, prepare_agent, run_guarded,
};
use crate::run_agent::device::local_process_guard_properties::guarded_folders::GuardedFolders;

const SANDBOX_CASES: u32 = 6;
const SOCKET_FOLDER: &str = "sockets";
const OWN_SOCKET: &str = "own.sock";

struct Neighbourhood {
    folders: GuardedFolders,
    socket_folder: PathBuf,
    _own_socket: UnixListener,
}

fn prepare_neighbourhood() -> io::Result<Neighbourhood> {
    let mut folders = prepare_agent("agent", 0)?;
    let readable_folder = folders.program.parent().unwrap_or(&folders.root);
    let socket_folder = readable_folder.join(SOCKET_FOLDER);
    fs::create_dir(&socket_folder)?;
    let own_path = socket_folder.join(OWN_SOCKET);
    let own_socket = UnixListener::bind(&own_path)?;
    folders.guard.proxy_socket = Some(own_path);
    Ok(Neighbourhood {
        folders,
        socket_folder,
        _own_socket: own_socket,
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SANDBOX_CASES))]

    #[test]
    fn test_guard_with_bubblewrap_property_sockets_of_other_tasks_may_vanish(
        names in btree_set("other-[a-z]{1,8}", 1..5),
        text in "[a-z]{1,20}",
    ) {
        let neighbourhood = prepare_neighbourhood()?;
        let folders = &neighbourhood.folders;
        let mut others = Vec::new();
        for name in &names {
            let path = neighbourhood.socket_folder.join(name);
            others.push((UnixListener::bind(&path)?, path));
        }

        let guarded =
            guard_script(folders, "echo \"$1\"", Path::new(&text))?;
        for (listener, path) in others {
            drop(listener);
            fs::remove_file(path)?;
        }
        let (is_done, shown) = run_guarded(&guarded)?;

        prop_assert!(is_done);
        prop_assert_eq!(shown, text);
    }

    #[test]
    fn test_guard_with_bubblewrap_property_files_beside_sockets_stay_private(
        name in "other-[a-z]{1,8}",
        text in "[a-z]{1,20}",
    ) {
        let neighbourhood = prepare_neighbourhood()?;
        let folders = &neighbourhood.folders;
        let file = neighbourhood.socket_folder.join(name);
        fs::write(&file, &text)?;

        let reading = guard_script(folders, "cat \"$1\"", &file)?;
        let (is_shown, shown) = run_guarded(&reading)?;
        let greeting =
            guard_script(folders, "echo \"$1\"", Path::new(&text))?;
        let (is_running, _greeting) = run_guarded(&greeting)?;

        prop_assert!(is_running);
        prop_assert!(!is_shown);
        prop_assert_eq!(shown, "");
    }
}
