use agon_modules::agents::{AgentChoice, AgentKind, find_agent_offer};
use agon_modules::tasks::{RunAssignment, RunOutcome, TaskDoer};
use agon_shared::policies::ProtectedFiles;
use proptest::prelude::*;
use proptest::sample::select;

use crate::support::runner::assignments::{assignment_for, task_for};
use crate::support::runner::event_queries::failure_reasons;
use crate::support::runner::executor_support::RUN_NUMBER;
use crate::support::runner::fake_agent::{
    local_configuration, prepare_agent_folders, read_choices,
};
use crate::support::runner::quiet_server_execution::{
    QuietRun, execute_on_quiet_server,
};
use crate::support::runner::support::to_case_error;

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
