use zeroize::Zeroizing;

pub const ENDPOINT_SECRET_LENGTH: usize = 32;

pub type EndpointSecret = Zeroizing<[u8; ENDPOINT_SECRET_LENGTH]>;
