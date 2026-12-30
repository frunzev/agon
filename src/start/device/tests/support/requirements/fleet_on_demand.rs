use crate::support::requirements::fleet::Fleet;

const MISSING_FLEET_TEXT: &str = "the fleet is missing";

#[derive(Debug, Default)]
pub struct FleetOnDemand {
    started_fleet: Option<Fleet>,
}

impl FleetOnDemand {
    pub fn get_or_start(
        &mut self,
        start_fleet: impl FnOnce() -> Result<Fleet, String>,
    ) -> Result<&mut Fleet, String> {
        if self.started_fleet.is_none() {
            self.started_fleet = Some(start_fleet()?);
        }

        self.started_fleet
            .as_mut()
            .ok_or_else(|| MISSING_FLEET_TEXT.to_owned())
    }

    pub fn started(&self) -> Option<&Fleet> {
        self.started_fleet.as_ref()
    }
}
