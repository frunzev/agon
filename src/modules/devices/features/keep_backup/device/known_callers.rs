use std::sync::Arc;
use std::time::{Duration, Instant};

use chrono::Utc;
use tokio::task::JoinError;
use tokio::time::timeout;

use crate::devices::shared::{
    CALLERS_NOT_KNOWN_FAILURE, EndpointKeys, HostedEndpoint,
    NOT_ANNOUNCED_FAILURE, NodeError, PairingCode, PeerAddress,
    ServerAnnouncement, SharedServer, find_visitor_secret, list_known_callers,
    log_failure,
};

const RECHECK_INTERVAL: Duration = Duration::from_secs(1);
const FAREWELL: Duration = Duration::from_secs(2);

#[derive(Debug)]
struct Visitor {
    code: PairingCode,
    address: PeerAddress,
    last_welcome: Instant,
}

#[derive(Debug, Default)]
struct CallerBook {
    visitors: Vec<Visitor>,
    known_addresses: Vec<PeerAddress>,
}

pub async fn keep_callers_known(
    server: SharedServer,
    endpoint: Arc<HostedEndpoint>,
    mut announcement: ServerAnnouncement,
) {
    let mut revisions = server.subscribe_to_revisions();
    let mut callers = CallerBook::default();
    loop {
        let refreshed = callers.refresh(&server, &endpoint).await;
        log_failure(CALLERS_NOT_KNOWN_FAILURE, refreshed);
        let renewed = announcement.renew(
            &endpoint.address(),
            !callers.visitors.is_empty(),
            endpoint.front_door(),
        );
        log_failure(NOT_ANNOUNCED_FAILURE, renewed);
        let _changed_or_late =
            timeout(RECHECK_INTERVAL, revisions.changed()).await;
    }
}

impl CallerBook {
    async fn refresh(
        &mut self,
        server: &SharedServer,
        endpoint: &HostedEndpoint,
    ) -> Result<(), NodeError> {
        let callers =
            server.read(|state| Ok(list_known_callers(state, Utc::now())))?;
        let server_address = endpoint.address();
        self.welcome_visitors(callers.open_codes, &server_address)
            .await?;

        let mut addresses = callers.addresses;
        for visitor in &self.visitors {
            addresses.push(visitor.address.clone());
        }
        if self.known_addresses != addresses {
            self.known_addresses = addresses;
            endpoint.know_only(&self.known_addresses)?;
        }
        Ok(())
    }

    async fn welcome_visitors(
        &mut self,
        open_codes: Vec<PairingCode>,
        server_address: &PeerAddress,
    ) -> Result<(), JoinError> {
        let now = Instant::now();
        for code in open_codes {
            let known_visitor =
                self.visitors.iter_mut().find(|known| known.code == code);
            if let Some(visitor) = known_visitor {
                visitor.last_welcome = now;
                continue;
            }
            let address = find_visitor_address(&code, server_address).await?;
            self.visitors.push(Visitor {
                code,
                address,
                last_welcome: now,
            });
        }
        self.visitors.retain(|visitor| {
            now.duration_since(visitor.last_welcome) < FAREWELL
        });
        Ok(())
    }
}

async fn find_visitor_address(
    code: &PairingCode,
    server_address: &PeerAddress,
) -> Result<PeerAddress, JoinError> {
    let visitor_secret = find_visitor_secret(code, server_address).await?;
    let visitor_keys = EndpointKeys::from_secret(&visitor_secret);
    Ok(visitor_keys.address_at(Vec::new()))
}
