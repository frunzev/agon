use crate::feature_model::{Feature, Rule, Scenario};
use crate::feature_parsing::ParseProblem;
use crate::gherkin_lines::{GherkinLine, classify_line};
use crate::open_scenario::{OpenScenario, ScenarioForm};

const FIRST_LINE: usize = 1;

pub(crate) struct LocatedProblem {
    pub(crate) line: usize,
    pub(crate) problem: ParseProblem,
}

#[derive(Clone, Copy)]
pub(crate) struct SourceLine<'text> {
    pub(crate) number: usize,
    pub(crate) text: &'text str,
}

struct PendingTags {
    line: usize,
    tags: Vec<String>,
}

#[derive(Default)]
pub(crate) struct FeatureParser {
    feature_name: Option<String>,
    rules: Vec<Rule>,
    pending_tags: Option<PendingTags>,
    open_scenario: Option<OpenScenario>,
}

pub(crate) fn unexpected_line(source_line: SourceLine<'_>) -> LocatedProblem {
    LocatedProblem {
        line: source_line.number,
        problem: ParseProblem::UnexpectedLine {
            text: source_line.text.trim().to_owned(),
        },
    }
}

impl FeatureParser {
    pub(crate) fn read_line(
        &mut self,
        source_line: SourceLine<'_>,
    ) -> Result<(), LocatedProblem> {
        let line = classify_line(source_line.text);
        self.refuse_dangling_tags(&line)?;

        match line {
            GherkinLine::Blank => Ok(()),
            GherkinLine::Tags(tags) => {
                self.collect_tags(tags, source_line.number);
                Ok(())
            }
            GherkinLine::Feature(name) => {
                self.start_feature(name, source_line)
            }
            GherkinLine::Rule(name) => self.start_rule(name, source_line),
            GherkinLine::Scenario(name) => {
                self.start_scenario(name, ScenarioForm::Plain, source_line)
            }
            GherkinLine::Outline(name) => {
                self.start_scenario(name, ScenarioForm::Outline, source_line)
            }
            GherkinLine::Examples => self
                .open_scenario_at(source_line)?
                .start_examples(source_line),
            GherkinLine::Step(word, text) => self
                .open_scenario_at(source_line)?
                .add_step(word, text, source_line),
            GherkinLine::TableRow(cells) => self
                .open_scenario_at(source_line)?
                .add_table_row(cells, source_line),
            GherkinLine::Description => self.accept_description(source_line),
        }
    }

    pub(crate) fn finish(mut self) -> Result<Feature, LocatedProblem> {
        if let Some(pending_tags) = &self.pending_tags {
            return Err(LocatedProblem {
                line: pending_tags.line,
                problem: ParseProblem::TagsWithoutScenario,
            });
        }

        self.close_scenario()?;
        let Some(name) = self.feature_name else {
            return Err(LocatedProblem {
                line: FIRST_LINE,
                problem: ParseProblem::MissingFeature,
            });
        };
        Ok(Feature {
            name,
            rules: self.rules,
        })
    }

    fn refuse_dangling_tags(
        &self,
        line: &GherkinLine<'_>,
    ) -> Result<(), LocatedProblem> {
        let Some(pending_tags) = &self.pending_tags else {
            return Ok(());
        };

        let is_tag_target = matches!(
            line,
            GherkinLine::Blank
                | GherkinLine::Tags(_)
                | GherkinLine::Scenario(_)
                | GherkinLine::Outline(_)
        );
        if is_tag_target {
            return Ok(());
        }

        Err(LocatedProblem {
            line: pending_tags.line,
            problem: ParseProblem::TagsWithoutScenario,
        })
    }

    fn collect_tags(&mut self, tags: Vec<String>, line_number: usize) {
        match &mut self.pending_tags {
            Some(pending_tags) => pending_tags.tags.extend(tags),
            None => {
                self.pending_tags = Some(PendingTags {
                    line: line_number,
                    tags,
                });
            }
        }
    }

    fn start_feature(
        &mut self,
        name: &str,
        source_line: SourceLine<'_>,
    ) -> Result<(), LocatedProblem> {
        if self.feature_name.is_some() {
            return Err(unexpected_line(source_line));
        }
        self.feature_name = Some(name.to_owned());
        Ok(())
    }

    fn start_rule(
        &mut self,
        name: &str,
        source_line: SourceLine<'_>,
    ) -> Result<(), LocatedProblem> {
        if self.feature_name.is_none() {
            return Err(unexpected_line(source_line));
        }

        self.close_scenario()?;
        self.rules.push(Rule {
            name: name.to_owned(),
            scenarios: Vec::new(),
        });
        Ok(())
    }

    fn start_scenario(
        &mut self,
        name: &str,
        form: ScenarioForm,
        source_line: SourceLine<'_>,
    ) -> Result<(), LocatedProblem> {
        if self.rules.is_empty() {
            return Err(unexpected_line(source_line));
        }

        self.close_scenario()?;
        let tags = self
            .pending_tags
            .take()
            .map(|pending_tags| pending_tags.tags)
            .unwrap_or_default();
        let scenario = Scenario {
            name: name.to_owned(),
            tags,
            steps: Vec::new(),
            line: source_line.number,
        };
        self.open_scenario = Some(OpenScenario { scenario, form });
        Ok(())
    }

    fn open_scenario_at(
        &mut self,
        source_line: SourceLine<'_>,
    ) -> Result<&mut OpenScenario, LocatedProblem> {
        self.open_scenario
            .as_mut()
            .ok_or_else(|| unexpected_line(source_line))
    }

    fn accept_description(
        &self,
        source_line: SourceLine<'_>,
    ) -> Result<(), LocatedProblem> {
        let is_feature_description =
            self.feature_name.is_some() && self.rules.is_empty();
        if is_feature_description {
            return Ok(());
        }
        Err(unexpected_line(source_line))
    }

    fn close_scenario(&mut self) -> Result<(), LocatedProblem> {
        let Some(open_scenario) = self.open_scenario.take() else {
            return Ok(());
        };

        let closed_scenarios = open_scenario.close()?;
        if let Some(current_rule) = self.rules.last_mut() {
            current_rule.scenarios.extend(closed_scenarios);
        }
        Ok(())
    }
}
