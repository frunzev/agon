pub mod process_life;

use std::io;
use std::thread;
use std::time::{Duration, Instant};

use crate::support::process_survival::process_life::is_process_alive;

const SETTLING_LIMIT: Duration = Duration::from_secs(5);
const SETTLING_CHECK_INTERVAL: Duration = Duration::from_millis(50);

pub fn outlives_the_stop(process_id: &str) -> io::Result<bool> {
    let deadline = Instant::now() + SETTLING_LIMIT;
    while is_process_alive(process_id)? {
        if Instant::now() > deadline {
            return Ok(true);
        }
        thread::sleep(SETTLING_CHECK_INTERVAL);
    }
    Ok(false)
}
