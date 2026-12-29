use std::path::Path;

use orchestration_requirements::feature_parsing::parse_feature;
use orchestration_requirements::requirement_files::{
    RequirementLoadError, load_requirement_feature,
    read_requirement_file_names,
};
use proptest::prelude::*;

const REQUIREMENTS_FROM_CRATE: &str = "../../../requirements";
const FEATURE_SUFFIX: &str = ".feature";

fn read_feature_text(file_name: &str) -> Result<String, std::io::Error> {
    let crate_folder = Path::new(env!("CARGO_MANIFEST_DIR"));
    let path = crate_folder.join(REQUIREMENTS_FROM_CRATE).join(file_name);
    std::fs::read_to_string(path)
}

#[test]
fn test_read_requirement_file_names_property_lists_sorted_feature_files()
-> Result<(), RequirementLoadError> {
    let file_names = read_requirement_file_names()?;

    assert_ne!(file_names.len(), 0);
    let mut sorted_names = file_names.clone();
    sorted_names.sort();
    assert_eq!(file_names, sorted_names);
    for file_name in &file_names {
        assert!(file_name.ends_with(FEATURE_SUFFIX), "{file_name}");
        assert!(!file_name.contains('/'), "{file_name}");
    }
    Ok(())
}

#[test]
fn test_load_requirement_feature_property_agrees_with_parsing_the_file()
-> Result<(), Box<dyn std::error::Error>> {
    for file_name in read_requirement_file_names()? {
        let text = read_feature_text(&file_name)?;
        let label = format!("requirements/{file_name}");

        let loaded = load_requirement_feature(&file_name)?;

        assert_eq!(loaded, parse_feature(&text, &label)?);
    }
    Ok(())
}

#[test]
fn test_requirements_folder_property_points_at_the_repository_requirements()
-> Result<(), Box<dyn std::error::Error>> {
    let file_names = read_requirement_file_names()?;

    for file_name in &file_names {
        let text = read_feature_text(file_name)?;
        assert!(text.starts_with("Feature:"), "{file_name}");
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
}
