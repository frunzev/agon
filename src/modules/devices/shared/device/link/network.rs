use std::net::{IpAddr, SocketAddr};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Network {
    pub own_ip: IpAddr,
    pub prefix_length: u8,
}

impl Network {
    #[must_use]
    pub fn contains(&self, ip: IpAddr) -> bool {
        let shared_bits = match (self.own_ip, ip.to_canonical()) {
            (IpAddr::V4(own_ip), IpAddr::V4(ip)) => {
                (own_ip.to_bits() ^ ip.to_bits()).leading_zeros()
            }
            (IpAddr::V6(own_ip), IpAddr::V6(ip)) => {
                (own_ip.to_bits() ^ ip.to_bits()).leading_zeros()
            }
            _ => return false,
        };
        shared_bits >= u32::from(self.prefix_length)
    }
}

#[must_use]
pub fn write_plainly(place: SocketAddr) -> SocketAddr {
    SocketAddr::new(place.ip().to_canonical(), place.port())
}
