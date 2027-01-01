use std::io::Error;

use super::engine_calls::call_engine;
use crate::agents::shared::{
    SandboxEngine, has_opened, list_sites, opens_only,
};

const SITES_NOT_LIMITED: &str =
    "the reachable sites cannot be limited, so no agent starts";

pub(super) async fn open_sites(
    engine: &SandboxEngine,
    machine: &str,
    hosts: &[String],
) -> Result<(), Error> {
    let sites = list_sites(hosts);
    let asking = engine.describe_machine_rules(machine);
    let mut rules = call_engine(&asking).await?;
    if !has_opened(&rules, machine, &sites) {
        call_engine(&engine.describe_opening(machine, hosts)).await?;
        rules = call_engine(&asking).await?;
    }
    if !opens_only(&rules, machine, &sites) {
        return Err(Error::other(SITES_NOT_LIMITED));
    }
    Ok(())
}
