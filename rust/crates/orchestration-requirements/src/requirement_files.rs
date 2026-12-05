use std::fs;
use std::path::{Path, PathBuf};

use thiserror::Error;

use crate::feature_model::Feature;
use crate::feature_parsing::{FeatureParseError, parse_feature};

const REQUIREMENTS_FROM_CRATE: &str = "../../../requirements";
const REQUIREMENTS_LABEL: &str = "requirements";
const FEATURE_SUFFIX: &str = ".feature";

#[derive(Debug, Error)]
pub enum RequirementLoadError {
    #[error("cannot read {path}: {source}")]
    Unreadable {
        path: String,
        source: std::io::Error,
    },
    #[error(transparent)]
    Unparseable(#[from] FeatureParseError),
}

pub fn read_requirement_file_names()
-> Result<Vec<String>, RequirementLoadError> {
    let unreadable_folder =
        |source: std::io::Error| RequirementLoadError::Unreadable {
            path: REQUIREMENTS_LABEL.to_owned(),
            source,
        };

    let mut file_names = Vec::new();
    let entries =
        fs::read_dir(requirements_folder()).map_err(unreadable_folder)?;
    for entry in entries {
        let entry = entry.map_err(unreadable_folder)?;
        let file_name = entry.file_name().to_string_lossy().into_owned();
        if file_name.ends_with(FEATURE_SUFFIX) {
            file_names.push(file_name);
        }
    }

    file_names.sort();
    Ok(file_names)
}

pub fn load_requirement_feature(
    file_name: &str,
) -> Result<Feature, RequirementLoadError> {
    let file_label = format!("{REQUIREMENTS_LABEL}/{file_name}");
    let path = requirements_folder().join(file_name);

    let text = fs::read_to_string(path).map_err(|source| {
        RequirementLoadError::Unreadable {
            path: file_label.clone(),
            source,
        }
    })?;

    Ok(parse_feature(&text, &file_label)?)
}

fn requirements_folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(REQUIREMENTS_FROM_CRATE)
}
