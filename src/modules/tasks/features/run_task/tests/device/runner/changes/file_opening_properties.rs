use agon_modules::projects::AgentAccess;
use agon_modules::tasks::{
    OPEN_FILE_TOOL, OpenRequest, RunEvent, RunOutcome, compose_open_request,
    split_open_requests,
};
use proptest::collection::vec;
use proptest::prelude::*;

use crate::support::runner::event_queries::{chat_texts, log_lines};
use crate::support::runner::scripted_agent::ScriptedAgent;
use crate::support::runner::support::{TestResult, to_case_error};

const OPENING_CASES: u32 = 6;
const REPOSITORIES: [&str; 3] = ["app", "site", "tools"];
const DOCUMENTED_LINES: [&str; 2] = ["OPEN FILE: <path>", "OPEN PAGE: <path>"];
const PATH_PLACEHOLDER: &str = "<path>";

#[derive(Clone, Debug)]
enum SpokenLine {
    Speech(String),
    Request { line: String, request: OpenRequest },
}

#[derive(Clone, Debug)]
struct ClosedPath {
    preparation: String,
    path: String,
}

fn any_path() -> impl Strategy<Value = String> {
    "[a-z]{1,6}(/[a-z]{1,6}){0,2}\\.[a-z]{2}"
}

fn any_decoration() -> impl Strategy<Value = &'static str> {
    prop::sample::select(vec!["", "`", "\"", "'", "**"])
}

fn describe_request(kind: &str, path: String) -> OpenRequest {
    match kind {
        "page" => OpenRequest::Page(path),
        _ => OpenRequest::File(path),
    }
}

fn any_request_line() -> impl Strategy<Value = SpokenLine> {
    let kind = prop::sample::select(vec!["file", "page"]);
    let is_loud = any::<bool>();
    (
        kind,
        is_loud,
        any_path(),
        any_decoration(),
        any_decoration(),
    )
        .prop_map(|(kind, is_loud, path, around_line, around_path)| {
            let quiet_label = format!("open {kind}:");
            let label = if is_loud {
                quiet_label.to_uppercase()
            } else {
                quiet_label
            };
            let named = format!("{around_path}{path}{around_path}");
            let line = format!("{around_line}{label} {named}{around_line}");
            let request = describe_request(kind, path);
            SpokenLine::Request { line, request }
        })
}

fn any_spoken_line() -> impl Strategy<Value = SpokenLine> {
    prop_oneof![
        "[a-z][a-z ]{0,20}[a-z]".prop_map(SpokenLine::Speech),
        any_request_line(),
    ]
}

fn list_closed_paths(name: &str) -> Vec<ClosedPath> {
    let folder = format!("app/{name}-folder");
    let linked = format!("app/{name}-linked");
    let broken = format!("app/{name}-broken");
    let nothing = "true".to_owned();
    let preparations_and_paths = [
        (nothing.clone(), format!("app/{name}-missing")),
        (nothing.clone(), format!("../{name}-outside")),
        (nothing.clone(), format!("/etc/{name}-outside")),
        (nothing, "app/.git".to_owned()),
        (format!("mkdir '{folder}'"), folder),
        (format!("ln -s /etc/hosts '{linked}'"), linked),
        (format!("ln -s 'missing-{name}' '{broken}'"), broken),
    ];
    let mut closed_paths = Vec::new();
    for (preparation, path) in preparations_and_paths {
        closed_paths.push(ClosedPath { preparation, path });
    }
    closed_paths
}

fn say_after(
    repositories: &[&str],
    file_name: &str,
    preparation: &str,
    speech: &str,
) -> TestResult<Vec<RunEvent>> {
    let files = [(file_name, "content")];
    let access = AgentAccess::ReadOnly;
    let mut agent =
        ScriptedAgent::in_repositories(repositories, &files, access)?;
    agent.read_prompt();
    agent.run_shell(preparation);
    agent.say(speech);
    agent.wait_for_the_runner();
    agent.finish();
    let (outcome, events) = agent.run_quietly()?;
    if outcome != RunOutcome::Finished {
        return Err(format!("the run ended as {outcome:?}").into());
    }
    Ok(events)
}

fn list_opened_files(events: &[RunEvent]) -> Vec<String> {
    let mut opened_files = Vec::new();
    for line in log_lines(events) {
        if let Some(call) = line.tool_call
            && call.tool == OPEN_FILE_TOOL
        {
            opened_files.push(call.input);
        }
    }
    opened_files
}

