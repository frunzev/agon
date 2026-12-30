use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use orchestration_requirements::feature_parsing::parse_feature;
use orchestration_requirements::requirement_files::{
    RequirementLoadError, find_requirement_files, load_requirement_feature,
    read_requirement_file_names,
};
use proptest::collection::{btree_map, btree_set};
use proptest::prelude::*;

const REPOSITORY: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../..");
const FEATURE_SUFFIX: &str = ".feature";
const NAME: &str = "[a-z]{1,8}_[a-z]{1,8}";
const RUNNER_TAGS: [&str; 7] = [
    "@server",
    "@runner",
    "@cli",
    "@link",
    "@doorkeeper",
    "@guard",
    "@ui",
];

fn write_empty_file(path: &Path) -> std::io::Result<()> {
    fs::create_dir_all(path.parent().unwrap_or(path))?;
    fs::write(path, "")
}

#[test]
fn test_read_requirement_file_names_property_lists_sorted_feature_files()
-> Result<(), RequirementLoadError> {
    let file_names = read_requirement_file_names()?;

    assert_ne!(file_names.len(), 0);
    assert!(file_names.is_sorted_by(|one, next| one < next));
    for file_name in &file_names {
        assert!(file_name.ends_with(FEATURE_SUFFIX), "{file_name}");
        assert!(!file_name.contains('/'), "{file_name}");
    }
    Ok(())
}

#[test]
fn test_load_requirement_feature_property_agrees_with_parsing_the_file()
-> Result<(), Box<dyn std::error::Error>> {
    let repository = Path::new(REPOSITORY);
    for path in find_requirement_files(repository)? {
        let text = fs::read_to_string(repository.join(&path))?;
        let file_name = path.file_name().unwrap_or_default();

        let loaded = load_requirement_feature(&file_name.to_string_lossy())?;

        assert_eq!(loaded, parse_feature(&text, &path.to_string_lossy())?);
    }
    Ok(())
}

#[test]
fn test_requirements_folder_property_points_at_the_repository_requirements()
-> Result<(), Box<dyn std::error::Error>> {
    let repository = Path::new(REPOSITORY);
    for path in find_requirement_files(repository)? {
        let text = fs::read_to_string(repository.join(&path))?;
        assert!(text.starts_with("Feature:"), "{}", path.display());
    }
    Ok(())
}

#[test]
fn test_requirement_files_property_every_scenario_names_its_runner()
-> Result<(), RequirementLoadError> {
    for file_name in read_requirement_file_names()? {
        for rule in load_requirement_feature(&file_name)?.rules {
            for scenario in rule.scenarios {
                let tags = &scenario.tags;
                assert!(
                    tags.iter().any(|tag| RUNNER_TAGS.contains(&tag.as_str())),
                    "{file_name}: {}",
                    scenario.name
                );
            }
        }
    }
    Ok(())
}

proptest! {
    #[test]
    fn test_load_requirement_feature_property_a_missing_file_is_unreadable(
        file_name in "[a-z]{12}-missing\\.feature",
    ) {
        let outcome = load_requirement_feature(&file_name);

        let expected_path = format!("requirements/{file_name}");
        let is_unreadable = matches!(
            outcome,
            Err(RequirementLoadError::Unreadable { ref path, .. })
                if *path == expected_path
        );
        prop_assert!(is_unreadable);
    }

    #[test]
    fn test_find_requirement_files_property_finds_them_wherever_they_lie(
        old_names in btree_set(NAME, 0..4),
        features in btree_map(NAME, NAME, 0..4),
        stray in NAME,
    ) {
        let repository = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join("requirement_files_property");
        if repository.exists() {
            fs::remove_dir_all(&repository)?;
        }
        let modules = Path::new("src/modules");
        let mut expected: BTreeSet<PathBuf> = old_names
            .iter()
            .map(|name| format!("requirements/{name}{FEATURE_SUFFIX}").into())
            .collect();
        for (feature, module) in &features {
            let folder = modules.join(module).join("features").join(feature);
            write_empty_file(&repository.join(&folder).join("api.rs"))?;
            write_empty_file(
                &repository.join(&folder).join(format!("x{stray}.feature")),
            )?;
            expected.insert(folder.join(format!("{feature}{FEATURE_SUFFIX}")));
        }
        for path in &expected {
            write_empty_file(&repository.join(path))?;
        }
        write_empty_file(&repository.join("requirements/notes.txt"))?;
        fs::create_dir_all(repository.join(modules).join("ui"))?;

        let found = find_requirement_files(&repository)?;

        let unique: BTreeSet<PathBuf> = found.iter().cloned().collect();
        prop_assert_eq!(found.len(), unique.len());
        prop_assert_eq!(unique, expected);
    }
}
