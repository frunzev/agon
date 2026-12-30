use std::path::{Path, PathBuf};
use std::{fs, io};

use thiserror::Error;

use crate::feature_model::Feature;
use crate::feature_parsing::{FeatureParseError, parse_feature};

const REPOSITORY_FROM_CRATE: &str = "../../..";
const REQUIREMENTS_FOLDER: &str = "requirements";
const MODULES_FOLDER: &str = "src/modules";
const FEATURES_FOLDER: &str = "features";
const FEATURE_SUFFIX: &str = ".feature";

#[derive(Debug, Error)]
pub enum RequirementLoadError {
    #[error("cannot read {path}: {source}")]
    Unreadable { path: String, source: io::Error },
    #[error("cannot list the requirements: {0}")]
    Unlisted(#[from] io::Error),
    #[error(transparent)]
    Unparseable(#[from] FeatureParseError),
}

pub fn read_requirement_file_names()
-> Result<Vec<String>, RequirementLoadError> {
    let paths = find_requirement_files(&repository_folder())?;
    let mut file_names: Vec<String> =
        paths.iter().map(|path| read_name(path)).collect();
    file_names.sort();
    Ok(file_names)
}

pub fn load_requirement_feature(
    file_name: &str,
) -> Result<Feature, RequirementLoadError> {
    let repository = repository_folder();
    let path = find_requirement_files(&repository)?
        .into_iter()
        .find(|path| read_name(path) == file_name)
        .unwrap_or_else(|| Path::new(REQUIREMENTS_FOLDER).join(file_name));
    let file_label = path.to_string_lossy();

    let text =
        fs::read_to_string(repository.join(&path)).map_err(|source| {
            RequirementLoadError::Unreadable {
                path: file_label.clone().into_owned(),
                source,
            }
        })?;

    Ok(parse_feature(&text, &file_label)?)
}

pub fn find_requirement_files(repository: &Path) -> io::Result<Vec<PathBuf>> {
    let requirements = Path::new(REQUIREMENTS_FOLDER);
    let mut paths = list_entries(repository, requirements)?;
    paths.retain(|path| read_name(path).ends_with(FEATURE_SUFFIX));

    for module in list_entries(repository, Path::new(MODULES_FOLDER))? {
        let features = module.join(FEATURES_FOLDER);
        if !repository.join(&features).is_dir() {
            continue;
        }
        for feature in list_entries(repository, &features)? {
            let requirement = feature
                .join(format!("{}{FEATURE_SUFFIX}", read_name(&feature)));
            if repository.join(&requirement).is_file() {
                paths.push(requirement);
            }
        }
    }
    Ok(paths)
}

fn list_entries(repository: &Path, folder: &Path) -> io::Result<Vec<PathBuf>> {
    fs::read_dir(repository.join(folder))?
        .map(|entry| Ok(folder.join(entry?.file_name())))
        .collect()
}

fn read_name(path: &Path) -> String {
    let name = path.file_name().unwrap_or_default();
    name.to_string_lossy().into_owned()
}

fn repository_folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(REPOSITORY_FROM_CRATE)
}
