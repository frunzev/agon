use chrono::Utc;
use orchestration_core::leader_watch::LeaderWatch;
use orchestration_core::server_keeping::{
    KeeperAction, KeeperObservation, decide_keeper_action, offer_takeover,
};
use orchestration_security::server_group::sign_server_term;
use orchestration_server::StateStorage;

use super::keeper_loop::{KeeperContext, KeeperMemory};
use crate::node_error::NodeError;

pub(super) fn choose_action(
    context: &KeeperContext,
    watch: &LeaderWatch,
    observation: &KeeperObservation<'_>,
) -> Result<KeeperAction, NodeError> {
    let asking = &context.takeover_asking;
    let has_waited = watch.watched_for(Utc::now()) >= context.takeover_after;
    let offered_number = offer_takeover(observation).filter(|_| has_waited);
    let Some(number) = offered_number else {
        asking.withdraw();
        return Ok(decide_keeper_action(observation));
    };
    let server_directory = context.server.settings().data_directory.clone();
    let copy_saved_at = StateStorage::new(server_directory).read_saved_at()?;
    if asking.ask(copy_saved_at).is_confirmed() {
        return Ok(KeeperAction::TakeOver { number });
    }
    Ok(decide_keeper_action(observation))
}

pub(super) fn apply_action(
    context: &KeeperContext,
    memory: &mut KeeperMemory,
    action: KeeperAction,
) -> Result<(), NodeError> {
    let server = &context.server;
    match action {
        KeeperAction::KeepGoing => {}
        KeeperAction::Follow(leader) => {
            memory.followed = Some(leader);
        }
        KeeperAction::StepDown(leader) => {
            server.step_down()?;
            memory.followed = Some(leader);
        }
        KeeperAction::Resume => {
            server.resume_as_active()?;
            memory.followed = None;
        }
        KeeperAction::TakeOver { number } => {
            let term = sign_server_term(
                &context.identity,
                number,
                server.device_id(),
            );
            server.take_over(&term)?;
            context.takeover_asking.withdraw();
            memory.followed = None;
            memory.known_term = Some(term);
        }
    }
    Ok(())
}
