use proptest::prelude::*;

use crate::support::hosting_properties::hosting_desk::{
    heavy_cases, read_loopback_health,
};
use crate::support::hosting_properties::logged_host::{
    LoggedHost, count_lines_starting,
};
use crate::support::hosting_properties::process_group::{
    ProcessBackup, wait_for_logged_line,
};
use crate::support::property_failure::fail;
use crate::support::revocation_and_repository_properties::refusal_steps::{
    KeptBackup, MISDIRECTED_ANSWER_START, REMOVAL_LINE,
    refuse_a_process_backup, restart_logged_host,
};

const MOST_RESTARTS: usize = 3;

#[derive(Debug)]
struct AloneRestart {
    host: LoggedHost,
    endings: Vec<Result<String, String>>,
}

fn restart_while_alone(
    kept: KeptBackup,
    restart_count: usize,
) -> Result<AloneRestart, String> {
    let KeptBackup { backup, port } = kept;
    let ProcessBackup {
        hosting,
        mut host,
        data_directory,
        ..
    } = backup;
    drop(hosting);
    let mut endings = Vec::new();
    for _ in 0..restart_count {
        host = restart_logged_host(host, data_directory.path(), port)?;
        endings.push(wait_for_logged_line(&host, REMOVAL_LINE));
    }
    Ok(AloneRestart { host, endings })
}

proptest! {
    #![proptest_config(heavy_cases(1))]

    #[test]
    fn test_run_round_property_restarts_never_forget_the_refusal(
        restart_count in 2..=MOST_RESTARTS,
    ) {
        let refused = refuse_a_process_backup().map_err(fail)?;
        let port = refused.port;

        let restart =
            restart_while_alone(refused, restart_count).map_err(fail)?;
        let health = read_loopback_health(port).map_err(fail)?;
        let lines = restart.host.stop().map_err(fail)?;

        prop_assert_eq!(restart.endings.len(), restart_count);
        for ending in &restart.endings {
            prop_assert!(ending.is_ok(), "{ending:?}");
        }
        prop_assert!(health.starts_with(MISDIRECTED_ANSWER_START), "{health}");
        prop_assert_eq!(count_lines_starting(&lines, REMOVAL_LINE), 1);
    }
}
