use std::time::Duration;

use mdns_sd::ResolvedService;

use crate::local_network_properties::service_browser::ServiceBrowser;

const NOT_ANNOUNCED: &str = "the wanted server was not announced in time";

pub type AnnouncedText = (String, String);

#[derive(Debug)]
pub struct WatchedAnnouncement {
    pub full_name: String,
    pub host_name: String,
    pub port: u16,
    pub properties: Vec<AnnouncedText>,
}

#[derive(Debug)]
pub struct AnnouncementBrowser {
    browser: ServiceBrowser,
}

fn describe_resolved(service: &ResolvedService) -> WatchedAnnouncement {
    let mut properties = Vec::new();
    for property in service.get_properties().iter() {
        let value = property.val_str().to_owned();
        properties.push((property.key().to_owned(), value));
    }
    WatchedAnnouncement {
        full_name: service.get_fullname().to_owned(),
        host_name: service.get_hostname().to_owned(),
        port: service.get_port(),
        properties,
    }
}

impl AnnouncementBrowser {
    pub fn start() -> Result<Self, String> {
        let browser = ServiceBrowser::start()?;
        Ok(Self { browser })
    }

    pub fn wait_for_announcement(
        &self,
        wanted_address: &str,
        limit: Duration,
    ) -> Result<WatchedAnnouncement, String> {
        self.browser.wait_for_resolved(
            wanted_address,
            limit,
            NOT_ANNOUNCED,
            describe_resolved,
        )
    }
}
