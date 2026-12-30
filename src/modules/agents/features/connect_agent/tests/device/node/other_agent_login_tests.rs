use serde_json::{Value, json};

use crate::support::login_runner::{
    ClaudePresence, LoginRunner, local_sandbox,
};

fn start_or_panic() -> LoginRunner {
    match LoginRunner::start(&local_sandbox(), ClaudePresence::Installed) {
        Ok(started) => started,
        Err(problem) => panic!("the runner starts: {problem}"),
    }
}

fn start_login(
    nodes: &LoginRunner,
    agent: &str,
    place: &str,
) -> Result<Value, String> {
    nodes.run(&json!({
        "command": "start_agent_login",
        "agent": agent,
        "place": place,
    }))
}

fn type_code(nodes: &LoginRunner, code: &str) -> Result<Value, String> {
    nodes.wait_for_login_text("Paste code here if prompted")?;
    nodes.run(&json!({
        "command": "type_agent_login",
        "keys": format!("{code}\r"),
    }))?;
    nodes.wait_for_login_end()
}

fn read_codex_login(nodes: &LoginRunner) -> Result<Value, String> {
    let status = nodes.read_login_status()?;
    Ok(status["codex_login"].clone())
}

#[test]
fn logging_in_to_codex_runs_codex_login() {
    let nodes = start_or_panic();
    assert_eq!(read_codex_login(&nodes), Ok(json!("not_logged_in")));

    let started = start_login(&nodes, "codex", "local_process");
    let ending = type_code(&nodes, "abc");

    assert_eq!(started, Ok(Value::Null));
    let Ok(ending) = ending else {
        panic!("the login ends: {ending:?}");
    };
    assert_eq!(ending["agent"], "codex", "{ending}");
    assert_eq!(ending["command"], "codex login", "{ending}");
    assert_eq!(ending["state"], "finished", "{ending}");
    assert_eq!(read_codex_login(&nodes), Ok(json!("logged_in")));
}

#[test]
fn a_failed_codex_login_names_codex() {
    let nodes = start_or_panic();

    let started = start_login(&nodes, "codex", "local_process");
    let ending = type_code(&nodes, "");

    assert_eq!(started, Ok(Value::Null));
    let problem = ending.map(|ending| ending["problem"].clone());
    assert_eq!(problem, Ok(json!("Codex stopped with code 1")));
    assert_eq!(read_codex_login(&nodes), Ok(json!("not_logged_in")));
}

#[test]
fn only_the_first_claude_code_logs_in_for_containers() {
    let nodes = start_or_panic();

    let codex = start_login(&nodes, "codex", "container");
    let gemini = start_login(&nodes, "gemini_cli", "container");
    let second_claude = nodes.run(&json!({
        "command": "start_agent_login",
        "agent": "claude_code",
        "subscription": 2,
        "place": "container",
    }));
    let open_login = nodes.run(&json!({ "command": "read_agent_login" }));

    let codex_problem = "Codex can log in only on this computer";
    let gemini_problem = "Gemini CLI can log in only on this computer";
    let claude_problem = "Claude Code can log in only on this computer";
    assert_eq!(codex, Err(codex_problem.to_owned()));
    assert_eq!(gemini, Err(gemini_problem.to_owned()));
    assert_eq!(second_claude, Err(claude_problem.to_owned()));
    assert_eq!(open_login, Ok(Value::Null));
}
