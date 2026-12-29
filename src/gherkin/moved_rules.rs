use crate::feature_model::Feature;
use crate::requirement_files::{
    RequirementLoadError, load_requirement_feature,
};

#[derive(Clone, Copy, Debug)]
pub struct MovedRule<'names> {
    pub runner_file: &'names str,
    pub file: &'names str,
    pub rule: &'names str,
}

pub fn load_feature_with_moved_rules(
    runner_file: &str,
    moved_rules: &[MovedRule],
) -> Result<Feature, RequirementLoadError> {
    let mut feature = load_requirement_feature(runner_file)?;
    for moved in moved_rules {
        if moved.runner_file == runner_file {
            let mut source = load_requirement_feature(moved.file)?;
            source.rules.retain(|rule| rule.name == moved.rule);
            feature.rules.append(&mut source.rules);
        }
    }
    Ok(feature)
}