proptest! {
    #[test]
    fn test_split_open_requests_property_requests_and_speech_are_kept_apart(
        spoken_lines in vec(any_spoken_line(), 0..8),
    ) {
        let mut text_lines = Vec::new();
        let mut speech_lines = Vec::new();
        let mut expected_requests = Vec::new();
        for spoken_line in spoken_lines {
            match spoken_line {
                SpokenLine::Speech(line) => {
                    speech_lines.push(line.clone());
                    text_lines.push(line);
                }
                SpokenLine::Request { line, request } => {
                    expected_requests.push(request);
                    text_lines.push(line);
                }
            }
        }

        let text = text_lines.join("\n");
        let (speech, requests) = split_open_requests(&text);

        prop_assert_eq!(speech, speech_lines.join("\n"));
        prop_assert_eq!(requests, expected_requests);
    }

    #[test]
    fn test_split_open_requests_property_nothing_said_is_invented(
        text in "([oO]pen (file|page): ?[a-z`]{0,3}|\\PC{0,16}|\n){0,6}",
    ) {
        let (speech, requests) = split_open_requests(&text);

        prop_assert!(speech.len() <= text.len());
        for line in speech.lines() {
            prop_assert!(text.contains(line));
        }
        for request in requests {
            let (OpenRequest::File(path) | OpenRequest::Page(path)) = request;
            prop_assert!(!path.trim().is_empty());
            prop_assert!(text.contains(&path));
        }
    }

    #[test]
    fn test_compose_open_request_property_the_taught_lines_are_understood(
        path in any_path(),
    ) {
        let taught = compose_open_request(false);
        let mut understood = Vec::new();
        for documented_line in DOCUMENTED_LINES {
            prop_assert!(taught.contains(documented_line));
            let line = documented_line.replace(PATH_PLACEHOLDER, &path);
            let (speech, requests) = split_open_requests(&line);
            prop_assert_eq!(speech, "");
            understood.extend(requests);
        }

        let expected =
            [OpenRequest::File(path.clone()), OpenRequest::Page(path)];
        prop_assert_eq!(understood, expected);
    }
}

#[test]
fn test_compose_open_request_teaches_no_page_in_the_sandbox() {
    let taught = compose_open_request(true);

    assert!(taught.contains(DOCUMENTED_LINES[0]));
    assert!(!taught.contains(DOCUMENTED_LINES[1]));
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(OPENING_CASES))]

    #[test]
    fn test_open_requested_files_property_project_files_open_beside_the_chat(
        file_name in "[a-z]{1,8}\\.txt",
        repository_count in 1..=REPOSITORIES.len(),
        chosen in any::<prop::sample::Index>(),
        speech in "[a-z]{1,8}( [a-z]{1,8}){0,2}",
    ) {
        let repositories = &REPOSITORIES[..repository_count];
        let repository = chosen.get(repositories);
        let whole_path = format!("{repository}/{file_name}");
        let said = format!(
            "OPEN FILE: {whole_path}\n{speech}\nOPEN FILE: {file_name}"
        );

        let events = say_after(repositories, &file_name, "true", &said)
            .map_err(to_case_error)?;

        let mut expected_files = vec![whole_path];
        if repository_count == 1 {
            expected_files.push(format!("{repository}/{file_name}"));
        }
        let texts = chat_texts(&events);
        prop_assert_eq!(list_opened_files(&events), expected_files);
        prop_assert!(texts.contains(&speech));
        prop_assert!(!texts.iter().any(|text| text.contains("OPEN FILE")));
    }

    #[test]
    fn test_open_requested_files_property_closed_files_are_refused_by_name(
        name in "[a-z]{1,8}",
    ) {
        let closed_paths = list_closed_paths(&name);
        let mut preparations = Vec::new();
        let mut requests = Vec::new();
        for closed in &closed_paths {
            preparations.push(closed.preparation.as_str());
            requests.push(format!("OPEN FILE: {}", closed.path));
        }

        let events = say_after(
            &["app"],
            "notes.txt",
            &preparations.join("\n"),
            &requests.join("\n"),
        )
        .map_err(to_case_error)?;

        let texts = chat_texts(&events);
        prop_assert_eq!(list_opened_files(&events), Vec::<String>::new());
        for closed in &closed_paths {
            let refusal_start = format!("I cannot open {}:", closed.path);
            let refusal_count = texts
                .iter()
                .filter(|text| text.starts_with(&refusal_start))
                .count();
            prop_assert_eq!(refusal_count, 1, "{}", closed.path);
        }
    }
}
