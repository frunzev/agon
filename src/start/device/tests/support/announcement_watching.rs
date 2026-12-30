use std::collections::BTreeSet;
use std::net::IpAddr;
use std::time::Duration;

use mdns_sd::ResolvedService;

use crate::support::service_browser::ServiceBrowser;

const NOT_ANNOUNCED: &str = "the wanted server was not announced in time";

pub type AnnouncedText = (String, String);

#[derive(Debug)]
pub struct WatchedAnnouncement {
    pub full_name: String,
    pub host_name: String,
    pub ips: BTreeSet<IpAddr>,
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
    let mut ips = BTreeSet::new();
    for address in service.get_addresses() {
        ips.insert(address.to_ip_addr());
    }
    WatchedAnnouncement {
        full_name: service.get_fullname().to_owned(),
        host_name: service.get_hostname().to_owned(),
        ips,
        port: service.get_port(),
        properties,
    }
}

impl WatchedAnnouncement {
    pub fn list_texts(&self) -> Vec<String> {
        let mut texts = vec![self.full_name.clone(), self.host_name.clone()];
        for (_, value) in &self.properties {
            texts.push(value.clone());
        }
        texts
    }
}

impl AnnouncementBrowser {
    pub fn start() -> Result<Self, String> {
        let browser = ServiceBrowser::start()?;
        Ok(Self { browser })
    }

    pub fn wait_for_announcement(
        &self,
        is_wanted: impl Fn(&ResolvedService) -> bool,
        limit: Duration,
    ) -> Result<WatchedAnnouncement, String> {
        self.browser.wait_for_resolved(
            is_wanted,
            limit,
            NOT_ANNOUNCED,
            describe_resolved,
        )
    }
}
