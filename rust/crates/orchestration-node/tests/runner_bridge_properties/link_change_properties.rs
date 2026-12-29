use std::cell::Cell;

use orchestration_core::device::RunnerLink;
use orchestration_node::runner_bridge::wait_for_other_link;
use proptest::prelude::*;
use tokio::runtime::Builder;

fn any_link() -> impl Strategy<Value = RunnerLink> {
    prop::sample::select(vec![
        RunnerLink::LocalNetwork,
        RunnerLink::OtherNetwork,
        RunnerLink::Unreachable,
    ])
}

fn is_news(link: RunnerLink, told_link: RunnerLink) -> bool {
    link != told_link && link != RunnerLink::Unreachable
}

proptest! {
    #[test]
    fn test_wait_for_other_link_property_the_first_new_way_is_told(
        told_link in any_link(),
        mut links in prop::collection::vec(any_link(), 0..20),
        last_link in any_link(),
    ) {
        prop_assume!(is_news(last_link, told_link));
        links.push(last_link);
        let expected =
            links.iter().position(|link| is_news(*link, told_link));

        let read_count = Cell::new(0);
        let read_link = || {
            let link = links[read_count.get()];
            read_count.set(read_count.get() + 1);
            link
        };
        let runtime = Builder::new_current_thread()
            .enable_time()
            .start_paused(true)
            .build()?;
        let new_link =
            runtime.block_on(wait_for_other_link(told_link, read_link));

        prop_assert_eq!(expected, Some(read_count.get() - 1));
        prop_assert_eq!(expected.map(|index| links[index]), Some(new_link));
    }
}
