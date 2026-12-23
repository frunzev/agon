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
    let entries: Vec<fs::DirEntry> = fs::read_dir(requirements_folder())
        .and_then(Iterator::collect)
        .map_err(|source| describe_unreadable(REQUIREMENTS_LABEL, source))?;

    let mut file_names = Vec::new();
    for entry in entries {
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

    let text = fs::read_to_string(path)
        .map_err(|source| describe_unreadable(&file_label, source))?;

    Ok(parse_feature(&text, &file_label)?)
}

fn describe_unreadable(
    label: &str,
    source: std::io::Error,
) -> RequirementLoadError {
    RequirementLoadError::Unreadable {
        path: label.to_owned(),
        source,
    }
}

fn requirements_folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(REQUIREMENTS_FROM_CRATE)
}
