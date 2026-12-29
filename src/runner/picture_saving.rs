use orchestration_core::attached_files::AttachedFile;
use orchestration_core::identifiers::RunId;
use orchestration_hub::agent_event::{AgentEvent, ShownPicture};

use crate::runner_server::RunnerServer;

pub(crate) async fn save_shown_pictures<S: RunnerServer>(
    server: &S,
    run_id: RunId,
    agent_events: Vec<AgentEvent>,
) -> Vec<AgentEvent> {
    let mut saved_events = Vec::new();
    for agent_event in agent_events {
        saved_events.push(match agent_event {
            AgentEvent::ShowedPicture(picture) => {
                save_picture(server, run_id, picture).await
            }
            other_event => other_event,
        });
    }
    saved_events
}

async fn save_picture<S: RunnerServer>(
    server: &S,
    run_id: RunId,
    picture: ShownPicture,
) -> AgentEvent {
    let saving = server.save_attached_file(run_id, &picture.contents).await;
    match saving {
        Ok(id) => AgentEvent::AttachedFile(AttachedFile {
            id,
            name: picture.name,
        }),
        Err(problem) => AgentEvent::ToolFailed(format!(
            "A picture is not shown: {}",
            problem.reason
        )),
    }
}
