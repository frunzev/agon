use agon_modules::devices::{ServerGroupView, ServerStanding};
use proptest::prelude::*;
use serde_json::json;

use crate::device::local_network_properties::counting_peer_server::CountingPeerServer;
use crate::device::local_network_properties::planned_answers::PlannedAnswers;
use crate::keep_backup::device::hosting_properties::old_backup_properties::{
    read_standing, wait_for_question,
};
use crate::support::error_description::describe;
use crate::support::hosting_properties::backup_group::{
    BackupGroup, READY_TAKEOVER_SECONDS, start_backup_group,
};
use crate::support::hosting_properties::hosting_desk::{
    heavy_cases, read_own_group,
};
use crate::support::property_failure::fail;

const NOTHING_NEWER: &[u8] = b"HTTP/1.1 204 No Content\r\n\r\n";
const CUT_ANSWER: &[u8] = b"";
const MOST_CUT_QUESTIONS: usize = 3;
const LATER_PROBES: usize = 100;
const NOT_ACTIVE: &[u8] =
    b"HTTP/1.1 421 Misdirected Request\r\ncontent-length: 0\r\n\r\n";

fn write_failed_answer(status: u16) -> Vec<u8> {
    let answer =
        format!("HTTP/1.1 {status} Failed\r\ncontent-length: 0\r\n\r\n");
    answer.into_bytes()
}

fn write_view_answer(view: &ServerGroupView) -> Result<Vec<u8>, String> {
    let body = serde_json::to_string(view).map_err(describe)?;
    let length = body.len();
    let answer =
        format!("HTTP/1.1 200 OK\r\ncontent-length: {length}\r\n\r\n{body}");
    Ok(answer.into_bytes())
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

    #[test]
    fn test_probe_members_property_a_cut_question_resumes_no_former_leader(
        cut_count in 0_usize..=MOST_CUT_QUESTIONS,
    ) {
        let group =
            start_backup_group(READY_TAKEOVER_SECONDS).map_err(fail)?;
        let former_secret =
            group.hosting.device.load_peer_secret().map_err(fail)?;
        let former_port = group.hosting.port;
        let taken_over =
            group.stop_active_and_wait_for_takeover().map_err(fail)?;
        let successor = taken_over.backup;
        let view = read_own_group(&successor, taken_over.backup_port)
            .map_err(fail)?;
        let successor_directory = successor.data_directory.path().to_owned();
        let _stopped_successor = successor.stop();

        let view_answer = write_view_answer(&view).map_err(fail)?;
        let mut probe_answers = vec![CUT_ANSWER.to_vec(); cut_count];
        probe_answers.resize(cut_count + LATER_PROBES, view_answer);
        let answers =
            PlannedAnswers::for_first_probes(probe_answers, NOT_ACTIVE);
        let impostor = CountingPeerServer::impersonate_answering(
            &successor_directory,
            answers,
        )
        .map_err(fail)?;
        impostor.know_caller(&former_secret).map_err(fail)?;
        let former = taken_over.former_host.start_again().map_err(fail)?;

        read_standing(&former).map_err(fail)?;
        let own_view =
            read_own_group(&former, former_port).map_err(fail)?;
        prop_assert_eq!(own_view.standing, ServerStanding::Backup);
    }
}
