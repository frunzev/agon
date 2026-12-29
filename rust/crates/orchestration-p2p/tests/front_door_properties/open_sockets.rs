use std::collections::BTreeSet;
use std::fs::{read_dir, read_link, read_to_string};
use std::io;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

const OWN_FILES: &str = "/proc/self/fd";
const SOCKET_TABLES: [&str; 4] = [
    "/proc/self/net/udp",
    "/proc/self/net/udp6",
    "/proc/self/net/tcp",
    "/proc/self/net/tcp6",
];
const PLACE_COLUMN: usize = 1;
const SOCKET_COLUMN: usize = 9;
const OLDER_IP_LENGTH: usize = 8;
const HEXADECIMAL: u32 = 16;

/// Lists the addresses at which this whole program can be reached, as the
/// system sees them.
pub fn list_own_ips() -> io::Result<Vec<IpAddr>> {
    let mut own_sockets = BTreeSet::new();
    for file in read_dir(OWN_FILES)? {
        // A file may be closed by another test in the meantime.
        if let Ok(target) = read_link(file?.path()) {
            own_sockets.insert(target.to_string_lossy().into_owned());
        }
    }

    let mut own_ips = Vec::new();
    for table in SOCKET_TABLES {
        for line in read_to_string(table)?.lines().skip(1) {
            let columns = Vec::from_iter(line.split_whitespace());
            let socket = format!("socket:[{}]", columns[SOCKET_COLUMN]);
            if own_sockets.contains(&socket) {
                let place = columns[PLACE_COLUMN];
                own_ips.push(read_ip(place).map_err(io::Error::other)?);
            }
        }
    }
    Ok(own_ips)
}

fn read_ip(place: &str) -> Result<IpAddr, String> {
    let digits = place.split(':').next().unwrap_or_default();
    let ip = if digits.len() == OLDER_IP_LENGTH {
        let word = u32::from_str_radix(digits, HEXADECIMAL);
        word.map(|word| IpAddr::V4(Ipv4Addr::from(word.to_ne_bytes())))
    } else {
        u128::from_str_radix(digits, HEXADECIMAL).map(|words| {
            let mut bytes = words.to_be_bytes();
            for word in bytes.as_chunks_mut::<4>().0 {
                *word = u32::from_be_bytes(*word).to_ne_bytes();
            }
            IpAddr::V6(Ipv6Addr::from(bytes)).to_canonical()
        })
    };
    ip.map_err(|_| format!("{place} is no address"))
}
