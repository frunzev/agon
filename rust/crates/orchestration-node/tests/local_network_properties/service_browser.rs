use std::fmt;
use std::time::{Duration, Instant};

use mdns_sd::{Receiver, ResolvedService, ServiceDaemon, ServiceEvent};

use crate::local_network_properties::announcing::{
    APP_SERVER_SERVICE_TYPE, SERVER_ADDRESS_PROPERTY, start_loopback_daemon,
};
use crate::support::test_device::describe;

pub struct ServiceBrowser {
    daemon: ServiceDaemon,
    events: Receiver<ServiceEvent>,
}

impl ServiceBrowser {
    pub fn start() -> Result<Self, String> {
        let daemon = start_loopback_daemon()?;
        let events =
            daemon.browse(APP_SERVER_SERVICE_TYPE).map_err(describe)?;
        Ok(Self { daemon, events })
    }

    pub fn next_event(
        &self,
        deadline: Instant,
        timeout_problem: &str,
    ) -> Result<ServiceEvent, String> {
        let remaining = deadline.saturating_duration_since(Instant::now());
        self.events
            .recv_timeout(remaining)
            .map_err(|_| timeout_problem.to_owned())
    }

    pub fn wait_for_resolved<Found>(
        &self,
        wanted_address: &str,
        limit: Duration,
        timeout_problem: &str,
        read_found: fn(&ResolvedService) -> Found,
    ) -> Result<Found, String> {
        let deadline = Instant::now() + limit;
        loop {
            let event = self.next_event(deadline, timeout_problem)?;
            let ServiceEvent::ServiceResolved(service) = event else {
                continue;
            };
            let announced =
                service.get_property_val_str(SERVER_ADDRESS_PROPERTY);
            if announced == Some(wanted_address) {
                return Ok(read_found(&service));
            }
        }
    }
}

impl fmt::Debug for ServiceBrowser {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ServiceBrowser")
            .finish_non_exhaustive()
    }
}

impl Drop for ServiceBrowser {
    fn drop(&mut self) {
        let _stopping = self.daemon.shutdown();
    }
}
