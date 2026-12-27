use std::collections::BTreeMap;
use std::io;

pub type AgentEnvironment = BTreeMap<String, String>;

#[cfg(unix)]
pub(super) fn has_program_succeeded(
    program: &str,
    arguments: &[&str],
    environment: &AgentEnvironment,
) -> io::Result<bool> {
    let home = std::env::home_dir()
        .ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))?;
    let arguments: Vec<String> =
        arguments.iter().map(ToString::to_string).collect();
    let mut variables = Vec::new();
    for (name, text) in environment {
        variables.push((name.as_str(), text.clone()));
    }
    let outcome = crate::reaper_safe_program::run_program(
        program, &arguments, &variables, &home,
    )?;
    Ok(outcome.has_succeeded())
}

#[cfg(not(unix))]
pub(super) fn has_program_succeeded(
    program: &str,
    arguments: &[&str],
    environment: &AgentEnvironment,
) -> io::Result<bool> {
    let output = std::process::Command::new(program)
        .args(arguments)
        .envs(environment)
        .output()?;
    Ok(output.status.success())
}
