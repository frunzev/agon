use crate::feature_model::{DataTable, Scenario, Step};
use crate::feature_parser::{LocatedProblem, SourceLine, unexpected_line};
use crate::feature_parsing::ParseProblem;
use crate::gherkin_lines::StepWord;
use crate::outline_expansion::expand_outline;

pub(crate) enum ScenarioForm {
    Plain,
    Outline,
    OutlineWithExamples(DataTable),
}

pub(crate) struct OpenScenario {
    pub(crate) scenario: Scenario,
    pub(crate) form: ScenarioForm,
}

impl OpenScenario {
    pub(crate) fn start_examples(
        &mut self,
        source_line: SourceLine<'_>,
    ) -> Result<(), LocatedProblem> {
        if !matches!(self.form, ScenarioForm::Outline) {
            return Err(unexpected_line(source_line));
        }
        self.form = ScenarioForm::OutlineWithExamples(Vec::new());
        Ok(())
    }

    pub(crate) fn add_step(
        &mut self,
        word: StepWord,
        text: &str,
        source_line: SourceLine<'_>,
    ) -> Result<(), LocatedProblem> {
        if matches!(self.form, ScenarioForm::OutlineWithExamples(_)) {
            return Err(unexpected_line(source_line));
        }

        let previous_kind = self.scenario.steps.last().map(|step| step.kind);
        let kind = match (word, previous_kind) {
            (StepWord::Starting(kind), _)
            | (StepWord::Continuing, Some(kind)) => kind,
            (StepWord::Continuing, None) => {
                return Err(LocatedProblem {
                    line: source_line.number,
                    problem: ParseProblem::ContinuationWithoutStep,
                });
            }
        };

        self.scenario.steps.push(Step {
            kind,
            text: text.to_owned(),
            table: Vec::new(),
        });
        Ok(())
    }

    pub(crate) fn add_table_row(
        &mut self,
        cells: Vec<String>,
        source_line: SourceLine<'_>,
    ) -> Result<(), LocatedProblem> {
        let table = match &mut self.form {
            ScenarioForm::OutlineWithExamples(examples) => examples,
            ScenarioForm::Plain | ScenarioForm::Outline => {
                match self.scenario.steps.last_mut() {
                    Some(last_step) => &mut last_step.table,
                    None => return Err(unexpected_line(source_line)),
                }
            }
        };

        let expected = table.first().map_or(cells.len(), Vec::len);
        if cells.len() != expected {
            return Err(LocatedProblem {
                line: source_line.number,
                problem: ParseProblem::UnevenTableRow {
                    expected,
                    found: cells.len(),
                },
            });
        }
        table.push(cells);
        Ok(())
    }

    pub(crate) fn close(self) -> Result<Vec<Scenario>, LocatedProblem> {
        let line = self.scenario.line;
        if self.scenario.steps.is_empty() {
            return Err(LocatedProblem {
                line,
                problem: ParseProblem::ScenarioWithoutSteps,
            });
        }

        let outline_without_examples = LocatedProblem {
            line,
            problem: ParseProblem::OutlineWithoutExamples,
        };
        match self.form {
            ScenarioForm::Plain => Ok(vec![self.scenario]),
            ScenarioForm::Outline => Err(outline_without_examples),
            ScenarioForm::OutlineWithExamples(examples) => {
                match examples.split_first() {
                    Some((header, rows)) if !rows.is_empty() => {
                        Ok(expand_outline(&self.scenario, header, rows))
                    }
                    _ => Err(outline_without_examples),
                }
            }
        }
    }
}
