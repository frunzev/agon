use proptest::prelude::*;
use proptest::sample::Index;

use crate::run_task::device::runner_host_properties::live_link_steps::{
    QUIET_PERIOD, link_side,
};
use crate::run_task::device::runner_host_properties::run_view_steps::{
    LOST_AT_FIELD, stays_linked, wait_for_server_link,
};
use crate::run_task::device::runner_host_properties::watcher_steps::{
    close_watchers, link_and_wait, open_watchers, unlink_and_wait,
};
use crate::support::node_runtime_properties::watch_desk::LOCAL_NETWORK_LINK;
use crate::support::property_failure::fail;

const COUNT_CASES: u32 = 1;
const MOST_WATCHERS: usize = 3;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(COUNT_CASES))]

    #[test]
    fn test_see_off_property_a_leaving_watcher_keeps_the_others_linked(
        watcher_count in 2..=MOST_WATCHERS,
        leaving_choice in any::<Index>(),
    ) {
        let side = link_side().map_err(fail)?;
        let _turn = side.take_lone_run_turn();
        let leaving_count = 1 + leaving_choice.index(watcher_count - 1);
        let mut staying = link_and_wait(side, watcher_count).map_err(fail)?;
        let leaving: Vec<_> = staying.drain(..leaving_count).collect();

        close_watchers(side, leaving).map_err(fail)?;
        let kept_link = stays_linked(side.host, side.lone_run, QUIET_PERIOD)
            .map_err(fail)?;
        let finished = unlink_and_wait(side, staying);

        prop_assert!(kept_link);
        prop_assert!(finished.is_ok(), "{:?}", finished);
    }

    #[test]
    fn test_welcome_property_an_accepted_watcher_marks_the_run_linked(
        watcher_count in 1..=MOST_WATCHERS,
    ) {
        let side = link_side().map_err(fail)?;
        let _turn = side.take_lone_run_turn();
        let links = open_watchers(side, watcher_count).map_err(fail)?;

        let run = wait_for_server_link(
            side.host,
            side.lone_run,
            LOCAL_NETWORK_LINK,
        );
        let finished = unlink_and_wait(side, links);

        let run = run.map_err(fail)?;
        prop_assert!(run[LOST_AT_FIELD].is_null(), "{}", run);
        prop_assert!(finished.is_ok(), "{:?}", finished);
    }
}
