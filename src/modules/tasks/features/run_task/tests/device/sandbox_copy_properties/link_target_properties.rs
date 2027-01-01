use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use agon_modules::tasks::stays_in_project;
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::select;
use tempfile::TempDir;

use crate::support::error_description::describe;
use crate::support::property_failure::fail;

const LINK_CASES: u32 = 400;
const MOST_LINKS: usize = 6;
const DEEPEST_PLACE: usize = 3;
const LONGEST_TARGET: usize = 7;
const FOLDER_NAMES: [&str; 3] = ["a", "b", "c"];
const TARGET_STEPS: [&str; 6] = ["a", "b", "c", "..", "..", "."];
const LEVELS_ABOVE: usize = 8;

fn path_strategy() -> impl Strategy<Value = String> {
    vec(select(&FOLDER_NAMES[..]), 1..=DEEPEST_PLACE)
        .prop_map(|names| names.join("/"))
}

fn target_strategy() -> impl Strategy<Value = String> {
    vec(select(&TARGET_STEPS[..]), 1..=LONGEST_TARGET)
        .prop_map(|steps| steps.join("/"))
}

fn fill_every_level(top: &Path) -> Result<PathBuf, std::io::Error> {
    let mut level = top.to_path_buf();
    for _ in 0..LEVELS_ABOVE {
        for name in FOLDER_NAMES {
            fs::create_dir_all(level.join(name).join("a/b/c"))?;
        }
        level.push("level");
    }
    let project = level.join("project");
    fs::create_dir_all(&project)?;
    fs::canonicalize(project)
}

fn place_links(
    project: &Path,
    links: &[(String, String)],
) -> Result<Vec<PathBuf>, std::io::Error> {
    let mut placed = Vec::new();
    for (link_path, target) in links {
        let link = project.join(link_path);
        let folder = link.parent().unwrap_or(project);
        let is_real_folder = fs::create_dir_all(folder).is_ok()
            && fs::canonicalize(folder)? == folder;
        let is_free = link.symlink_metadata().is_err();
        if stays_in_project(link_path, target) && is_real_folder && is_free {
            symlink(target, &link)?;
            placed.push(link);
        }
    }
    Ok(placed)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(LINK_CASES))]

    #[test]
    fn test_stays_in_project_property_no_chain_of_links_leads_out(
        links in vec((path_strategy(), target_strategy()), 1..=MOST_LINKS),
    ) {
        let top = TempDir::new().map_err(fail)?;
        let project = fill_every_level(top.path()).map_err(describe)
            .map_err(fail)?;

        let placed = place_links(&project, &links).map_err(fail)?;

        for link in placed {
            if let Ok(place) = fs::canonicalize(&link) {
                prop_assert!(place.starts_with(&project), "{:?}", links);
            }
        }
    }

    #[test]
    fn test_stays_in_project_property_a_way_down_is_kept(
        link_path in path_strategy(),
        steps_up in 0..DEEPEST_PLACE,
        way_down in path_strategy(),
    ) {
        let depth = link_path.matches('/').count();
        let target = format!("{}{way_down}", "../".repeat(steps_up));

        let stays = stays_in_project(&link_path, &target);

        prop_assert_eq!(stays, steps_up <= depth);
    }

    #[test]
    fn test_stays_in_project_property_places_of_the_computer_are_refused(
        link_path in path_strategy(),
        way in path_strategy(),
        start in select(vec!["/", "//", "C:", "C:\\", "\\\\", "file:/"]),
    ) {
        let target = format!("{start}{way}");

        prop_assert!(!stays_in_project(&link_path, &target));
    }

    #[test]
    fn test_stays_in_project_property_no_link_enters_the_git_folder(
        link_path in path_strategy(),
        git_folder in select(vec![
            ".git", ".GIT", ".Git", "git~1", "GIT~1", ".git.", ".git ",
        ]),
        way in path_strategy(),
    ) {
        let target = format!("{git_folder}/{way}");

        prop_assert!(!stays_in_project(&link_path, &target));
        prop_assert!(!stays_in_project(&link_path, git_folder));
    }
}
