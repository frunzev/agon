use std::collections::BTreeMap;
use std::sync::Arc;

use orchestration_api::work::RunEvent;
use orchestration_core::run::StepStatus;
use orchestration_core::secret_hiding::hide_secrets;
use orchestration_core::workspace::AgentAccess;
use orchestration_runner::run_executor::RunOutcome;
use proptest::collection::vec;
use proptest::prelude::*;
use serde_json::{Value, json};

use crate::event_queries::{asked_questions, step_statuses};
use crate::executor_support::step_status_pairs;
use crate::fake_server::FakeServer;
use crate::scripted_agent::ScriptedAgent;
use crate::support::{TestResult, to_case_error};

const ASKING_CASES: u32 = 8;
const QUESTION_TOOL: &str = "AskUserQuestion";

#[derive(Clone, Debug)]
struct PlannedQuestion {
    text: String,
    choices: Vec<String>,
    answer: String,
}

struct AskedRun {
    outcome: RunOutcome,
    server: Arc<FakeServer>,
    agent: ScriptedAgent,
}

impl AskedRun {
    fn events(&self) -> Vec<RunEvent> {
        self.server.events_of(self.agent.scenario.assignment.run.id)
    }

    fn check_questions(
        &self,
        planned: &[PlannedQuestion],
    ) -> Result<(), TestCaseError> {
        let asked = asked_questions(&self.events());
        prop_assert_eq!(asked.len(), planned.len());
        for (shown, question) in asked.iter().zip(planned) {
            let mut choices = Vec::new();
            for choice in &question.choices {
                choices.push(hide_secrets(choice));
            }
            prop_assert_eq!(&shown.text, &hide_secrets(&question.text));
            prop_assert_eq!(&shown.choices, &choices);
        }
        Ok(())
    }
}

fn any_wording() -> impl Strategy<Value = String> {
    prop_oneof!["[a-z]{1,12}", "use ghp_[a-z0-9]{20,30}"]
}

fn any_questions() -> impl Strategy<Value = Vec<PlannedQuestion>> {
    let question = (any_wording(), vec(any_wording(), 0..4), "[a-z]{1,12}");
    vec(question, 1..4).prop_map(|parts| {
        let mut questions = Vec::new();
        for (number, (wording, choices, answer)) in
            parts.into_iter().enumerate()
        {
            questions.push(PlannedQuestion {
                text: format!("{number}: {wording}"),
                choices,
                answer,
            });
        }
        questions
    })
}

fn write_question_input(questions: &[PlannedQuestion]) -> Value {
    let mut given_questions = Vec::new();
    for question in questions {
        let mut options = Vec::new();
        for choice in &question.choices {
            options.push(json!({"label": choice}));
        }
        given_questions
            .push(json!({"question": question.text, "options": options}));
    }
    json!({"questions": given_questions})
}

fn ask_questions(
    questions: &[PlannedQuestion],
    answered_count: usize,
) -> TestResult<AskedRun> {
    let access = AgentAccess::ReadOnly;
    let mut agent = ScriptedAgent::in_repositories(&[], &[], access)?;
    agent.read_prompt();
    let input = write_question_input(questions);
    agent.ask_and_record_answer("questions", QUESTION_TOOL, &input);
    agent.finish();

    let mut answers = Vec::new();
    for question in &questions[..answered_count] {
        answers.push(question.answer.as_str());
    }
    let server = FakeServer::with_queue(Vec::new());
    let server = Arc::new(server.answering_questions(&answers));
    let outcome = agent.run_on(&server)?;
    Ok(AskedRun {
        outcome,
        server,
        agent,
    })
}

fn count_read_messages(events: &[RunEvent]) -> Vec<usize> {
    let mut counts = Vec::new();
    for event in events {
        if let RunEvent::MessagesRead { count } = event {
            counts.push(*count);
        }
    }
    counts
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(ASKING_CASES))]

    #[test]
    fn test_ask_the_person_property_every_question_gets_its_own_answer(
        questions in any_questions(),
    ) {
        let run = ask_questions(&questions, questions.len())
            .map_err(to_case_error)?;

        let mut expected_answers = BTreeMap::new();
        for question in &questions {
            expected_answers.insert(&question.text, &question.answer);
        }
        let written = run.agent.read_answers().map_err(to_case_error)?;
        let events = run.events();
        let expected_statuses = step_status_pairs(&[
            StepStatus::Running,
            StepStatus::Running,
            StepStatus::Done,
        ]);
        prop_assert_eq!(run.outcome, RunOutcome::Finished);
        run.check_questions(&questions)?;
        prop_assert_eq!(written.len(), 1);
        let given = &written[0]["response"]["response"]["updatedInput"];
        prop_assert_eq!(&given["answers"], &json!(expected_answers));
        prop_assert_eq!(
            &given["questions"],
            &write_question_input(&questions)["questions"]
        );
        prop_assert_eq!(count_read_messages(&events), vec![questions.len()]);
        prop_assert_eq!(step_statuses(&events), expected_statuses);
    }

    #[test]
    fn test_ask_the_person_property_stopping_the_run_ends_the_asking(
        questions in any_questions(),
        stopped_at in any::<prop::sample::Index>(),
    ) {
        let answered_count = stopped_at.index(questions.len());

        let run = ask_questions(&questions, answered_count)
            .map_err(to_case_error)?;

        let written = run.agent.read_answers().map_err(to_case_error)?;
        prop_assert_eq!(run.outcome, RunOutcome::Cancelled);
        run.check_questions(&questions[..=answered_count])?;
        prop_assert_eq!(written, Vec::<Value>::new());
        let no_counts: Vec<usize> = Vec::new();
        prop_assert_eq!(count_read_messages(&run.events()), no_counts);
    }
}
