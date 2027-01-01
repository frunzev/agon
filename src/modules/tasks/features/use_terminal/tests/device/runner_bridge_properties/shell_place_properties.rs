use agon_modules::agents::AgentPlace;
use agon_modules::devices::NodeError;
use agon_modules::tasks::RunnerMessage;
use tempfile::TempDir;

use crate::support::error_description::describe;
use crate::support::runner_bridge_properties::shell_desk::{
    FIRST_RUN_NUMBER, REQUEST_LIMIT, ShellDesk, rerun_with_programs,
};
use crate::support::test_rerun::is_rerun;
use crate::support::waiting::wait_for;
use crate::use_terminal::device::runner_bridge_properties::stand_in_engine::{
    EngineState, StandInEngine,
};

const OFFERED_TEST_NAME: &str = concat!(
    "use_terminal::device::runner_bridge_properties::",
    "shell_place_properties::",
    "test_describe_task_shell_property_only_the_place_of_the_task_opens",
);
const NOT_OFFERED_TEST_NAME: &str = concat!(
    "use_terminal::device::runner_bridge_properties::",
    "shell_place_properties::",
    "test_describe_task_shell_property_sandbox_off_offer_is_never_asked",
);
const HERE: AgentPlace = AgentPlace::LocalProcess;
const IN_SANDBOX: AgentPlace = AgentPlace::Container;
const NOTED_PLACES: [&[AgentPlace]; 5] = [
    &[],
    &[HERE],
    &[IN_SANDBOX],
    &[HERE, IN_SANDBOX],
    &[IN_SANDBOX, HERE],
];
const ANSWERING_STATES: [EngineState; 3] = [
    EngineState::Stopped,
    EngineState::WithoutSandbox,
    EngineState::WithSandbox,
];
const PLACES_BEFORE_A_SILENT_SANDBOX: [&[AgentPlace]; 2] =
    [&[], &[IN_SANDBOX]];

fn rerun_beside_an_engine(test_name: &str) -> Result<(), String> {
    let home = TempDir::new().map_err(describe)?;
    let _ready_engine = StandInEngine::install(home.path())?;
    rerun_with_programs(home.path(), test_name).map(|_output| ())
}

fn refuse_with(problem: &NodeError) -> RunnerMessage {
    RunnerMessage::Refused {
        reason: problem.to_string(),
    }
}

fn expect_answer_of_sandbox(state: EngineState) -> RunnerMessage {
    match state {
        EngineState::Silent | EngineState::Stopped => {
            refuse_with(&NodeError::SilentSandbox)
        }
        EngineState::WithoutSandbox => {
            refuse_with(&NodeError::TaskSandboxGone)
        }
        EngineState::WithSandbox => RunnerMessage::Accepted,
    }
}

fn check_sandbox_decides(
    desk: &ShellDesk,
    engine: &StandInEngine,
    state: EngineState,
) -> Result<(), String> {
    let place = desk.place_of_run(FIRST_RUN_NUMBER);
    let (_link, answer) = desk.block_in_time(desk.ask_for_shell(place))?;

    assert_eq!(answer, expect_answer_of_sandbox(state));
    assert!(engine.was_searched());
    if answer != RunnerMessage::Accepted {
        return Ok(());
    }
    wait_for(REQUEST_LIMIT, "a shell in the sandbox", || {
        Ok(engine.was_entered().then_some(()))
    })
}

fn check_sandbox_is_not_asked(
    desk: &ShellDesk,
    engine: &StandInEngine,
    expected: &RunnerMessage,
) -> Result<(), String> {
    let place = desk.place_of_run(FIRST_RUN_NUMBER);
    let answer = desk.read_opening_answer(place)?;

    assert_eq!(&answer, expected);
    assert!(!engine.was_searched());
    Ok(())
}

#[test]
fn test_describe_task_shell_property_only_the_place_of_the_task_opens()
-> Result<(), String> {
    if !is_rerun() {
        return rerun_beside_an_engine(OFFERED_TEST_NAME);
    }

    let engine = StandInEngine::find_installed()?;
    let desk = ShellDesk::start_in_sandbox()?;
    engine.work_in(&desk.task_folder())?;
    for state in ANSWERING_STATES {
        for noted_places in NOTED_PLACES {
            engine.enter_state(state)?;
            desk.note_places(noted_places)?;
            if noted_places == [HERE] {
                let accepted = RunnerMessage::Accepted;
                check_sandbox_is_not_asked(&desk, &engine, &accepted)?;
            } else {
                check_sandbox_decides(&desk, &engine, state)?;
            }
        }
    }

    for noted_places in PLACES_BEFORE_A_SILENT_SANDBOX {
        engine.enter_state(EngineState::Silent)?;
        desk.note_places(noted_places)?;
        check_sandbox_decides(&desk, &engine, EngineState::Silent)?;
    }
    Ok(())
}

#[test]
fn test_describe_task_shell_property_sandbox_off_offer_is_never_asked()
-> Result<(), String> {
    if !is_rerun() {
        return rerun_beside_an_engine(NOT_OFFERED_TEST_NAME);
    }

    let engine = StandInEngine::find_installed()?;
    let desk = ShellDesk::start()?;
    engine.enter_state(EngineState::WithSandbox)?;
    for noted_places in NOTED_PLACES {
        desk.note_places(noted_places)?;
        let expected = if noted_places.contains(&IN_SANDBOX) {
            refuse_with(&NodeError::TaskSandboxGone)
        } else {
            RunnerMessage::Accepted
        };
        check_sandbox_is_not_asked(&desk, &engine, &expected)?;
    }
    Ok(())
}
