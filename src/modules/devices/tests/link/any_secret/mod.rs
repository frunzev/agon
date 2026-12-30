use agon_modules::devices::EndpointSecret;
use proptest::prelude::*;

pub fn any_secret() -> impl Strategy<Value = EndpointSecret> {
    any::<[u8; 32]>().prop_map(EndpointSecret::new)
}
