use proptest::prelude::*;
use serde_json::json;

use crate::hosting_properties::backup_group::{
    BackupGroup, READY_TAKEOVER_SECONDS, start_backup_group,
};
use crate::hosting_properties::hosting_desk::heavy_cases;
use crate::hosting_properties::old_backup_properties::{
    read_standing, wait_for_question,
};
use crate::local_network_properties::counting_peer_server::CountingPeerServer;
use crate::local_network_properties::planned_answers::PlannedAnswers;
use crate::support::test_device::fail;

const NOTHING_NEWER: &[u8] = b"HTTP/1.1 204 No Content\r\n\r\n";
const NOT_ACTIVE: &[u8] =
    b"HTTP/1.1 421 Misdirected Request\r\ncontent-length: 0\r\n\r\n";

fn write_failed_answer(status: u16) -> Vec<u8> {
    let answer =
        format!("HTTP/1.1 {status} Failed\r\ncontent-length: 0\r\n\r\n");
    answer.into_bytes()
}

proptest! {
    #![proptest_config(heavy_cases(1))]

    #[test]
    fn test_follow_leader_property_a_failed_copy_asks_before_takeover(
        failure_status in 500_u16..600,
    ) {
        let group =
            start_backup_group(READY_TAKEOVER_SECONDS).map_err(fail)?;
        let BackupGroup {
            hosting, backup, ..
        } = group;
        let leader_directory =
            hosting.device.data_directory.path().to_owned();
        let backup_secret = backup.load_peer_secret().map_err(fail)?;
        let stopped_backup = backup.stop();
        let _stopped_leader = hosting.device.stop();

        let copy_answers =
            vec![NOTHING_NEWER.to_vec(), write_failed_answer(failure_status)];
        let answers =
            PlannedAnswers::for_first_copies(copy_answers, NOT_ACTIVE);
        let impostor = CountingPeerServer::impersonate_answering(
            &leader_directory,
            answers,
        )
        .map_err(fail)?;
        impostor.know_caller(&backup_secret).map_err(fail)?;
        let backup = stopped_backup.start_again().map_err(fail)?;
        wait_for_question(&backup).map_err(fail)?;

        let standing = read_standing(&backup).map_err(fail)?;
        prop_assert_eq!(standing, json!("backup"));
    }
}
