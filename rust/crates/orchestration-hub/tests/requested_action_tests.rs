mod temporary_paths;

use orchestration_core::approval::ApprovalAction;
use orchestration_hub::claude_control::ToolPermissionRequest;
use orchestration_hub::requested_action::describe_requested_action;
use proptest::prelude::*;
use serde_json::{Value, json};
use temporary_paths::temporary_path;

const TASK_FOLDER_INSIDE_TEMPORARY_FOLDER: &str =
    "someone/Library/Application Support/agon/worktrees/task-7";
const LONGEST_SUMMARY_CHARACTERS: usize = 81;
const HIDDEN_CHARACTER_PATTERN: &str = concat!(
    "[\\p{Default_Ignorable_Code_Point}\\p{Bidi_Control}",
    "\\x01-\\x08\\x0E-\\x1F\\x7F]",
);
const KEPT_COMMAND_PATTERN: &str = concat!(
    "[a-zA-Z0-9_é中][a-zA-Z0-9_é中שע\t ;&|=:-]{0,400}",
    "(\n[a-z ]{1,80}){0,3}",
);
const TASK_FOLDER_INSIDE_TEMPORARY_FOLDER_PATTERN: &str = concat!(
    "[a-z]{1,8}/Library/Application Support/",
    "[a-z.]{1,20}/task-[0-9]{1,4}",
);

fn task_folder() -> String {
    temporary_path(TASK_FOLDER_INSIDE_TEMPORARY_FOLDER)
}

fn any_task_folder() -> impl Strategy<Value = String> {
    TASK_FOLDER_INSIDE_TEMPORARY_FOLDER_PATTERN
        .prop_map(|inside| temporary_path(&inside))
}

fn request_for(tool_name: &str, input: Value) -> ToolPermissionRequest {
    ToolPermissionRequest {
        request_id: "request-1".to_string(),
        tool_name: tool_name.to_string(),
        input,
    }
}

fn read_summary_and_command(action: &ApprovalAction) -> (String, String) {
    match action {
        ApprovalAction::RunCommand {
            summary, command, ..
        } => (summary.clone(), command.clone()),
        _ => (String::new(), String::new()),
    }
}

fn describe(tool_name: &str, input: Value) -> ApprovalAction {
    describe_requested_action(&request_for(tool_name, input), &task_folder())
}

fn any_hidden_character() -> impl Strategy<Value = char> {
    HIDDEN_CHARACTER_PATTERN
        .prop_filter_map("one character", |text| text.chars().next())
}

fn any_tool_with_field() -> impl Strategy<Value = (&'static str, &'static str)>
{
    prop_oneof![
        Just(("Bash", "command")),
        Just(("Edit", "file_path")),
        Just(("MultiEdit", "file_path")),
        Just(("Write", "file_path")),
        Just(("Read", "file_path")),
        Just(("NotebookEdit", "notebook_path")),
        Just(("Grep", "pattern")),
        Just(("Glob", "pattern")),
        Just(("WebFetch", "url")),
        Just(("WebSearch", "query")),
    ]
}

proptest! {
    #[test]
    fn test_describe_requested_action_property_uses_the_description(
        (tool_name, field) in any_tool_with_field(),
        detail in "[a-z0-9/._ -]{1,80}",
        description in "[A-Z][a-z0-9 ]{0,60}[a-z]",
    ) {
        let input = json!({field: detail, "description": description});

        let action = describe(tool_name, input);

        let (summary, _) = read_summary_and_command(&action);
        prop_assert_eq!(summary, description);
    }

    #[test]
    fn test_describe_requested_action_property_label_hides_the_task_folder(
        task_folder in any_task_folder(),
        (tool_name, field) in any_tool_with_field(),
        before in "\\PC{0,40}",
        after in "[a-zA-Z0-9_é中-]{1,12}(/[a-zA-Z0-9_é中 -]{1,12}){0,3}",
        has_description in any::<bool>(),
    ) {
        prop_assume!(!before.contains(&task_folder));
        let detail =
            format!("{before} {task_folder}/{after} \"{task_folder}\"");
        let mut input = json!({field: detail});
        if has_description {
            let description = format!("{task_folder} {before} {task_folder}");
            input["description"] = json!(description);
        }
        let request = request_for(tool_name, input);

        let action = describe_requested_action(&request, &task_folder);

        let (summary, command) = read_summary_and_command(&action);
        prop_assert!(!summary.contains(&task_folder));
        prop_assert!(!command.contains(&task_folder));
    }

    #[test]
    fn test_describe_requested_action_property_keeps_the_whole_command(
        task_folder in any_task_folder(),
        (tool_name, field) in any_tool_with_field(),
        detail in KEPT_COMMAND_PATTERN,
        has_folder in any::<bool>(),
    ) {
        let given_detail = if has_folder {
            format!("{task_folder}/{detail}")
        } else {
            detail.clone()
        };
        let input = json!({field: given_detail.clone(), "other": "ignored"});
        let request = request_for(tool_name, input);

        let action = describe_requested_action(&request, &task_folder);

        let (_, command) = read_summary_and_command(&action);
        prop_assert_eq!(command, detail);
    }

    #[test]
    fn test_describe_requested_action_property_hidden_characters_show_as_codes(
        (tool_name, field) in any_tool_with_field(),
        before in "[a-z][a-z ;#]{0,20}",
        hidden in any_hidden_character(),
        after in "[a-z]{1,20}",
        has_description in any::<bool>(),
    ) {
        let text = format!("{before}{hidden}{after}");
        let mut input = json!({field: text});
        if has_description {
            input["description"] = json!(text);
        }

        let action = describe(tool_name, input);

        let (summary, command) = read_summary_and_command(&action);
        let code = hidden.escape_unicode().to_string();
        prop_assert_eq!(command, format!("{before}{code}{after}"));
        prop_assert!(!summary.contains(hidden), "{summary:?}");
        prop_assert!(!has_description || summary.contains(&code));
    }

    #[test]
    fn test_describe_requested_action_property_label_is_one_short_line(
        tool_name in "[A-Za-z_]{1,20}",
        (known_tool, field) in any_tool_with_field(),
        detail in "\\PC{0,300}(\n\\PC{0,80}){0,3}",
        description in proptest::option::of("\\PC{0,300}(\n\\PC{0,80}){0,2}"),
        is_known in any::<bool>(),
    ) {
        let chosen_tool = if is_known {
            known_tool
        } else {
            tool_name.as_str()
        };
        let mut input = json!({field: detail});
        if let Some(description) = description {
            input["description"] = json!(description);
        }

        let action = describe(chosen_tool, input);

        let (summary, _) = read_summary_and_command(&action);
        prop_assert!(!summary.trim().is_empty());
        prop_assert!(!summary.contains('\n'));
        prop_assert!(summary.chars().count() <= LONGEST_SUMMARY_CHARACTERS);
        let ApprovalAction::RunCommand { tool, .. } = action else {
            return Err(TestCaseError::fail("not a run command"));
        };
        prop_assert_eq!(tool, chosen_tool);
    }
}
