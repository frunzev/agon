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
    "test_describe_task_shell_property_docker_off_offer_is_never_asked",
);
const DOCKER_NAME: &str = "Docker";
const HERE: AgentPlace = AgentPlace::LocalProcess;
const IN_DOCKER: AgentPlace = AgentPlace::Container;
const NOTED_PLACES: [&[AgentPlace]; 5] = [
    &[],
    &[HERE],
    &[IN_DOCKER],
    &[HERE, IN_DOCKER],
    &[IN_DOCKER, HERE],
];
const ANSWERING_STATES: [EngineState; 3] = [
    EngineState::Stopped,
    EngineState::WithoutContainer,
    EngineState::WithContainer,
];
const PLACES_BEFORE_A_SILENT_DOCKER: [&[AgentPlace]; 2] = [&[], &[IN_DOCKER]];

fn rerun_beside_an_engine(test_name: &str) -> Result<(), String> {
    let home = TempDir::new().map_err(describe)?;
    StandInEngine::install(home.path())?;
    rerun_with_programs(home.path(), test_name).map(|_output| ())
}

fn refuse_with(problem: &NodeError) -> RunnerMessage {
    RunnerMessage::Refused {
        reason: problem.to_string(),
    }
}

fn expect_answer_of_docker(state: EngineState) -> RunnerMessage {
    match state {
        EngineState::Silent | EngineState::Stopped => {
            refuse_with(&NodeError::SilentEngine(DOCKER_NAME))
        }
        EngineState::WithoutContainer => {
            refuse_with(&NodeError::TaskContainerGone)
        }
        EngineState::WithContainer => RunnerMessage::Accepted,
    }
}

fn check_docker_decides(
    desk: &ShellDesk,
    engine: &StandInEngine,
    state: EngineState,
) -> Result<(), String> {
    let place = desk.place_of_run(FIRST_RUN_NUMBER);
    let (_link, answer) = desk.block_in_time(desk.ask_for_shell(place))?;

    assert_eq!(answer, expect_answer_of_docker(state));
    assert!(engine.was_searched()?);
    if answer != RunnerMessage::Accepted {
        return Ok(());
    }
    wait_for(REQUEST_LIMIT, "a shell in the container", || {
        Ok(engine.was_entered()?.then_some(()))
    })
}

fn check_docker_is_not_asked(
    desk: &ShellDesk,
    engine: &StandInEngine,
    expected: &RunnerMessage,
) -> Result<(), String> {
    let place = desk.place_of_run(FIRST_RUN_NUMBER);
    let answer = desk.read_opening_answer(place)?;

    assert_eq!(&answer, expected);
    assert!(!engine.was_searched()?);
    Ok(())
}

#[test]
fn test_describe_task_shell_property_only_the_place_of_the_task_opens()
-> Result<(), String> {
    if !is_rerun() {
        return rerun_beside_an_engine(OFFERED_TEST_NAME);
    }

    let engine = StandInEngine::find_installed()?;
    let desk = ShellDesk::start_in_docker()?;
    for state in ANSWERING_STATES {
        for noted_places in NOTED_PLACES {
            engine.enter_state(state)?;
            desk.note_places(noted_places)?;
            if noted_places == [HERE] {
                let accepted = RunnerMessage::Accepted;
                check_docker_is_not_asked(&desk, &engine, &accepted)?;
            } else {
                check_docker_decides(&desk, &engine, state)?;
            }
        }
    }

    for noted_places in PLACES_BEFORE_A_SILENT_DOCKER {
        engine.enter_state(EngineState::Silent)?;
        desk.note_places(noted_places)?;
        check_docker_decides(&desk, &engine, EngineState::Silent)?;
    }
    Ok(())
}

#[test]
fn test_describe_task_shell_property_docker_off_offer_is_never_asked()
-> Result<(), String> {
    if !is_rerun() {
        return rerun_beside_an_engine(NOT_OFFERED_TEST_NAME);
    }

    let engine = StandInEngine::find_installed()?;
    engine.enter_state(EngineState::WithContainer)?;
    let desk = ShellDesk::start()?;
    for noted_places in NOTED_PLACES {
        desk.note_places(noted_places)?;
        let expected = if noted_places.contains(&IN_DOCKER) {
            refuse_with(&NodeError::TaskContainerGone)
        } else {
            RunnerMessage::Accepted
        };
        check_docker_is_not_asked(&desk, &engine, &expected)?;
    }
    Ok(())
}
