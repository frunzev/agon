use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::Duration;

use agon_modules::devices::SERVER_GROUP_FILES;
use axum::http::{Method, StatusCode};
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::select;
use tokio::join;

use crate::support::server_properties::attached_file_properties::{
    attached_file_path, older_file_id,
};
use crate::support::server_properties::server_group_fixtures::start_group;
use crate::support::server_properties::test_client::block_on;

const SLOW_FILE_CASES: u32 = 6;
const FILES_FOLDER: &str = "attached-files";
const PIPE_PROGRAM: &str = "mkfifo";
const LONGEST_WAIT: Duration = Duration::from_secs(3);

#[derive(Clone, Copy, Debug)]
enum FileUse {
    CopyToBackup,
    Show,
    SaveAgain,
}

fn place_endless_file(
    data_directory: &Path,
    file_address: &str,
) -> std::io::Result<PathBuf> {
    let path = data_directory.join(FILES_FOLDER).join(file_address);
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let created = Command::new(PIPE_PROGRAM).arg(&path).status()?;
    assert!(created.success(), "{created}");
    Ok(path)
}

fn end_file_when_told(
    path: &Path,
    end_wish: &Receiver<()>,
    has_waited_too_long: &AtomicBool,
) -> std::io::Result<()> {
    let is_told = end_wish.recv_timeout(LONGEST_WAIT).is_ok();
    has_waited_too_long.store(!is_told, Ordering::SeqCst);
    let _writer = OpenOptions::new().read(true).write(true).open(path)?;
    fs::remove_file(path)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SLOW_FILE_CASES))]

    #[test]
    fn test_use_storage_property_a_slow_file_holds_up_no_other_request(
        file_number in any::<u128>(),
        contents in vec(any::<u8>(), 1..300),
        file_use in select(vec![
            FileUse::CopyToBackup,
            FileUse::Show,
            FileUse::SaveAgain,
        ]),
    ) {
        let fixture = block_on(start_group());
        let workspace_id = fixture.account.workspace_id;
        let file_id = older_file_id(file_number);
        let file_address = format!("{}/{file_id}", workspace_id.0);
        let directory = fixture.active.directory.path();
        let path = place_endless_file(directory, &file_address)?;
        let has_waited_too_long = Arc::new(AtomicBool::new(false));
        let waiting_note = Arc::clone(&has_waited_too_long);
        let (tell_end, end_wish) = channel();
        let ending = thread::spawn(move || {
            end_file_when_told(&path, &end_wish, &waiting_note)
        });

        let owner = &fixture.account.owner;
        let shown_path = attached_file_path(workspace_id, file_number);
        let copied_path = format!("{SERVER_GROUP_FILES}/{file_address}");
        let slow_request = async {
            match file_use {
                FileUse::CopyToBackup => {
                    let member = &fixture.backup_device;
                    fixture.active.get(member, &copied_path).await
                }
                FileUse::Show => fixture.active.get(owner, &shown_path).await,
                FileUse::SaveAgain => {
                    fixture
                        .active
                        .send_signed(owner, Method::PUT, &shown_path, contents)
                        .await
                }
            }
        };
        let other_request = async {
            let answer = fixture.active.get(owner, SERVER_GROUP_FILES).await;
            let _is_awaited = tell_end.send(());
            answer
        };
        let (_slow_answer, other_answer) =
            block_on(async { join!(slow_request, other_request) });

        prop_assert!(ending.join().is_ok_and(|ended| ended.is_ok()));
        prop_assert!(!has_waited_too_long.load(Ordering::SeqCst));
        prop_assert_eq!(other_answer.status, StatusCode::OK);
    }
}
