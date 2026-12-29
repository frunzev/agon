use std::time::{Duration, Instant};

use mdns_sd::{ResolvedService, ServiceEvent};
use orchestration_core::peer_address::PeerAddress;
use orchestration_node::local_network::read_known_server;

use crate::hosting_properties::hosting_desk::read_hosted_peer_address;
use crate::support::hosting_steps::{HostingDevice, start_hosting_device};
use crate::support::service_browser::ServiceBrowser;
use crate::support::waiting::wait_for;

const SEARCH_LIMIT: Duration = Duration::from_secs(30);
const ATTEMPT_LIMIT: Duration = Duration::from_secs(10);
const ANNOUNCEMENT_LIMIT: Duration = Duration::from_secs(90);
const ANNOUNCEMENT_DESCRIPTION: &str = "the server to be announced";
const NOT_ANNOUNCED: &str = "the server was not announced in time";
const NOT_WITHDRAWN: &str = "the announcement was not withdrawn in time";

#[derive(Debug)]
pub struct ResolvedAnnouncement {
    pub full_name: String,
    pub port: u16,
}

#[derive(Debug)]
pub struct AnnouncementWatch {
    browser: ServiceBrowser,
}

#[derive(Debug)]
pub struct AnnouncedHosting {
    pub hosting: HostingDevice,
    pub watch: AnnouncementWatch,
    pub announced: ResolvedAnnouncement,
}

pub fn is_announced_by(
    server: &PeerAddress,
) -> impl Fn(&ResolvedService) -> bool {
    |service| read_known_server(service, server).is_some()
}

pub fn host_and_watch() -> Result<AnnouncedHosting, String> {
    let hosting = start_hosting_device()?;
    let peer_address = read_hosted_peer_address(&hosting.device)?;
    let (watch, announced) = watch_for_announcement(&peer_address)?;
    Ok(AnnouncedHosting {
        hosting,
        watch,
        announced,
    })
}

pub fn watch_for_announcement(
    server: &PeerAddress,
) -> Result<(AnnouncementWatch, ResolvedAnnouncement), String> {
    wait_for(ANNOUNCEMENT_LIMIT, ANNOUNCEMENT_DESCRIPTION, || {
        let watch = AnnouncementWatch {
            browser: ServiceBrowser::start()?,
        };
        let announced = watch.browser.wait_for_resolved(
            is_announced_by(server),
            ATTEMPT_LIMIT,
            NOT_ANNOUNCED,
            read_resolved_announcement,
        );
        match announced {
            Ok(announced) => Ok(Some((watch, announced))),
            Err(problem) if problem == NOT_ANNOUNCED => Ok(None),
            Err(problem) => Err(problem),
        }
    })
}

fn read_resolved_announcement(
    service: &ResolvedService,
) -> ResolvedAnnouncement {
    ResolvedAnnouncement {
        full_name: service.get_fullname().to_owned(),
        port: service.get_port(),
    }
}

impl AnnouncementWatch {
    pub fn wait_for_withdrawal(&self, full_name: &str) -> Result<(), String> {
        let deadline = Instant::now() + SEARCH_LIMIT;
        loop {
            let event = self.browser.next_event(deadline, NOT_WITHDRAWN)?;
            let ServiceEvent::ServiceRemoved(_, removed_name) = event else {
                continue;
            };
            if removed_name == full_name {
                return Ok(());
            }
        }
    }
}
