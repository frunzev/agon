use thiserror::Error;

use crate::feature_model::Feature;
use crate::feature_parser::{FeatureParser, LocatedProblem, SourceLine};

#[derive(Clone, Debug, Error, PartialEq, Eq)]
#[error("{file}:{line}: {problem}")]
pub struct FeatureParseError {
    pub file: String,
    pub line: usize,
    pub problem: ParseProblem,
}

#[derive(Clone, Debug, Error, PartialEq, Eq)]
pub enum ParseProblem {
    #[error("the text has no Feature: line")]
    MissingFeature,
    #[error("unexpected line: {text}")]
    UnexpectedLine { text: String },
    #[error("an And or But step needs a step before it")]
    ContinuationWithoutStep,
    #[error("a table row has {found} cells, the first row has {expected}")]
    UnevenTableRow { expected: usize, found: usize },
    #[error("the scenario outline has no examples")]
    OutlineWithoutExamples,
    #[error("the scenario has no steps")]
    ScenarioWithoutSteps,
    #[error("the tags are not followed by a scenario")]
    TagsWithoutScenario,
}

pub fn parse_feature(
    text: &str,
    file_label: &str,
) -> Result<Feature, FeatureParseError> {
    let locate_in_file = |located: LocatedProblem| FeatureParseError {
        file: file_label.to_owned(),
        line: located.line,
        problem: located.problem,
    };

    let mut parser = FeatureParser::default();
    for (index, text_line) in text.lines().enumerate() {
        let source_line = SourceLine {
            number: index + 1,
            text: text_line,
        };
        parser.read_line(source_line).map_err(locate_in_file)?;
    }

    parser.finish().map_err(locate_in_file)
}
