pub mod output_reading;

use std::collections::BTreeMap;
use std::path::PathBuf;

use agon_shared::processes::CommandSpecification;

const SHELL: &str = "/bin/sh";
const SCRIPT_OPTION: &str = "-c";
const SCRIPT_NAME: &str = "sh";

pub fn shell_command(
    script: &str,
    arguments: &[String],
    environment: BTreeMap<String, String>,
    working_directory: Option<PathBuf>,
) -> CommandSpecification {
    let mut shell_arguments = vec![
        SCRIPT_OPTION.to_owned(),
        script.to_owned(),
        SCRIPT_NAME.to_owned(),
    ];
    shell_arguments.extend(arguments.iter().cloned());
    CommandSpecification {
        program: SHELL.to_owned(),
        arguments: shell_arguments,
        environment,
        working_directory,
    }
}
