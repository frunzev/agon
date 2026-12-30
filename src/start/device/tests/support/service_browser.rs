use std::fmt;
use std::time::{Duration, Instant};

use mdns_sd::{
    IfKind, Receiver, ResolvedService, ServiceDaemon, ServiceEvent,
};

use crate::support::error_description::describe;

pub const APP_SERVER_SERVICE_TYPE: &str = "_agentorch._tcp.local.";

pub fn start_loopback_daemon() -> Result<ServiceDaemon, String> {
    let daemon = ServiceDaemon::new().map_err(describe)?;
    daemon.disable_interface(IfKind::All).map_err(describe)?;
    daemon
        .enable_interface(IfKind::LoopbackV4)
        .map_err(describe)?;
    Ok(daemon)
}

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
        is_wanted: impl Fn(&ResolvedService) -> bool,
        limit: Duration,
        timeout_problem: &str,
        read_found: fn(&ResolvedService) -> Found,
    ) -> Result<Found, String> {
        let deadline = Instant::now() + limit;
        loop {
            let event = self.next_event(deadline, timeout_problem)?;
            if let ServiceEvent::ServiceResolved(service) = event
                && is_wanted(&service)
            {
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
