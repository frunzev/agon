use std::net::IpAddr;

use agon_modules::devices::{FrontDoor, PeerError};
use proptest::prelude::*;

use crate::link::front_door_properties::town::{
    ANY_PORT, any_own_ip, build_runtime,
};
use crate::link::own_machine::inside_own_machine;

const PORT_CASES: u32 = 8;

fn open_beside_each_other(
    machine_count: usize,
    ip: IpAddr,
) -> Result<Vec<u16>, PeerError> {
    let first = FrontDoor::open(ip, &[], inside_own_machine())?;
    let taken_port = first.place().port();
    let mut front_doors = vec![first];
    for _ in 1..machine_count {
        let beside = FrontDoor::open(ip, &[taken_port], inside_own_machine())?;
        front_doors.push(beside);
    }
    let mut ports = Vec::new();
    for front_door in &front_doors {
        ports.push(front_door.place().port());
    }
    Ok(ports)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(PORT_CASES))]

    #[test]
    fn test_open_property_a_taken_port_is_replaced_by_a_free_one(
        machine_count in 1_usize..5,
        ip in any_own_ip(),
    ) {
        let runtime = build_runtime()?;
        let _inside_runtime = runtime.enter();

        let mut ports = open_beside_each_other(machine_count, ip)?;

        ports.sort_unstable();
        ports.dedup();
        prop_assert_eq!(ports.len(), machine_count);
        prop_assert!(!ports.contains(&ANY_PORT));
    }

    #[test]
    fn test_open_property_a_closed_front_door_frees_its_port(
        reopening_count in 1_usize..4,
        ip in any_own_ip(),
    ) {
        let places = build_runtime()?.block_on(async {
            let mut front_door =
                FrontDoor::open(ip, &[], inside_own_machine())?;
            let mut places = vec![front_door.place()];
            for _ in 0..reopening_count {
                let port = front_door.place().port();
                drop(front_door);
                tokio::task::yield_now().await;
                front_door =
                    FrontDoor::open(ip, &[port], inside_own_machine())?;
                places.push(front_door.place());
            }
            Ok::<_, PeerError>(places)
        })?;

        prop_assert!(places.iter().all(|place| *place == places[0]));
    }

    #[test]
    fn test_open_property_the_first_free_preferred_port_is_chosen(
        taken_count in 0_usize..4,
        spare_count in 0_usize..3,
        ip in any_own_ip(),
    ) {
        let (chosen, expected) = build_runtime()?.block_on(async {
            let mut taken = Vec::new();
            let mut free = Vec::new();
            for _ in 0..taken_count {
                taken.push(FrontDoor::open(ip, &[], inside_own_machine())?);
            }
            for _ in 0..=spare_count {
                free.push(FrontDoor::open(ip, &[], inside_own_machine())?);
            }

            let mut ports = Vec::new();
            for front_door in taken.iter().chain(&free) {
                ports.push(front_door.place().port());
            }
            drop(free);
            tokio::task::yield_now().await;
            let opened = FrontDoor::open(ip, &ports, inside_own_machine())?;
            Ok::<_, PeerError>((opened.place().port(), ports[taken_count]))
        })?;

        prop_assert_eq!(chosen, expected);
    }
}
