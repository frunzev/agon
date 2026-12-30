use std::sync::Arc;

use super::server_client::ServerClient;
use crate::devices::shared::ServerAddress;

impl ServerClient {
    pub(crate) fn addresses(&self) -> &[ServerAddress] {
        &self.ordered_addresses
    }

    pub(crate) fn split_by_server(&self) -> Vec<Self> {
        let known_servers = self.ordered_addresses.iter().zip(&*self.routes);
        known_servers
            .map(|(address, route)| Self {
                address: address.clone(),
                ordered_addresses: Arc::new(vec![address.clone()]),
                routes: Arc::new(vec![route.clone()]),
                preferred_route: Arc::default(),
            })
            .collect()
    }
}
