use orchestration_server::{StateStorage, StoredState};

use crate::test_client::TestServer;

pub fn read_state(test: &TestServer) -> StoredState {
    test.server.snapshot_state().expect("the state is readable")
}

pub fn restart_after_change(
    test: &TestServer,
    change: impl FnOnce(&mut StoredState),
) -> TestServer {
    let mut state = read_state(test);
    change(&mut state);
    let storage = StateStorage::new(test.directory.path().to_path_buf());
    storage.save_state(&state).expect("the changed state saves");
    test.restart()
}
