use std::path::Path;

use agon_modules::agents::{
    AgentSandbox, MachineRemovals, PRIVATE_PLACES, SandboxKind,
    SandboxMachine, describe_exports, list_sites, open_sandbox,
    remove_leftover_machines,
};
use proptest::prelude::*;

use super::sandbox_desk::{
    Desk, ENGINE_CASES, TASK_FOLDER, any_hosts, any_secret, prepare_desk,
};
use crate::support::property_failure::fail;

const ENVIRONMENT_NOTE: &str = ".agon/environment";

proptest! {
    #![proptest_config(ProptestConfig::with_cases(ENGINE_CASES))]

    #[test]
    fn test_open_sandbox_property_opens_only_its_sites_and_leaves_nothing(
        hosts in any_hosts(),
        secret in any_secret(),
    ) {
        let desk = prepare_desk().map_err(fail)?;
        let removals = MachineRemovals::default();

        let (opened, machine) = desk.runtime.block_on(open_sandbox(
            desk.sandbox(&hosts, &secret),
            Path::new(TASK_FOLDER),
            &removals,
        )).map_err(fail)?;

        let machines = desk.simulated.list_machines().map_err(fail)?;
        prop_assert_eq!(machines.len(), 1);
        prop_assert_eq!(opened.machine.as_ref(), Some(&machines[0].name));
        let note = machines[0].home.join(ENVIRONMENT_NOTE);
        let environment = std::fs::read_to_string(note).map_err(fail)?;
        let expected = describe_exports(
            &desk.sandbox(&hosts, &secret).environment,
        ).map_err(fail)?;
        prop_assert_eq!(&environment, &*expected);
        let creations = desk.simulated.read_creations().map_err(fail)?;
        prop_assert_eq!(&creations[0].sites, &list_sites(&hosts));
        for place in PRIVATE_PLACES {
            prop_assert!(creations[0].has_pair("--deny-network", place));
        }
        desk.runtime.block_on(async {
            drop(machine);
            removals.wait_until_done().await;
        });
        let machines = desk.simulated.list_machines().map_err(fail)?;
        prop_assert!(machines.is_empty());
        prop_assert!(!desk.is_ever_told(&secret).map_err(fail)?);
    }

    #[test]
    fn test_open_sandbox_property_a_loose_program_never_gets_an_agent(
        hosts in any_hosts(),
        leaves_network_open in any::<bool>(),
    ) {
        let desk = prepare_desk().map_err(fail)?;
        if leaves_network_open {
            desk.simulated.leave_network_open().map_err(fail)?;
        } else {
            let key = "ssh.agentForwardingEnabled";
            desk.simulated.insist_on(key, "true").map_err(fail)?;
        }
        let removals = MachineRemovals::default();

        let opened = desk.runtime.block_on(open_sandbox(
            desk.sandbox(&hosts, "made-up"),
            Path::new(TASK_FOLDER),
            &removals,
        ));

        prop_assert!(opened.is_err());
        desk.runtime.block_on(removals.wait_until_done());
        let machines = desk.simulated.list_machines().map_err(fail)?;
        prop_assert!(machines.is_empty());
    }

    #[test]
    fn test_open_sandbox_property_the_computer_itself_starts_no_machine(
        hosts in any_hosts(),
    ) {
        let desk = prepare_desk().map_err(fail)?;
        let sandbox = AgentSandbox {
            kind: SandboxKind::LocalProcess,
            ..desk.sandbox(&hosts, "made-up")
        };

        let (opened, machine) = desk.runtime.block_on(open_sandbox(
            sandbox.clone(),
            Path::new(TASK_FOLDER),
            &MachineRemovals::default(),
        )).map_err(fail)?;

        prop_assert_eq!(opened, sandbox);
        prop_assert!(machine.is_none());
        let calls = desk.simulated.read_calls().map_err(fail)?;
        prop_assert!(calls.is_empty());
    }

    #[test]
    fn test_remove_leftover_machines_property_a_working_one_stays(
        secret in any_secret(),
    ) {
        let desk = prepare_desk().map_err(fail)?;
        let removals = MachineRemovals::default();
        let Desk { engine, runtime, .. } = &desk;
        let (_opened, working) = runtime.block_on(open_sandbox(
            desk.sandbox(&[], &secret),
            Path::new(TASK_FOLDER),
            &removals,
        )).map_err(fail)?;
        let left = engine.describe_creation("run.left.1");
        let leaving = agon_shared::processes::run_to_its_end(&left);
        runtime.block_on(leaving).map_err(fail)?;
        let machines = desk.simulated.list_machines().map_err(fail)?;
        prop_assert_eq!(machines.len(), 2);

        runtime.block_on(remove_leftover_machines(engine));

        let machines = desk.simulated.list_machines().map_err(fail)?;
        let names: Vec<&str> =
            machines.iter().map(|machine| machine.name.as_str()).collect();
        let working_name = working.as_ref().map(SandboxMachine::name);
        prop_assert_eq!(names, Vec::from_iter(working_name));
        runtime.block_on(async {
            drop(working);
            removals.wait_until_done().await;
        });
    }
}
