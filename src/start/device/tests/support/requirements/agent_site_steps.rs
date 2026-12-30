use std::collections::BTreeMap;

use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::support::requirements::listed_runners::{
    list_runners, wait_for_runner_online,
};
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::secure_world::SecureWorld;

const SITES_OF_AGENTS: [(&str, &[&str]); 3] = [
    ("Claude Code", &["anthropic.com", "claude.ai"]),
    ("Codex", &["openai.com", "chatgpt.com"]),
    ("Gemini CLI", &["googleapis.com", "google.com"]),
];

fn find_sites_of(agent_name: &str) -> Result<&'static [&'static str], String> {
    let sites = BTreeMap::from(SITES_OF_AGENTS);
    let found = sites.get(agent_name).copied();
    found.ok_or_else(|| format!("no agent is named {agent_name}"))
}

fn read_open_sites(
    world: &mut SecureWorld,
    captures: &StepCaptures,
) -> Result<(usize, usize), String> {
    let runner_name = captured(captures, 0)?;
    let sites = find_sites_of(&captured(captures, 1)?)?;
    let fleet = world.fleet()?;
    let device_id = fleet.runner(&runner_name)?.device_id.clone();
    wait_for_runner_online(fleet, &device_id)?;

    let listed = list_runners(fleet)?;
    let entry = listed
        .iter()
        .find(|entry| entry["runner"]["device_id"] == device_id.as_str())
        .ok_or_else(|| format!("{runner_name} is not listed"))?;
    let hosts = entry["runner"]["allowed_hosts"].as_array();
    let hosts = hosts.ok_or("the runner names no sites")?;
    let open_count = sites
        .iter()
        .filter(|site| {
            hosts
                .iter()
                .filter_map(|host| host.as_str())
                .any(|host| host.ends_with(**site))
        })
        .count();
    Ok((open_count, sites.len()))
}

fn check_sites_open(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let (open_count, site_count) = read_open_sites(world, captures)?;
    if open_count != site_count {
        return Err(format!("only {open_count} of {site_count} are open"));
    }
    Ok(())
}

fn check_sites_closed(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let (open_count, _site_count) = read_open_sites(world, captures)?;
    if open_count != 0 {
        return Err(format!("{open_count} of the sites are open"));
    }
    Ok(())
}

pub const AGENT_SITE_STEPS: &[StepDefinition<SecureWorld>] = &[
    StepDefinition {
        pattern: "the agents on {string} can reach the sites of {string}",
        handler: check_sites_open,
    },
    StepDefinition {
        pattern: "the agents on {string} cannot reach the sites of {string}",
        handler: check_sites_closed,
    },
];
