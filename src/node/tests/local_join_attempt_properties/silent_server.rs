use std::io::ErrorKind;
use std::net::{SocketAddr, UdpSocket};

use orchestration_node::server_address::ServerAddress;
use orchestration_p2p::endpoint_keys::EndpointKeys;
use orchestration_security::peer_addresses::generate_peer_secret;

use crate::local_network_properties::announcing::{
    Announcer, take_silent_port,
};
use crate::support::test_device::describe;

const LONGEST_DATAGRAM: usize = 65_535;

#[derive(Debug)]
pub struct HeardDatagram {
    pub server_number: usize,
    pub caller: SocketAddr,
    pub bytes: Vec<u8>,
}

#[derive(Debug)]
pub struct SilentServers {
    silent_ports: Vec<UdpSocket>,
    _announcer: Announcer,
}

impl SilentServers {
    pub fn start(server_count: usize) -> Result<Self, String> {
        let mut announcer = Announcer::start()?;
        let mut silent_ports = Vec::new();
        for _ in 0..server_count {
            let silent_port = take_silent_port()?;
            silent_port.set_nonblocking(true).map_err(describe)?;
            announce_new_server(&mut announcer, &silent_port)?;
            silent_ports.push(silent_port);
        }
        Ok(Self {
            silent_ports,
            _announcer: announcer,
        })
    }

    pub fn read_heard_datagrams(&self) -> Result<Vec<HeardDatagram>, String> {
        let mut heard_datagrams = Vec::new();
        let mut buffer = vec![0; LONGEST_DATAGRAM];
        for (server_number, port) in self.silent_ports.iter().enumerate() {
            while let Some((length, caller)) = receive_now(port, &mut buffer)?
            {
                heard_datagrams.push(HeardDatagram {
                    server_number,
                    caller,
                    bytes: buffer[..length].to_vec(),
                });
            }
        }
        Ok(heard_datagrams)
    }
}

fn announce_new_server(
    announcer: &mut Announcer,
    silent_port: &UdpSocket,
) -> Result<(), String> {
    let port = silent_port.local_addr().map_err(describe)?.port();
    let secret = generate_peer_secret().map_err(describe)?;
    let keys = EndpointKeys::from_secret(&secret);
    let address = ServerAddress::Peer(keys.address_at(Vec::new()));
    announcer.announce_server_address(&address.to_string(), port)
}

fn receive_now(
    silent_port: &UdpSocket,
    buffer: &mut [u8],
) -> Result<Option<(usize, SocketAddr)>, String> {
    match silent_port.recv_from(buffer) {
        Ok(arrival) => Ok(Some(arrival)),
        Err(problem) if problem.kind() == ErrorKind::WouldBlock => Ok(None),
        Err(problem) => Err(describe(problem)),
    }
}
