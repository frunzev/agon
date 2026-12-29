use std::path::Path;

use crate::guard_profile::{GuardProfile, resolve_if_present};
use crate::local_process_guard::GuardProblem;

const OPENING_RULES: [&str; 15] = [
    "(version 1)",
    "(allow default)",
    "(deny network*)",
    "(deny job-creation)",
    "(deny lsopen)",
    "(deny appleevent-send)",
    "(deny signal)",
    "(allow signal (target same-sandbox) (signal-number 0))",
    "(deny file-write*)",
    "(allow file-write* (subpath \"/dev\") (subpath \"/private/tmp\") \
     (subpath \"/private/var/folders\"))",
    "(deny file-read-data file-write* (prefix \"/dev/ttys\"))",
    "(allow file-read-data file-write* \
     (require-all (prefix \"/dev/ttys\") \
     (extension \"com.apple.sandbox.pty\")))",
    "(deny mach-lookup \
     (global-name-prefix \"com.apple.windowserver\") \
     (global-name-prefix \"com.apple.CARenderServer\") \
     (global-name-prefix \"com.apple.replayd\") \
     (global-name-prefix \"com.apple.screencaptureui\") \
     (global-name-prefix \"com.apple.axserver\") \
     (global-name-prefix \"com.apple.iohideventsystem\") \
     (global-name-prefix \"com.apple.testmanagerd\") \
     (global-name-prefix \"com.apple.pasteboard\"))",
    "(deny iokit-open* (iokit-user-client-class-regex #\"^IOHID\"))",
    "(deny device-camera device-microphone)",
];
const RULE_SEPARATOR: &str = "\n";
const PARAMETER_OPTION: &str = "-D";
const PROFILE_OPTION: &str = "-p";

#[derive(Debug)]
pub(crate) struct SeatbeltProfile {
    rules: Vec<String>,
    parameters: Vec<String>,
}

impl SeatbeltProfile {
    pub(crate) fn reaching_only(proxy_port: u16) -> Self {
        let mut rules: Vec<String> =
            OPENING_RULES.iter().map(ToString::to_string).collect();
        rules.push(format!(
            "(allow network-outbound (remote ip \"localhost:{proxy_port}\"))"
        ));
        Self {
            rules,
            parameters: Vec::new(),
        }
    }

    pub(crate) fn hide_matching_paths(&mut self, expression: &str) {
        self.add_expression_rule(
            "deny file-read-data file-write*",
            expression,
        );
    }

    pub(crate) fn keep_matching_folders_in_place(&mut self, expression: &str) {
        self.add_expression_rule("deny file-write-unlink", expression);
    }

    pub(crate) fn into_arguments(self) -> Vec<String> {
        let mut arguments = Vec::new();
        for parameter in self.parameters {
            arguments.push(PARAMETER_OPTION.to_owned());
            arguments.push(parameter);
        }
        arguments.push(PROFILE_OPTION.to_owned());
        arguments.push(self.rules.join(RULE_SEPARATOR));
        arguments
    }

    fn add_expression_rule(&mut self, verdict: &str, expression: &str) {
        self.rules
            .push(format!("({verdict} (regex #\"{expression}\"))"));
    }

    fn add_rule(&mut self, verdict: &str, filter: &str, path: &Path) {
        let name = format!("PATH_{}", self.parameters.len());
        self.rules
            .push(format!("({verdict} ({filter} (param \"{name}\")))"));
        self.parameters.push(format!("{name}={}", path.display()));
    }
}

impl GuardProfile for SeatbeltProfile {
    fn hide_folder(&mut self, folder: &Path) {
        self.add_rule("deny file-read* file-write*", "subpath", folder);
        self.add_rule("allow file-read-metadata", "subpath", folder);
    }

    fn allow_reading(&mut self, path: &Path) {
        let path = resolve_if_present(path);
        self.add_rule("allow file-read*", "subpath", &path);
    }

    fn allow_changing(&mut self, path: &Path) {
        let path = resolve_if_present(path);
        self.add_rule("allow file-read* file-write*", "subpath", &path);
    }

    fn allow_changing_files_beginning(&mut self, path: &Path) {
        self.add_rule("allow file-read* file-write*", "prefix", path);
    }

    fn deny_changing(&mut self, path: &Path) -> Result<(), GuardProblem> {
        self.add_rule("deny file-write*", "subpath", path);
        let target = resolve_if_present(path);
        self.add_rule("deny file-write*", "subpath", &target);
        Ok(())
    }

    fn keep_in_place(&mut self, folder: &Path) {
        self.add_rule("deny file-write-unlink", "literal", folder);
    }
}
