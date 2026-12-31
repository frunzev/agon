use std::collections::BTreeMap;

use agon_modules::devices::{
    DeviceFiles, NodeError, SignedWork, SignedWorkProblem,
};
use agon_shared::ids::RunId;
use chrono::{DateTime, TimeDelta, Utc};
use proptest::collection::vec;
use proptest::prelude::*;
use tempfile::TempDir;
use uuid::Uuid;

use crate::support::property_failure::fail;

const DOMAINS: [&str; 3] = ["approvals-v1", "protection-v1", "workflow-v1"];
const OPEN_AGAIN_CHANCE: f64 = 0.3;

#[derive(Clone, Copy, Debug)]
struct Arrival {
    domain: usize,
    item: u128,
    version: i64,
    run: Option<u128>,
    opens_again: bool,
}

fn arrival() -> impl Strategy<Value = Arrival> {
    (
        0..DOMAINS.len(),
        0..3_u128,
        0..6_i64,
        proptest::option::of(0..3_u128),
        proptest::bool::weighted(OPEN_AGAIN_CHANCE),
    )
        .prop_map(|(domain, item, version, run, opens_again)| Arrival {
            domain,
            item,
            version,
            run,
            opens_again,
        })
}

fn moment(version: i64) -> DateTime<Utc> {
    DateTime::UNIX_EPOCH + TimeDelta::milliseconds(version)
}

fn signed_work(arrival: Arrival) -> SignedWork {
    SignedWork {
        domain: DOMAINS[arrival.domain],
        kind: "settings",
        name: "fix-login".to_owned(),
        id: Uuid::from_u128(arrival.item),
        signed_at: moment(arrival.version),
        kept_by_run: arrival.run.map(|run| RunId(Uuid::from_u128(run))),
    }
}

proptest! {
    #[test]
    fn test_admit_signed_work_property_never_goes_back_to_an_older_version(
        arrivals in vec(arrival(), 1..24),
    ) {
        let folder = TempDir::new().map_err(fail)?;
        let mut files = DeviceFiles::open(folder.path()).map_err(fail)?;
        let mut newest = BTreeMap::new();
        let mut kept = Vec::new();
        for arrival in arrivals {
            if arrival.opens_again {
                files = DeviceFiles::open(folder.path()).map_err(fail)?;
            }
            let item = (arrival.domain, arrival.item);
            let known = newest.get(&item).copied();
            let version = (arrival.run, arrival.version);
            let is_kept = arrival.run.is_some() && kept.contains(&version);
            let is_older = known.is_some_and(|known| arrival.version < known);

            let admitted = files.admit_signed_work(&[signed_work(arrival)]);

            if is_older && !is_kept {
                let is_refused = matches!(
                    admitted,
                    Err(NodeError::SignedWork(
                        SignedWorkProblem::Outdated { .. }
                    ))
                );
                prop_assert!(is_refused, "{admitted:?}");
                continue;
            }
            prop_assert!(admitted.is_ok(), "{admitted:?}");
            let version_now = known.unwrap_or_default().max(arrival.version);
            newest.insert(item, version_now);
            kept.push(version);
        }
    }

    #[test]
    fn test_admit_signed_work_property_one_refusal_changes_nothing(
        version in 1..6_i64,
        newer in 1..6_i64,
    ) {
        let folder = TempDir::new().map_err(fail)?;
        let files = DeviceFiles::open(folder.path()).map_err(fail)?;
        let known = |item, version| signed_work(Arrival {
            domain: 0,
            item,
            version,
            run: None,
            opens_again: false,
        });
        files.admit_signed_work(&[known(1, version)]).map_err(fail)?;

        let mixed = [known(2, version + newer), known(1, version - 1)];
        prop_assert!(files.admit_signed_work(&mixed).is_err());

        prop_assert!(files.admit_signed_work(&[known(2, version)]).is_ok());
    }
}
