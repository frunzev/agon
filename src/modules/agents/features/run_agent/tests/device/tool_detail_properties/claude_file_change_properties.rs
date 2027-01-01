use agon_modules::agents::FileChange;
use proptest::collection::vec;
use proptest::prelude::*;
use serde_json::{Value, json};

use crate::run_agent::device::tool_detail_properties::tool_detail_support::{
    MAXIMUM_FILE_TEXT_CHARACTERS, MAXIMUM_INPUT_CHARACTERS, any_long_text,
    any_plain_text, any_relative_path, any_tool_name, claude_tool_use_line,
    inside_task_folder, is_capped_copy, read_single_claude_call,
};

const LARGEST_EDIT_COUNT: usize = 5;
const FILE_CHANGING_TOOLS: [&str; 4] =
    ["Edit", "MultiEdit", "Write", "NotebookEdit"];

fn any_edit() -> impl Strategy<Value = (String, String)> {
    (any_plain_text(), any_plain_text())
}

fn expected_change(path: &str, old_text: &str, new_text: &str) -> FileChange {
    FileChange {
        path: path.to_owned(),
        old_text: old_text.to_owned(),
        new_text: new_text.to_owned(),
    }
}

proptest! {
    #[test]
    fn test_replace_texts_property_edit_gives_one_change(
        relative_path in any_relative_path(),
        (old_text, new_text) in any_edit(),
    ) {
        let input = json!({
            "file_path": inside_task_folder(&relative_path),
            "old_string": old_text,
            "new_string": new_text,
            "replace_all": false,
        });
        let line = claude_tool_use_line(Some("toolu_1"), "Edit", &input);

        let call = read_single_claude_call(line)?;

        let expected =
            vec![expected_change(&relative_path, &old_text, &new_text)];
        prop_assert_eq!(call.file_changes, expected);
    }

    #[test]
    fn test_replace_texts_property_multi_edit_keeps_every_edit_in_order(
        relative_path in any_relative_path(),
        edits in vec(any_edit(), 0..LARGEST_EDIT_COUNT),
    ) {
        let mut rendered_edits = Vec::new();
        let mut expected = Vec::new();
        for (old_text, new_text) in &edits {
            rendered_edits.push(
                json!({"old_string": old_text, "new_string": new_text}),
            );
            expected.push(expected_change(&relative_path, old_text, new_text));
        }
        let input = json!({
            "file_path": inside_task_folder(&relative_path),
            "edits": rendered_edits,
        });
        let line = claude_tool_use_line(Some("toolu_1"), "MultiEdit", &input);

        let call = read_single_claude_call(line)?;

        prop_assert_eq!(call.file_changes, expected);
    }

    #[test]
    fn test_write_text_property_written_files_have_no_old_text(
        relative_path in any_relative_path(),
        content in any_plain_text(),
        (tool_name, path_field, text_field) in prop_oneof![
            Just(("Write", "file_path", "content")),
            Just(("NotebookEdit", "notebook_path", "new_source")),
        ],
    ) {
        let input = json!({
            path_field: inside_task_folder(&relative_path),
            text_field: content,
        });
        let line = claude_tool_use_line(Some("toolu_1"), tool_name, &input);

        let call = read_single_claude_call(line)?;

        let expected = vec![expected_change(&relative_path, "", &content)];
        prop_assert_eq!(call.file_changes, expected);
    }

    #[test]
    fn test_shorten_within_characters_property_file_texts_stay_in_cap(
        old_text in any_long_text(),
        new_text in any_long_text(),
    ) {
        let input = json!({
            "file_path": inside_task_folder("lib/a.dart"),
            "old_string": old_text,
            "new_string": new_text,
        });
        let line = claude_tool_use_line(Some("toolu_1"), "Edit", &input);

        let call = read_single_claude_call(line)?;

        let [change] = call.file_changes.as_slice() else {
            return Err(TestCaseError::fail("expected one change"));
        };
        prop_assert!(is_capped_copy(
            &change.old_text,
            &old_text,
            MAXIMUM_FILE_TEXT_CHARACTERS
        ));
        prop_assert!(is_capped_copy(
            &change.new_text,
            &new_text,
            MAXIMUM_FILE_TEXT_CHARACTERS
        ));
        prop_assert!(call.input.chars().count() <= MAXIMUM_INPUT_CHARACTERS);
    }

    #[test]
    fn test_fit_file_change_property_outside_paths_and_texts_stay_whole(
        outside_path in prop_oneof![
            "/workspaces/[a-z]{1,8}",
            "/tmp/[a-z]{1,8}/workspace/[a-z]{1,8}",
            "relative/[a-z]{1,8}",
            "/home/agent/workspace/\\.\\./[a-z]{1,8}",
        ],
        tool_name in proptest::sample::select(FILE_CHANGING_TOOLS.to_vec()),
    ) {
        let mentioned_text = format!("see {} here", inside_task_folder("x"));
        let input = json!({
            "file_path": outside_path,
            "notebook_path": outside_path,
            "old_string": mentioned_text,
            "new_string": mentioned_text,
            "content": mentioned_text,
            "new_source": mentioned_text,
            "edits": [{"old_string": mentioned_text, "new_string": "b"}],
        });
        let line = claude_tool_use_line(Some("toolu_1"), tool_name, &input);

        let call = read_single_claude_call(line)?;

        prop_assert!(!call.file_changes.is_empty());
        for change in &call.file_changes {
            prop_assert_eq!(&change.path, &outside_path);
            let texts = [change.old_text.as_str(), change.new_text.as_str()];
            prop_assert!(texts.contains(&mentioned_text.as_str()));
        }
    }

    #[test]
    fn test_read_file_changes_property_other_tools_change_no_files(
        tool_name in prop_oneof![
            Just("Read".to_owned()),
            Just("Grep".to_owned()),
            Just("Bash".to_owned()),
            any_tool_name(),
        ],
        relative_path in any_relative_path(),
        content in any_plain_text(),
    ) {
        prop_assume!(!FILE_CHANGING_TOOLS.contains(&tool_name.as_str()));
        let input = json!({
            "file_path": inside_task_folder(&relative_path),
            "old_string": content,
            "new_string": content,
            "content": content,
        });
        let line = claude_tool_use_line(Some("toolu_1"), &tool_name, &input);

        let call = read_single_claude_call(line)?;

        prop_assert!(call.file_changes.is_empty());
    }

    #[test]
    fn test_replace_texts_property_changes_without_a_path_are_skipped(
        tool_name in proptest::sample::select(FILE_CHANGING_TOOLS.to_vec()),
        content in any_plain_text(),
        path in prop_oneof![Just(Value::Null), Just(json!(7))],
    ) {
        let input = json!({
            "file_path": path,
            "notebook_path": path,
            "old_string": content,
            "new_string": content,
            "content": content,
            "new_source": content,
            "edits": [{"old_string": content, "new_string": content}],
        });
        let line = claude_tool_use_line(Some("toolu_1"), tool_name, &input);

        let call = read_single_claude_call(line)?;

        prop_assert!(call.file_changes.is_empty());
    }

    #[test]
    fn test_fit_file_change_property_extra_separators_still_give_relative(
        relative_path in any_relative_path(),
        extra_separators in "/{1,3}",
        content in any_plain_text(),
    ) {
        let task_folder = inside_task_folder("");
        let path =
            format!("{task_folder}{extra_separators}{relative_path}");
        let input = json!({"file_path": path, "content": content});
        let line = claude_tool_use_line(Some("toolu_1"), "Write", &input);

        let call = read_single_claude_call(line)?;

        let expected = vec![expected_change(&relative_path, "", &content)];
        prop_assert_eq!(call.file_changes, expected);
    }

    #[test]
    fn test_fit_file_change_property_the_task_folder_itself_is_a_dot(
        ending in prop_oneof![Just(""), Just("/"), Just("//")],
        tool_name in proptest::sample::select(FILE_CHANGING_TOOLS.to_vec()),
    ) {
        let task_folder = inside_task_folder("");
        let folder_name = task_folder.trim_end_matches('/');
        let path = format!("{folder_name}{ending}");
        let input = json!({
            "file_path": path,
            "notebook_path": path,
            "edits": [{"old_string": "a", "new_string": "b"}],
        });
        let line = claude_tool_use_line(Some("toolu_1"), tool_name, &input);

        let call = read_single_claude_call(line)?;

        let paths: Vec<&str> = call
            .file_changes
            .iter()
            .map(|change| change.path.as_str())
            .collect();
        prop_assert_eq!(paths, vec!["."]);
    }
}
