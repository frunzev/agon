use std::fs;

use orchestration_core::workflow::AgentKind;
use orchestration_hub::subscription_folders::locate_removal_mark;
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::select;

use crate::agent_login_properties::made_up_folders::{AGENTS, MadeUpFolders};
use crate::support::test_device::fail;

const MOST_CHANGES: usize = 8;

fn check_removed(
    made_up: &MadeUpFolders,
    removed: &[AgentKind],
) -> Result<(), TestCaseError> {
    for agent in AGENTS {
        let is_removed = made_up.folders.is_removed(agent);
        prop_assert_eq!(is_removed, removed.contains(&agent));
    }
    Ok(())
}

proptest! {
    #[test]
    fn test_stop_using_property_only_the_removed_agents_are_out_of_use(
        changes in vec((select(AGENTS.to_vec()), any::<bool>()), 0..MOST_CHANGES),
        number in 2_u32..50,
    ) {
        let made_up = MadeUpFolders::new()?;
        let mut removed: Vec<AgentKind> = Vec::new();
        check_removed(&made_up, &removed)?;

        for (agent, is_removal) in changes {
            removed.retain(|kept| *kept != agent);
            if is_removal {
                made_up.folders.stop_using(agent).map_err(fail)?;
                removed.push(agent);
            } else {
                made_up.folders.use_again(agent).map_err(fail)?;
            }
            check_removed(&made_up, &removed)?;
        }

        prop_assert!(made_up.list()?.is_empty());
        made_up.finish_login(AgentKind::Codex, number)?;
        prop_assert_eq!(made_up.list()?.len(), 1);
        check_removed(&made_up, &removed)?;
    }

    #[test]
    fn test_use_again_property_a_mark_that_stays_keeps_the_agent_removed(
        agent in select(AGENTS.to_vec()),
    ) {
        let made_up = MadeUpFolders::new()?;
        let mark = locate_removal_mark(made_up.data_path(), agent);
        fs::create_dir_all(mark).map_err(fail)?;

        let used_again = made_up.folders.use_again(agent);

        prop_assert!(used_again.is_err());
        prop_assert!(made_up.folders.is_removed(agent));
    }
}
