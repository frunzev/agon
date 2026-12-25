use orchestration_api::work::RunEvent;
use orchestration_core::workspace::AgentAccess;
use orchestration_runner::file_opening::{
    OPEN_FILE_TOOL, compose_open_file_request, split_open_requests,
};
use orchestration_runner::run_executor::RunOutcome;
use proptest::collection::vec;
use proptest::prelude::*;

use crate::event_queries::{chat_texts, log_lines};
use crate::scripted_agent::ScriptedAgent;
use crate::support::{TestResult, to_case_error};

const OPENING_CASES: u32 = 8;
const REPOSITORIES: [&str; 3] = ["app", "site", "tools"];
const DOCUMENTED_LINE: &str = "OPEN FILE: <path>";
const PATH_PLACEHOLDER: &str = "<path>";

#[derive(Clone, Debug)]
enum SpokenLine {
    Speech(String),
    Request { line: String, path: String },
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

fn any_request_line() -> impl Strategy<Value = SpokenLine> {
    let label = "(OPEN FILE|open file|Open File):";
    (label, any_path(), any_decoration(), any_decoration()).prop_map(
        |(label, path, around_line, around_path)| {
            let named = format!("{around_path}{path}{around_path}");
            let line = format!("{around_line}{label} {named}{around_line}");
            SpokenLine::Request { line, path }
        },
    )
}

fn any_spoken_line() -> impl Strategy<Value = SpokenLine> {
    prop_oneof![
        "[a-z][a-z ]{0,20}[a-z]".prop_map(SpokenLine::Speech),
        any_request_line(),
    ]
}

fn any_closed_path() -> impl Strategy<Value = ClosedPath> {
    "[a-z]{1,8}-own".prop_flat_map(|name| {
        let inside = format!("app/{name}");
        let linked = format!("ln -s /etc/hosts '{inside}'");
        let broken = format!("ln -s 'missing-{name}' '{inside}'");
        let nothing = "true".to_owned();
        let preparations_and_paths = vec![
            (nothing.clone(), inside.clone()),
            (nothing.clone(), format!("../{name}")),
            (nothing.clone(), format!("/etc/{name}")),
            (nothing, "app/.git".to_owned()),
            (format!("mkdir '{inside}'"), inside.clone()),
            (linked, inside.clone()),
            (broken, inside),
        ];
        prop::sample::select(preparations_and_paths)
            .prop_map(|(preparation, path)| ClosedPath { preparation, path })
    })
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
        let mut expected_paths = Vec::new();
        for spoken_line in spoken_lines {
            match spoken_line {
                SpokenLine::Speech(line) => {
                    speech_lines.push(line.clone());
                    text_lines.push(line);
                }
                SpokenLine::Request { line, path } => {
                    expected_paths.push(path);
                    text_lines.push(line);
                }
            }
        }

        let (speech, paths) = split_open_requests(&text_lines.join("\n"));

        prop_assert_eq!(speech, speech_lines.join("\n"));
        prop_assert_eq!(paths, expected_paths);
    }

    #[test]
    fn test_split_open_requests_property_nothing_said_is_invented(
        text in "([oO]pen file: ?[a-z`]{0,3}|\\PC{0,16}|\n){0,6}",
    ) {
        let (speech, paths) = split_open_requests(&text);

        prop_assert!(speech.len() <= text.len());
        for line in speech.lines() {
            prop_assert!(text.contains(line));
        }
        for path in paths {
            prop_assert!(!path.trim().is_empty());
            prop_assert!(text.contains(&path));
        }
    }

    #[test]
    fn test_compose_open_file_request_property_the_taught_line_is_understood(
        path in any_path(),
    ) {
        let request = compose_open_file_request();
        prop_assert!(request.contains(DOCUMENTED_LINE));

        let line = DOCUMENTED_LINE.replace(PATH_PLACEHOLDER, &path);
        let (speech, paths) = split_open_requests(&line);

        prop_assert_eq!(speech, "");
        prop_assert_eq!(paths, vec![path]);
    }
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
    fn test_open_requested_files_property_a_closed_file_is_refused_by_name(
        closed in any_closed_path(),
    ) {
        let said = format!("OPEN FILE: {}", closed.path);

        let events =
            say_after(&["app"], "notes.txt", &closed.preparation, &said)
                .map_err(to_case_error)?;

        let texts = chat_texts(&events);
        let refusal_start = format!("I cannot open {}:", closed.path);
        let refusal_count = texts
            .iter()
            .filter(|text| text.starts_with(&refusal_start))
            .count();
        prop_assert_eq!(list_opened_files(&events), Vec::<String>::new());
        prop_assert_eq!(refusal_count, 1);
    }
}
