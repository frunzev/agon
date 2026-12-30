use agon_modules::agents::AgentKind;
use agon_modules::tasks::{
    ChatAuthor, RunEvent, RunnerServer, read_attached_file,
};
use agon_shared::ids::RunId;
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use proptest::collection::vec;
use proptest::prelude::*;
use serde_json::json;
use tokio::runtime::Runtime;
use uuid::Uuid;

use crate::run_task::device::runner::step::fake_agent_lines::{
    FakeAgentLine, render_line,
};
use crate::run_task::device::speech_relay_properties::speech_relay_support::{
    SAID_PREFIX, relay_all_lines,
};
use crate::support::runner::event_queries::{
    chat_messages, chat_texts, log_lines, log_texts,
};
use crate::support::runner::fake_server::FakeServer;
use crate::support::runner::server_refusals::{
    ServerCall, ServerRefusals, refuse,
};
use crate::support::runner::support::to_case_error;

const PNG_START: &[u8] =
    b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR\0\0\0\x08\0\0\0\x08";
const FILES_HEADING: &str = "Attached files:\n";

fn any_picture() -> impl Strategy<Value = Vec<u8>> {
    vec(any::<u8>(), 5..200)
        .prop_map(|rest| [PNG_START, rest.as_slice()].concat())
}

fn any_speech() -> impl Strategy<Value = String> {
    "[a-z]{1,10}( [a-z]{1,10}){0,3}"
}

fn say(text: &str) -> String {
    render_line(&FakeAgentLine::Said(text.to_owned()))
}

fn show_picture(contents: &[u8]) -> String {
    show_pictures(&[contents.to_vec()])
}

fn show_pictures(pictures: &[Vec<u8>]) -> String {
    let mut content = Vec::new();
    for contents in pictures {
        let source = json!({
            "type": "base64",
            "media_type": "image/png",
            "data": STANDARD.encode(contents),
        });
        content.push(json!({"type": "image", "source": source}));
    }
    json!({
        "type": "user",
        "message": {"content": [{
            "type": "tool_result",
            "tool_use_id": "toolu_1",
            "content": content,
        }]},
    })
    .to_string()
}

fn relay_shown_pictures(
    server: &FakeServer,
    pictures: &[Vec<u8>],
) -> Result<Vec<RunEvent>, TestCaseError> {
    let lines = [show_pictures(pictures)];
    let (_, events) = relay_all_lines(server, AgentKind::ClaudeCode, &lines)
        .map_err(to_case_error)?;
    Ok(events)
}

fn read_sent_picture(
    server: &FakeServer,
    sent: &str,
) -> Result<Vec<u8>, TestCaseError> {
    let file_line = sent.lines().last().unwrap_or_default();
    let file = read_attached_file(file_line);
    let file = file.ok_or_else(|| TestCaseError::fail("no file"))?;
    let reading = server.read_attached_file(RunId(Uuid::nil()), file.id);
    Runtime::new()?.block_on(reading).map_err(to_case_error)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(6))]

    #[test]
    fn test_save_shown_pictures_property_a_picture_keeps_its_place(
        before in any_speech(),
        contents in any_picture(),
        after in any_speech(),
    ) {
        let server = FakeServer::with_queue(Vec::new());
        let lines = [say(&before), show_picture(&contents), say(&after)];

        let (_, events) =
            relay_all_lines(&server, AgentKind::ClaudeCode, &lines)
                .map_err(to_case_error)?;

        let chat = chat_texts(&events);
        let [first, picture, last] = chat.as_slice() else {
            return Err(TestCaseError::fail(format!("{chat:?}")));
        };
        prop_assert_eq!((first, last), (&before, &after));
        prop_assert!(picture.starts_with(FILES_HEADING), "{picture}");
        let mut said = Vec::new();
        for logged in log_texts(&events) {
            if let Some(text) = logged.strip_prefix(SAID_PREFIX) {
                said.push(text.to_owned());
            }
        }
        prop_assert_eq!(&said, &chat);
        prop_assert_eq!(read_sent_picture(&server, picture)?, contents);
    }

    #[test]
    fn test_save_shown_pictures_property_keeps_the_order_of_one_answer(
        pictures in vec(any_picture(), 2..5),
    ) {
        let server = FakeServer::with_queue(Vec::new());

        let events = relay_shown_pictures(&server, &pictures)?;

        let mut sent_pictures = Vec::new();
        for sent in chat_texts(&events) {
            sent_pictures.push(read_sent_picture(&server, &sent)?);
        }
        prop_assert_eq!(sent_pictures, pictures);
    }

    #[test]
    fn test_describe_relayed_events_property_the_answer_stands_first(
        pictures in vec(any_picture(), 1..4),
    ) {
        let server = FakeServer::with_queue(Vec::new());

        let events = relay_shown_pictures(&server, &pictures)?;

        let mut is_answer = Vec::new();
        for line in log_lines(&events) {
            is_answer.push(line.tool_output.is_some());
        }
        let mut expected = vec![false; pictures.len() + 1];
        expected[0] = true;
        prop_assert_eq!(is_answer, expected);
    }

    #[test]
    fn test_describe_relayed_events_property_the_agent_sends_its_pictures(
        pictures in vec(any_picture(), 1..4),
    ) {
        let server = FakeServer::with_queue(Vec::new());

        let events = relay_shown_pictures(&server, &pictures)?;

        let mut authors = Vec::new();
        for message in chat_messages(&events) {
            authors.push(message.author);
        }
        prop_assert_eq!(authors, vec![ChatAuthor::Agent; pictures.len()]);
    }

    #[test]
    fn test_save_picture_property_a_refused_picture_is_told_and_work_goes_on(
        contents in any_picture(),
        after in any_speech(),
    ) {
        let refused_call = ServerCall::FileSaving;
        let refusals = ServerRefusals::of_first_calls(refused_call, 1);
        let server = FakeServer::with_queue(Vec::new()).refusing(refusals);
        let lines = [show_picture(&contents), say(&after)];

        let (_, events) =
            relay_all_lines(&server, AgentKind::ClaudeCode, &lines)
                .map_err(to_case_error)?;

        prop_assert_eq!(chat_texts(&events), vec![after]);
        let reason = refuse().reason;
        let is_told = log_lines(&events)
            .iter()
            .any(|line| line.is_error && line.text.contains(&reason));
        prop_assert!(is_told, "{events:?}");
    }
}
