use std::collections::BTreeMap;

use agon_modules::agents::{
    AgentPlace, AgentSandbox, ContainerNetwork, SandboxKind, choose_sandbox,
    find_sandbox_place, open_sandbox_for_step,
};
use agon_modules::workflows::StepLimits;
use proptest::collection::vec;
use proptest::prelude::*;

use crate::support::runner::fake_agent::test_container;

const MAXIMUM_SANDBOXES: usize = 4;

fn any_sandbox() -> impl Strategy<Value = AgentSandbox> {
    let kinds = vec![
        SandboxKind::LocalProcess,
        SandboxKind::Container,
        SandboxKind::MicroVirtualMachine,
    ];
    (
        proptest::sample::select(kinds),
        vec("[a-z]{1,8}\\.com", 0..2),
    )
        .prop_map(|(kind, allowed_hosts)| AgentSandbox {
            kind,
            container: test_container(),
            allowed_hosts,
            environment: BTreeMap::new(),
            network: ContainerNetwork::Closed,
        })
}

fn any_place() -> impl Strategy<Value = AgentPlace> {
    prop_oneof![Just(AgentPlace::Container), Just(AgentPlace::LocalProcess)]
}

fn find_first_in(
    sandboxes: &[AgentSandbox],
    place: AgentPlace,
) -> Option<&AgentSandbox> {
    sandboxes
        .iter()
        .find(|sandbox| find_sandbox_place(sandbox.kind) == Some(place))
}

proptest! {
    #[test]
    fn test_choose_sandbox_property_only_the_container_replaces_a_wish(
        sandboxes in vec(any_sandbox(), 0..MAXIMUM_SANDBOXES),
        wanted in any_place(),
    ) {
        let chosen = choose_sandbox(&sandboxes, Some(wanted));

        let expected = find_first_in(&sandboxes, wanted)
            .or_else(|| find_first_in(&sandboxes, AgentPlace::Container));
        prop_assert_eq!(chosen, expected);
    }

    #[test]
    fn test_choose_sandbox_property_no_wish_takes_the_first_offered_place(
        sandboxes in vec(any_sandbox(), 0..MAXIMUM_SANDBOXES),
    ) {
        let chosen = choose_sandbox(&sandboxes, None);

        let first_offered = sandboxes
            .iter()
            .find(|sandbox| find_sandbox_place(sandbox.kind).is_some());
        prop_assert_eq!(chosen, first_offered);
    }

    #[test]
    fn test_open_sandbox_for_step_property_only_adds_the_step_sites(
        sandbox in any_sandbox(),
        allowed_hosts in vec("[a-z]{1,8}\\.org", 0..3),
    ) {
        let limits = StepLimits {
            time_limit_seconds: None,
            allowed_hosts: allowed_hosts.clone(),
        };

        let opened = open_sandbox_for_step(&sandbox, &limits);

        let expected_hosts =
            [sandbox.allowed_hosts.clone(), allowed_hosts].concat();
        prop_assert_eq!(&opened.allowed_hosts, &expected_hosts);
        let closed_again = AgentSandbox {
            allowed_hosts: sandbox.allowed_hosts.clone(),
            ..opened
        };
        prop_assert_eq!(closed_again, sandbox);
    }
}
