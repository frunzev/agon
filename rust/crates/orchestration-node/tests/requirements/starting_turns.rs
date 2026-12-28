use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};

pub const MOST_STARTS_AT_ONCE: usize = 8;

static RUNNING_STARTS: Mutex<usize> = Mutex::new(0);
static START_ENDED: Condvar = Condvar::new();

#[derive(Debug)]
pub struct StartingTurn;

impl StartingTurn {
    pub fn wait_for_one() -> Self {
        let mut running_starts = START_ENDED
            .wait_while(lock_running_starts(), |running_starts| {
                *running_starts >= MOST_STARTS_AT_ONCE
            })
            .unwrap_or_else(PoisonError::into_inner);
        *running_starts += 1;
        Self
    }
}

impl Drop for StartingTurn {
    fn drop(&mut self) {
        *lock_running_starts() -= 1;
        START_ENDED.notify_one();
    }
}

fn lock_running_starts() -> MutexGuard<'static, usize> {
    RUNNING_STARTS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}
