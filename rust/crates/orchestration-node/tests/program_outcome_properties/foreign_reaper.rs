use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};

use nix::sys::wait::{WaitPidFlag, waitpid};
use nix::unistd::Pid;

const ANY_CHILD: i32 = -1;

pub fn start_foreign_reaper(is_running: Arc<AtomicBool>) -> JoinHandle<()> {
    thread::spawn(move || reap_every_child(&is_running))
}

fn reap_every_child(is_running: &AtomicBool) {
    while is_running.load(Ordering::Relaxed) {
        let reaped =
            waitpid(Pid::from_raw(ANY_CHILD), Some(WaitPidFlag::WNOHANG));
        if reaped.is_err() {
            thread::yield_now();
        }
    }
}
