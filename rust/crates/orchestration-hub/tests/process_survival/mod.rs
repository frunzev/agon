use std::io;
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

const KILL_PROGRAM: &str = "/bin/kill";
const PROCESS_EXISTS_SIGNAL: &str = "-0";
const SETTLING_LIMIT: Duration = Duration::from_secs(5);
const SETTLING_CHECK_INTERVAL: Duration = Duration::from_millis(50);

fn is_process_alive(process_id: &str) -> io::Result<bool> {
    let existence_check = Command::new(KILL_PROGRAM)
        .args([PROCESS_EXISTS_SIGNAL, process_id])
        .output()?;
    Ok(existence_check.status.success())
}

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
