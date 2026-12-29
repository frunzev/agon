use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use orchestration_hub::command_specification::CommandSpecification;

const PARAMETER_OPTION: &str = "-D";
const PROFILE_OPTION: &str = "-p";
const ALLOW: &str = "allow";
const EVERY_OPERATION: &str = "default";
const PARAMETER_REFERENCE: &str = "param";
const SUBPATH_FILTER: &str = "subpath";
const PREFIX_FILTER: &str = "prefix";
const LITERAL_FILTER: &str = "literal";
const SERVICE_FILTER: &str = "global-name-prefix";
const DRIVER_FILTER: &str = "iokit-user-client-class-regex";
const FILTERS: [&str; 5] = [
    SUBPATH_FILTER,
    PREFIX_FILTER,
    LITERAL_FILTER,
    SERVICE_FILTER,
    DRIVER_FILTER,
];
const FILTERS_OF_OWN_THINGS: [&str; 2] =
    ["same-sandbox", "com.apple.sandbox.pty"];
const ANY_KIND: char = '*';
pub const READING: &str = "file-read*";
pub const WRITING: &str = "file-write*";
const MOVING: &str = "file-write-unlink";

#[derive(Debug)]
pub struct GuardedCommand {
    pub parameters: BTreeMap<String, PathBuf>,
    pub rules: Vec<String>,
    pub inner_command: Vec<String>,
}

impl GuardedCommand {
    pub fn parse(command: &CommandSpecification) -> Option<Self> {
        let mut parameters = BTreeMap::new();
        let mut arguments = command.arguments.iter();
        let mut option = arguments.next()?;
        while option == PARAMETER_OPTION {
            let (name, path) = arguments.next()?.split_once('=')?;
            parameters.insert(name.to_owned(), PathBuf::from(path));
            option = arguments.next()?;
        }
        if option != PROFILE_OPTION {
            return None;
        }
        let profile = arguments.next()?;
        Some(Self {
            parameters,
            rules: profile.lines().map(str::to_owned).collect(),
            inner_command: arguments.cloned().collect(),
        })
    }

    pub fn can_read(&self, path: &Path) -> bool {
        self.allows(READING, path)
    }

    pub fn can_change(&self, path: &Path) -> bool {
        self.allows(WRITING, path)
    }

    pub fn can_move(&self, path: &Path) -> bool {
        self.allows(MOVING, path)
    }

    pub fn can_reach(&self, operation: &str, name: &str) -> bool {
        self.allows(operation, Path::new(name))
    }

    fn allows(&self, operation: &str, path: &Path) -> bool {
        let mut is_allowed = false;
        for rule in &self.rules {
            if names_only_own_things(rule) {
                continue;
            }
            if let Some(verdict) = self.judge(rule, operation, path) {
                is_allowed = verdict == ALLOW;
            }
        }
        is_allowed
    }

    fn judge(
        &self,
        rule: &str,
        operation: &str,
        path: &Path,
    ) -> Option<String> {
        let plain_rule = rule.replace(['(', ')', '"', '#', '^'], " ");
        let mut words = plain_rule.split_whitespace().peekable();
        let verdict = words.next()?.to_owned();
        let mut names_operation = false;
        while let Some(word) = words.next_if(|word| !is_filter(word)) {
            names_operation |= includes_operation(word, operation);
        }
        if !names_operation {
            return None;
        }

        let mut matches_path = words.peek().is_none();
        while let Some(filter) = words.next() {
            let mut target = words.next()?;
            if target == PARAMETER_REFERENCE {
                target = self.parameters.get(words.next()?)?.to_str()?;
            }
            matches_path |= match filter {
                PREFIX_FILTER | SERVICE_FILTER | DRIVER_FILTER => {
                    path.to_str()?.starts_with(target)
                }
                LITERAL_FILTER => path == Path::new(target),
                _ => path.starts_with(target),
            };
        }
        matches_path.then_some(verdict)
    }
}

fn names_only_own_things(rule: &str) -> bool {
    FILTERS_OF_OWN_THINGS
        .iter()
        .any(|filter| rule.contains(filter))
}

fn is_filter(word: &str) -> bool {
    FILTERS.contains(&word)
}

fn includes_operation(word: &str, operation: &str) -> bool {
    let kind = word.strip_suffix(ANY_KIND);
    word == operation
        || word == EVERY_OPERATION
        || kind.is_some_and(|kind| operation.starts_with(kind))
}
