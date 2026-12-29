use orchestration_api::work::RunAssignment;
use orchestration_core::agent_catalog::find_agent_offer;
use orchestration_core::agent_choice::AgentChoice;
use orchestration_core::protected_files::ProtectedFiles;
use orchestration_core::task::TaskDoer;
use orchestration_core::workflow::AgentKind;
use orchestration_runner::run_executor::RunOutcome;
use proptest::prelude::*;
use proptest::sample::select;

use crate::assignments::{assignment_for, task_for};
use crate::event_queries::failure_reasons;
use crate::executor_support::RUN_NUMBER;
use crate::fake_agent::{
    local_configuration, prepare_agent_folders, read_choices,
};
use crate::quiet_server_execution::{QuietRun, execute_on_quiet_server};
use crate::support::to_case_error;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(4))]

    #[test]
    fn test_execute_property_codex_works_here_while_files_are_hidden(
        title in "[a-z]{1,20}",
        model in select(find_agent_offer(AgentKind::Codex).models),
    ) {
        let folders = prepare_agent_folders().map_err(to_case_error)?;
        let configuration =
            local_configuration(&folders, 1).map_err(to_case_error)?;
        let choice = AgentChoice {
            model: Some(model.identifier.to_owned()),
            ..AgentChoice::plain(AgentKind::Codex)
        };
        let task = task_for(RUN_NUMBER, &title, TaskDoer::OneAgent(choice));
        let assignment = assignment_for(task, None, Vec::new(), RUN_NUMBER)
            .map_err(to_case_error)?;
        let assignment = RunAssignment {
            protected_files: ProtectedFiles::default(),
            ..assignment
        };
        let run_id = assignment.run.id;
        let QuietRun { server, outcome } =
            execute_on_quiet_server(&configuration, assignment)
                .map_err(to_case_error)?;

        let no_reasons: Vec<String> = Vec::new();
        prop_assert_eq!(
            failure_reasons(&server.events_of(run_id)),
            no_reasons
        );
        prop_assert_eq!(outcome, RunOutcome::Finished);
        let choices = read_choices(&folders).map_err(to_case_error)?;
        prop_assert_eq!(
            choices,
            vec![format!("{title} {} default", model.identifier)]
        );
    }
}
