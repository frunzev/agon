use agon_modules::agents::relate_to_task_folder;
use proptest::prelude::*;

use crate::run_agent::device::tool_detail_properties::tool_detail_support::any_relative_path;

const TASK_FOLDER_ITSELF: &str = ".";

fn any_task_folder() -> impl Strategy<Value = String> {
    let segment = concat!(
        "[a-zA-Z0-9é中_-]",
        "[a-zA-Z0-9é中 _.-]{0,9}",
        "[a-zA-Z0-9é中_-]"
    );
    proptest::collection::vec(segment, 1..5)
        .prop_map(|segments| format!("/{}", segments.join("/")))
}

fn any_spacer() -> impl Strategy<Value = &'static str> {
    prop_oneof![Just("="), Just(":"), any_path_ending_spacer()]
}

fn any_path_ending_spacer() -> impl Strategy<Value = &'static str> {
    prop_oneof![
        Just(" "),
        Just("\n"),
        Just("\""),
        Just("'"),
        Just("("),
        Just(" && "),
        Just("; "),
        Just(" | "),
    ]
}

fn any_word() -> impl Strategy<Value = String> {
    "[a-z][a-z0-9 -]{0,12}"
}

fn any_lookalike_mention(
    task_folder: String,
) -> impl Strategy<Value = String> {
    let longer_name = "[a-zA-Z0-9_.~+@%,-]{1,6}";
    let wider_path = "[a-zA-Z0-9_./]{1,6}";
    let longer_folder = task_folder.clone();
    let deeper_folder = task_folder.clone();
    let parent_path = task_folder;
    prop_oneof![
        longer_name.prop_map(move |suffix| format!("{longer_folder}{suffix}")),
        wider_path.prop_map(move |prefix| format!("{prefix}{deeper_folder}")),
        "[a-z]{1,8}".prop_map(move |name| format!("{parent_path}/../{name}")),
    ]
}

proptest! {
    #[test]
    fn test_relate_to_task_folder_property_inside_paths_become_relative(
        task_folder in any_task_folder(),
        relative_path in any_relative_path(),
        before in any_word(),
        spacer in any_spacer(),
        after in any_word(),
        extra_separators in "/{0,2}",
    ) {
        let text = format!(
            "{before}{spacer}{task_folder}/{extra_separators}{relative_path}\
             {spacer}{after}"
        );

        let related = relate_to_task_folder(&text, &task_folder);

        let expected =
            format!("{before}{spacer}{relative_path}{spacer}{after}");
        prop_assert_eq!(related, expected);
    }

    #[test]
    fn test_relate_to_task_folder_property_the_folder_itself_becomes_a_dot(
        task_folder in any_task_folder(),
        ending in prop_oneof![Just(""), Just("/"), Just("//")],
        spacer in any_path_ending_spacer(),
        after in any_word(),
    ) {
        let text = format!("cd {task_folder}{ending}{spacer}{after}");

        let related = relate_to_task_folder(&text, &task_folder);

        let expected = format!("cd {TASK_FOLDER_ITSELF}{spacer}{after}");
        prop_assert_eq!(related, expected);
    }

    #[test]
    fn test_relate_to_task_folder_property_paths_outside_stay_unchanged(
        (task_folder, outside_path) in any_task_folder().prop_flat_map(
            |task_folder| {
                let mention = any_lookalike_mention(task_folder.clone());
                (Just(task_folder), mention)
            }
        ),
        before in any_word(),
        spacer in any_spacer(),
    ) {
        let text = format!("{before}{spacer}{outside_path}");
        prop_assume!(text.matches(task_folder.as_str()).count() == 1);

        let related = relate_to_task_folder(&text, &task_folder);

        prop_assert_eq!(related, text);
    }

    #[test]
    fn test_relate_to_task_folder_property_text_without_the_folder_is_kept(
        task_folder in any_task_folder(),
        text in any::<String>(),
    ) {
        prop_assume!(!text.contains(&task_folder));

        let related = relate_to_task_folder(&text, &task_folder);

        prop_assert_eq!(related, text);
    }

    #[test]
    fn test_relate_to_task_folder_property_never_leaves_a_folder_mention(
        task_folder in any_task_folder(),
        pieces in proptest::collection::vec(
            (any_word(), any_spacer(), any_relative_path(), any::<bool>()),
            0..5,
        ),
    ) {
        let names_no_other_folder = pieces.iter().all(|piece| {
            !format!("/{}", piece.2).contains(&task_folder)
        });
        prop_assume!(names_no_other_folder);
        let mut text = String::new();
        for (word, spacer, relative_path, names_the_folder) in &pieces {
            text.push_str(word);
            text.push_str(spacer);
            text.push_str(&task_folder);
            if !*names_the_folder {
                text.push('/');
                text.push_str(relative_path);
            }
            text.push_str(spacer);
        }

        let related = relate_to_task_folder(&text, &task_folder);

        prop_assert!(!related.contains(&task_folder), "{}", related);
    }

    #[test]
    fn test_relate_to_task_folder_property_is_idempotent(
        task_folder in any_task_folder(),
        text in prop_oneof![
            any::<String>(),
            "[a-z /.&;'\"]{0,40}",
        ],
        relative_path in any_relative_path(),
        spacer in any_spacer(),
    ) {
        let mixed_text = format!(
            "{text}{spacer}{task_folder}/{relative_path}{spacer}{task_folder}"
        );

        let related_once = relate_to_task_folder(&mixed_text, &task_folder);
        let related_twice = relate_to_task_folder(&related_once, &task_folder);

        prop_assert_eq!(related_twice, related_once);
    }

    #[test]
    fn test_relate_to_task_folder_property_trailing_separator_changes_nothing(
        task_folder in any_task_folder(),
        relative_path in any_relative_path(),
        spacer in any_spacer(),
    ) {
        let text = format!(
            "{task_folder}{spacer}{task_folder}/{relative_path}{spacer}"
        );
        let folder_with_separator = format!("{task_folder}/");

        let related = relate_to_task_folder(&text, &folder_with_separator);

        prop_assert_eq!(related, relate_to_task_folder(&text, &task_folder));
    }

    #[test]
    fn test_relate_to_task_folder_property_blank_folders_change_nothing(
        text in any::<String>(),
        blank_folder in prop_oneof![Just(""), Just("/"), Just("//")],
    ) {
        let related = relate_to_task_folder(&text, blank_folder);

        prop_assert_eq!(related, text);
    }

    #[test]
    fn test_relate_to_task_folder_property_a_detour_inside_stays_inside(
        task_folder in any_task_folder(),
        folders in proptest::collection::vec("[a-z]{1,6}", 1..4),
        extra_steps_up in 0_usize..3,
        file_name in "[a-z]{1,8}",
    ) {
        let way_down = folders.join("/");
        let way_up = "../".repeat(folders.len() + extra_steps_up);
        let inside_path = format!("{way_down}/{way_up}{file_name}");
        let text = format!("{task_folder}/{inside_path}");

        let related = relate_to_task_folder(&text, &task_folder);

        let expected = if extra_steps_up == 0 { inside_path } else { text };
        prop_assert_eq!(related, expected);
    }
}
