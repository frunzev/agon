use std::io;
use std::process::Child as StartedProcess;

use portable_pty::Child;

#[derive(Debug)]
pub(super) struct AppEndWatch {
    watcher: StartedProcess,
}

impl Drop for AppEndWatch {
    fn drop(&mut self) {
        let _kill_outcome = self.watcher.kill();
        let _exit = self.watcher.wait();
    }
}

#[cfg(unix)]
pub(super) fn watch_for_app_end(
    program: &dyn Child,
) -> io::Result<Option<AppEndWatch>> {
    let group = program.process_id().ok_or(io::ErrorKind::NotFound)?;
    let watcher = crate::processes::start_group_watcher(group)?;
    Ok(Some(AppEndWatch { watcher }))
}

#[cfg(not(unix))]
pub(super) fn watch_for_app_end(
    _program: &dyn Child,
) -> io::Result<Option<AppEndWatch>> {
    Ok(None)
}
