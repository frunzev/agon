use std::sync::{Mutex, MutexGuard, PoisonError};

pub const STATUS_COMMAND: &[u8] = br#"{"command":"status"}"#;

static ONE_NODE_AT_A_TIME: Mutex<()> = Mutex::new(());

pub fn take_the_node() -> MutexGuard<'static, ()> {
    ONE_NODE_AT_A_TIME
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}
