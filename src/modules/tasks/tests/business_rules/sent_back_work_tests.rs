use agon_modules::tasks::{
    Run, StepStatus, advance_after_step, is_step_claimable,
};
use agon_modules::workflows::{AgentConnection, Workflow};
use chrono::DateTime;
use proptest::collection::vec;
use proptest::prelude::*;

use crate::support::business_rules::branching_strategies::{
    branching_plan, build_branching_workflow,
};
use crate::support::business_rules::routing_fixtures::{
    connect, finish_step, fresh_run, routing_workflow, step_named,
};

const WRITER: &str = "step-0";
const PASSED: &str = "passed";
const SENT_BACK: &str = "changes";
const ROUND_LIMIT: u32 = 2;

fn list_claimable(run: &Run, workflow: &Workflow) -> Vec<String> {
    run.steps
        .iter()
        .filter(|step| is_step_claimable(run, step, Some(workflow)))
        .map(|step| step.name.clone())
        .collect()
}

fn run_where_the_rest_was_left_out(
    workflow: &Workflow,
    taken_loop: &AgentConnection,
) -> (Run, String) {
    let mut run = fresh_run(workflow);
    let mut source_name = String::new();
    for step in &mut run.steps {
        step.status = StepStatus::Skipped;
        if step.agent_id == Some(taken_loop.from) {
            step.status = StepStatus::Done;
            step.outcome.clone_from(&taken_loop.condition);
            source_name.clone_from(&step.name);
        }
    }
    (run, source_name)
}

fn name_checker(number: u128) -> String {
    format!("step-{number}")
}

fn workflow_with_checkers(checker_count: u128) -> Workflow {
    let publisher = checker_count + 1;
    let mut connections = Vec::new();
    for number in 1..=checker_count {
        connections.push(connect(0, number, None, None));
        connections.push(connect(number, publisher, Some(PASSED), None));
        connections.push(connect(
            number,
            0,
            Some(SENT_BACK),
            Some(ROUND_LIMIT),
        ));
    }
    routing_workflow(checker_count + 2, connections)
}

fn run_with_busy_checkers(workflow: &Workflow, checker_count: u128) -> Run {
    let mut run = finish_step(&fresh_run(workflow), workflow, WRITER, None);
    for step in &mut run.steps {
        let is_checker = (1..=checker_count)
            .any(|number| step.name == name_checker(number));
        if is_checker {
            step.status = StepStatus::Running;
        }
    }
    run
}

proptest! {
    #[test]
    fn test_advance_after_step_property_work_sent_back_is_never_left_out(
        plan in branching_plan(),
        chosen in any::<prop::sample::Index>(),
    ) {
        let workflow = build_branching_workflow(&plan);
        let loops: Vec<&AgentConnection> = workflow
            .connections
            .iter()
            .filter(|connection| connection.is_loop())
            .collect();
        prop_assume!(!loops.is_empty());
        let taken_loop = loops[chosen.index(loops.len())];
        let (run, source_name) =
            run_where_the_rest_was_left_out(&workflow, taken_loop);

        let sent_back = advance_after_step(
            &run,
            &workflow,
            &source_name,
            DateTime::UNIX_EPOCH,
        );

        let target = sent_back
            .steps
            .iter()
            .find(|step| step.agent_id == Some(taken_loop.to));
        let status = target.map(|step| step.status);
        prop_assert!(matches!(
            status,
            Some(StepStatus::Waiting | StepStatus::WaitingForPerson)
        ), "the target is {status:?}");
    }

    #[test]
    fn test_advance_after_step_property_every_checker_sees_the_new_work(
        answers_in_time in vec(any::<bool>(), 1..4),
        old_answers in vec(any::<bool>(), 4),
    ) {
        let checker_count = answers_in_time.len() as u128 + 1;
        let workflow = workflow_with_checkers(checker_count);
        let publisher = name_checker(checker_count + 1);
        let mut run = run_with_busy_checkers(&workflow, checker_count);
        run = finish_step(
            &run,
            &workflow,
            &name_checker(1),
            Some(SENT_BACK),
        );

        let mut late_checkers = Vec::new();
        for (number, is_in_time) in (2..=checker_count).zip(&answers_in_time) {
            let checker = name_checker(number);
            let is_passed = old_answers[late_checkers.len()];
            let answer = if is_passed { PASSED } else { SENT_BACK };
            if *is_in_time {
                run = finish_step(&run, &workflow, &checker, Some(answer));
            } else {
                late_checkers.push((checker, answer));
            }
        }
        prop_assert_eq!(list_claimable(&run, &workflow), [WRITER]);
        run = finish_step(&run, &workflow, WRITER, None);
        for (checker, answer) in late_checkers {
            run = finish_step(&run, &workflow, &checker, Some(answer));
        }

        for number in 1..=checker_count {
            let checker = name_checker(number);
            prop_assert!(list_claimable(&run, &workflow).contains(&checker));
            prop_assert!(!list_claimable(&run, &workflow).contains(&publisher));
            prop_assert_eq!(step_named(&run, &checker).earlier_rounds.len(), 1);
            run = finish_step(&run, &workflow, &checker, Some(PASSED));
        }
        prop_assert_eq!(list_claimable(&run, &workflow), [publisher]);
    }
}
