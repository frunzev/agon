use std::path::{Path, PathBuf};
use std::sync::Arc;

use orchestration_api::work::RunEvent;
use orchestration_core::workspace::AgentAccess;
use orchestration_runner::file_opening::OPEN_PAGE_TOOL;
use orchestration_runner::run_executor::RunOutcome;
use proptest::prelude::*;

use crate::event_queries::{chat_texts, log_lines};
use crate::fake_server::FakeServer;
use crate::page_desk::PageDesk;
use crate::scripted_agent::ScriptedAgent;
use crate::support::{TestResult, to_case_error};

const OPENING_CASES: u32 = 6;
const REPOSITORY: &str = "app";
const PAGE_CONTENT: &str = "<h1>Landing page</h1>";
const REFUSAL_START: &str = "I cannot open ";

fn say_on(
    server: FakeServer,
    file_name: &str,
    preparation: &str,
    speech: &str,
) -> TestResult<(Arc<FakeServer>, Vec<RunEvent>)> {
    let files = [(file_name, PAGE_CONTENT)];
    let access = AgentAccess::ReadOnly;
    let mut agent =
        ScriptedAgent::in_repositories(&[REPOSITORY], &files, access)?;
    agent.read_prompt();
    agent.run_shell(preparation);
    agent.say(speech);
    agent.wait_for_the_runner();
    agent.finish();
    let server = Arc::new(server);
    let (outcome, events) = agent.run_beside(&server)?;
    if outcome != RunOutcome::Finished {
        return Err(format!("the run ended as {outcome:?}").into());
    }
    Ok((server, events))
}

fn open_server() -> FakeServer {
    FakeServer::with_queue(Vec::new())
}

fn count_opened_pages(events: &[RunEvent]) -> usize {
    log_lines(events)
        .into_iter()
        .filter_map(|line| line.tool_call)
        .filter(|call| call.tool == OPEN_PAGE_TOOL)
        .count()
}

fn is_refused(events: &[RunEvent], path: &str, reason: &str) -> bool {
    let refusal = format!("{REFUSAL_START}{path}: {reason}.");
    chat_texts(events).contains(&refusal)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(OPENING_CASES))]

    #[test]
    fn test_open_requested_files_property_a_page_opens_where_it_is_stored(
        page_name in "[a-z]{1,8}\\.(html|htm|HTML)",
    ) {
        let said = format!("OPEN PAGE: {REPOSITORY}/{page_name}");

        let (server, events) =
            say_on(open_server(), &page_name, "true", &said)
                .map_err(to_case_error)?;

        let opened_pages = server.pages.opened();
        prop_assert_eq!(opened_pages.len(), 1);
        prop_assert!(opened_pages[0].is_absolute());
        prop_assert!(opened_pages[0].ends_with(Path::new(&page_name)));
        prop_assert_eq!(count_opened_pages(&events), 1);
    }

    #[test]
    fn test_open_requested_files_property_a_refused_page_tells_the_reason(
        page_name in "[a-z]{1,8}\\.html",
        reason in "[a-z]{1,8}( [a-z]{1,8}){0,3}",
    ) {
        let path = format!("{REPOSITORY}/{page_name}");
        let mut server = open_server();
        server.pages = PageDesk::refusing(&reason);

        let (_server, events) =
            say_on(server, &page_name, "true", &format!("OPEN PAGE: {path}"))
                .map_err(to_case_error)?;

        prop_assert!(is_refused(&events, &path, &reason));
        prop_assert_eq!(count_opened_pages(&events), 0);
    }

    #[test]
    fn test_open_requested_files_property_only_project_pages_reach_a_browser(
        name in "[a-z]{1,8}",
        other_ending in "(sh|js|app|desktop|url|xhtml|svg)",
    ) {
        let file_name = format!("{name}.{other_ending}");
        let linked = format!("{REPOSITORY}/{name}-linked.html");
        let disguised = format!("{REPOSITORY}/{name}-disguised.html");
        let folder = format!("{REPOSITORY}/{name}-folder.html");
        let preparation = format!(
            "ln -s /etc/hosts '{linked}'\n\
             ln -s '{file_name}' '{disguised}'\n\
             mkdir '{folder}'"
        );
        let closed_paths = [
            format!("{REPOSITORY}/{file_name}"),
            format!("{REPOSITORY}/{name}-missing.html"),
            format!("../{name}.html"),
            format!("/etc/{name}.html"),
            "https://example.com/index.html".to_owned(),
            linked,
            disguised,
            folder,
        ];
        let requests =
            closed_paths.clone().map(|path| format!("OPEN PAGE: {path}"));

        let (server, events) = say_on(
            open_server(),
            &file_name,
            &preparation,
            &requests.join("\n"),
        )
        .map_err(to_case_error)?;

        prop_assert_eq!(server.pages.opened(), Vec::<PathBuf>::new());
        let texts = chat_texts(&events);
        for path in closed_paths {
            let refusal_start = format!("{REFUSAL_START}{path}: ");
            let is_told =
                texts.iter().any(|text| text.starts_with(&refusal_start));
            prop_assert!(is_told, "{}", path);
        }
    }
}
