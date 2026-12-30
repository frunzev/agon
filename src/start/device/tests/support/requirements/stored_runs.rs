use agon_modules::devices::RunRecord;

use crate::support::requirements::fleet_server::FleetServer;

pub fn read_stored_run(
    server: &FleetServer,
    run_id: &str,
) -> Result<RunRecord, String> {
    let stored_state = server.read_stored_state()?;
    let stored_run = stored_state
        .runs
        .into_values()
        .find(|record| record.run.id.0.to_string() == run_id);
    stored_run.ok_or_else(|| "the app server holds no such run".to_owned())
}
