use std::net::{Ipv4Addr, TcpListener};
use std::ops::Range;
use std::process;
use std::sync::atomic::{AtomicU32, Ordering};

// Systems give programs ports from above this range for their own calls, so
// nobody takes the port of a device that is just starting again.
const LASTING_PORTS: Range<u16> = 20_000..32_000;
const PORTS_PER_PROGRAM: u32 = 211;
const NO_FREE_PORT: &str = "no port is free on this computer";

static PICKED_PORT_COUNT: AtomicU32 = AtomicU32::new(0);

pub fn pick_free_port() -> Result<u16, String> {
    let first = process::id().wrapping_mul(PORTS_PER_PROGRAM);
    for _ in LASTING_PORTS {
        let picked = PICKED_PORT_COUNT.fetch_add(1, Ordering::Relaxed);
        let turn = first.wrapping_add(picked);
        let port_count = u32::from(LASTING_PORTS.end - LASTING_PORTS.start);
        let offset = u16::try_from(turn % port_count);
        let port = LASTING_PORTS.start + offset.unwrap_or_default();
        if TcpListener::bind((Ipv4Addr::LOCALHOST, port)).is_ok() {
            return Ok(port);
        }
    }
    Err(NO_FREE_PORT.to_owned())
}
