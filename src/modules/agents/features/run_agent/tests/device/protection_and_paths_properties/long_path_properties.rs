use std::time::{Duration, Instant};

use agon_modules::agents::relate_to_task_folder;
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::select;

const TASK_FOLDER: &str = "/work/t1";
const LONG_TEXT_CASES: u32 = 6;
const LONG_TEXT_LENGTH: usize = 2_000_000;
const LONGEST_READING: Duration = Duration::from_secs(10);
const PATH_PARTS: [&str; 10] = [
    TASK_FOLDER,
    "/",
    "//",
    "/..",
    "/.",
    "/a",
    " ",
    "\"",
    "\n",
    "b",
];
const ENDINGS: [char; 2] = ['"', '\n'];
const NAME_LETTERS: [char; 7] = ['/', '.', 'a', 'b', 't', '1', 'w'];
const NAME_LETTERS_AFTER: [char; 3] = ['a', 'b', '.'];

fn stays_inside(path_inside: &str) -> bool {
    let length = path_inside.find(ENDINGS).unwrap_or(path_inside.len());
    let mut depth = 0;
    path_inside[..length].split('/').all(|component| {
        depth += match component {
            "" | "." => 0,
            ".." => -1,
            _ => 1,
        };
        depth >= 0
    })
}

fn relate_plainly(text: &str) -> String {
    let mut related = String::new();
    let mut rest = text;
    while let Some(start) = rest.find(TASK_FOLDER) {
        let (before, mention) = rest.split_at(start);
        let after = &mention[TASK_FOLDER.len()..];
        let inside = after.trim_start_matches('/');
        let is_whole = !related
            .chars()
            .chain(before.chars())
            .next_back()
            .is_some_and(|last| NAME_LETTERS.contains(&last))
            && !after.starts_with(NAME_LETTERS_AFTER);
        let names_a_path = inside.len() < after.len()
            && !inside.is_empty()
            && !inside.starts_with([' ', '"', '\n']);
        related.push_str(before);
        if !is_whole || (names_a_path && !stays_inside(inside)) {
            related.push_str(TASK_FOLDER);
            rest = after;
            continue;
        }
        if !names_a_path {
            related.push('.');
        }
        rest = inside;
    }
    related + rest
}

proptest! {
    #[test]
    fn test_relate_to_task_folder_property_every_mention_is_judged_alone(
        parts in vec(select(PATH_PARTS.to_vec()), 0..14),
    ) {
        let text: String = parts.concat();

        let related = relate_to_task_folder(&text, TASK_FOLDER);

        prop_assert_eq!(related, relate_plainly(&text));
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(LONG_TEXT_CASES))]

    #[test]
    fn test_relate_to_task_folder_property_a_crafted_long_path_is_quick(
        between in select(vec!["/.. ", "/../", "//////// ", "/a ", " "]),
    ) {
        let part = format!("{TASK_FOLDER}{between}");
        let text = part.repeat(LONG_TEXT_LENGTH / part.len());
        let started = Instant::now();

        let related = relate_to_task_folder(&text, TASK_FOLDER);

        prop_assert!(related.len() <= text.len());
        prop_assert!(started.elapsed() < LONGEST_READING);
    }
}
