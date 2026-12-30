use std::io;
use std::net::{Ipv4Addr, TcpListener};
use std::path::Path;

use agon_modules::agents::{ContainerEngine, describe_network_search};
use agon_modules::tasks::RunOutcome;
use proptest::prelude::*;

use crate::run_agent::device::runner::gated_agents::{
    GatedAgent, NOTHING_LEFT, quiet_server,
};
use crate::run_agent::device::runner::other_runner::OtherRunner;
use crate::support::runner::event_queries::failure_reasons;
use crate::support::runner::fake_agent::ALLOWED_HOST;
use crate::support::runner::support::{TestResult, to_case_error};

const GATE_CASES: u32 = 3;
const CLOSED_GATEWAY: &str =
    "com.docker.network.bridge.gateway_mode_ipv4=isolated";
const NEEDED_ARGUMENTS: [&str; 3] = ["--internal", "--entrypoint", "connect"];
const NOT_LIMITED_START: &str =
    "could not limit which sites the agent reaches";
const ENGINE_REASON: &str = "the engine refuses";

fn open_neighbour() -> io::Result<TcpListener> {
    let neighbour = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    neighbour.set_nonblocking(true)?;
    Ok(neighbour)
}

fn describe_direct_visit(neighbour: &TcpListener) -> io::Result<String> {
    let address = neighbour.local_addr()?;
    Ok(format!("--noproxy '*' 'http://{address}'"))
}

fn describe_gate_end(runner_data: &Path) -> String {
    let search = describe_network_search(ContainerEngine::Docker, runner_data);
    let search_arguments = search.arguments.join("' '");
    format!(
        "docker rm --force \"$(docker '{search_arguments}')\"\n\
         rm '{}'/*.lock",
        runner_data.display()
    )
}

fn collect_visit_answers(gated: &mut GatedAgent) -> TestResult<String> {
    gated.agent.finish();
    let (outcome, events) = gated.run_until_removed(quiet_server())?;
    if outcome != RunOutcome::Finished {
        let reasons = failure_reasons(&events);
        return Err(format!("{outcome:?}: {reasons:?}").into());
    }
    Ok(gated.read_answers()?)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(GATE_CASES))]

    #[test]
    fn test_open_container_gate_property_only_allowed_hosts_are_reached(
        is_older_engine in any::<bool>(),
        other_host in "[a-z]{1,8}\\.example",
    ) {
        let mut gated = GatedAgent::prepare().map_err(to_case_error)?;
        if is_older_engine {
            gated.engine.refuse(CLOSED_GATEWAY)?;
        }
        let neighbour = open_neighbour()?;
        gated.visit(&format!("'https://{ALLOWED_HOST}'"));
        gated.visit(&format!("'https://{other_host}'"));
        gated.visit(&describe_direct_visit(&neighbour)?);

        let answers =
            collect_visit_answers(&mut gated).map_err(to_case_error)?;

        prop_assert_eq!(answers, "200 403 000 ");
        prop_assert!(neighbour.accept().is_err());
    }
}

#[test]
fn test_open_container_gate_property_a_dead_gate_opens_nothing()
-> TestResult<()> {
    let mut gated = GatedAgent::prepare()?;
    let neighbour = open_neighbour()?;
    let allowed_visit = format!("'https://{ALLOWED_HOST}'");
    let gate_end = describe_gate_end(gated.runner_data());
    gated.visit(&allowed_visit);
    gated.agent.run_shell(&gate_end);
    gated.visit(&allowed_visit);
    gated.visit(&describe_direct_visit(&neighbour)?);

    let answers = collect_visit_answers(&mut gated)?;

    assert_eq!(answers, "200 000 000 ");
    assert!(neighbour.accept().is_err());
    assert_eq!(gated.list_names()?, NOTHING_LEFT);
    Ok(())
}

#[test]
fn test_open_container_gate_property_no_run_uses_the_gate_of_another()
-> TestResult<()> {
    let mut gated = GatedAgent::prepare()?;
    let other_runner = OtherRunner::start_beside(&gated)?;
    let other_gate = other_runner.wait_for_gate()?;
    let running = gated.list_names()?;
    gated.visit(&format!("--proxy '{other_gate}' 'https://{ALLOWED_HOST}'"));
    gated.visit(&format!("'https://{ALLOWED_HOST}'"));

    let answers = collect_visit_answers(&mut gated)?;

    assert_eq!(answers, "000 200 ");
    assert_eq!(gated.list_names()?, running);

    drop(other_runner);
    gated.start_runner_until_left(0)
}

#[test]
fn test_limit_container_network_property_without_a_gate_no_agent_starts()
-> TestResult<()> {
    for refused_argument in NEEDED_ARGUMENTS {
        let mut gated = GatedAgent::prepare()?;
        gated.engine.refuse(refused_argument)?;
        let started = gated.name_record("started.txt");
        gated
            .agent
            .run_shell(&format!(": > '{}'", started.display()));
        gated.agent.finish();

        let (outcome, events) = gated.run_until_removed(quiet_server())?;

        let reasons = failure_reasons(&events);
        assert_eq!(outcome, RunOutcome::Failed);
        assert_eq!(reasons.len(), 1);
        assert!(reasons[0].starts_with(NOT_LIMITED_START));
        assert!(reasons[0].contains(ENGINE_REASON));
        assert!(!started.exists());
        assert_eq!(gated.list_names()?, NOTHING_LEFT);
    }
    Ok(())
}
