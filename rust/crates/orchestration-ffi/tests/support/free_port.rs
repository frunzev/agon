use std::net::{Ipv4Addr, TcpListener};

const ANY_FREE_PORT: u16 = 0;

pub fn find_free_port() -> Result<u16, String> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, ANY_FREE_PORT))
        .map_err(|error| error.to_string())?;
    let address = listener.local_addr().map_err(|error| error.to_string())?;
    Ok(address.port())
}
