use orchestration_core::tool_activity::{FileChange, ToolCall, ToolOutput};
use orchestration_hub::agent_event::{AgentEvent, ToolAnswer, ToolUse};
use serde_json::json;

const SESSION: &str = "5f0c3e2a-9b1d-4c7e-8a6f-2d4b1e9c7a30";
const BUILD_FAILURE: &str = concat!(
    "** BUILD FAILED **\n\n",
    "error: Signing for \"App\" requires a development team.",
);
const BUILD_CALL_ID: &str = "toolu_01Hc8mV2pQ5wZ3xN7rT1yB6k";
const EDIT_CALL_ID: &str = "toolu_01Rk7nW3qL9vB2xM5tY8zC4d";
const PROJECT_FILE: &str = "ios/App.xcodeproj/project.pbxproj";
const OLD_TEAM: &str = "DEVELOPMENT_TEAM = \"\";";
const NEW_TEAM: &str = "DEVELOPMENT_TEAM = ABCDE12345;";

pub fn expected_claude_stream_events() -> Vec<AgentEvent> {
    let edit_answer = format!("The file {PROJECT_FILE} has been updated.");
    vec![
        AgentEvent::SessionStarted(SESSION.to_string()),
        AgentEvent::Said("I'll build the app first to see the error.".into()),
        build_call(),
        tool_answer(BUILD_CALL_ID, BUILD_FAILURE, true),
        edit_call(),
        tool_answer(EDIT_CALL_ID, &edit_answer, false),
        AgentEvent::Said(
            "The signing team is set and the build passes now.".into(),
        ),
        AgentEvent::Finished,
    ]
}

fn build_call() -> AgentEvent {
    AgentEvent::UsedTool(ToolUse {
        description: "Ran xcodebuild -scheme App".to_owned(),
        call: ToolCall {
            call_id: BUILD_CALL_ID.to_owned(),
            tool: "Bash".to_owned(),
            input: "xcodebuild -scheme App".to_owned(),
            file_changes: Vec::new(),
        },
    })
}

fn edit_call() -> AgentEvent {
    let input = json!({
        "file_path": PROJECT_FILE,
        "old_string": OLD_TEAM,
        "new_string": NEW_TEAM,
    });
    AgentEvent::UsedTool(ToolUse {
        description: format!("Edited {PROJECT_FILE}"),
        call: ToolCall {
            call_id: EDIT_CALL_ID.to_owned(),
            tool: "Edit".to_owned(),
            input: format!("{input:#}"),
            file_changes: vec![FileChange {
                path: PROJECT_FILE.to_owned(),
                old_text: OLD_TEAM.to_owned(),
                new_text: NEW_TEAM.to_owned(),
            }],
        },
    })
}

fn tool_answer(call_id: &str, text: &str, has_failed: bool) -> AgentEvent {
    AgentEvent::ToolAnswered(ToolAnswer {
        output: ToolOutput {
            call_id: call_id.to_owned(),
            text: text.to_owned(),
            file_diffs: Vec::new(),
        },
        has_failed,
    })
}
