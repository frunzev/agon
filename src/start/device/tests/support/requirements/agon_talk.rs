use serde_json::{Value, json};

use crate::support::error_description::describe;
use crate::support::json_text::read_text;
use crate::support::requirements::agent_runs::read_words;
use crate::support::requirements::agent_starts::read_agent_starts;
use crate::support::requirements::fleet::Fleet;
use crate::support::requirements::fleet_work::{
    CLAIM_LIMIT, ask_agent_to_report, release_agent, show_run,
};
use crate::support::waiting::wait_for;

pub const AGON_KEY: &str = "";
const AGON_RUNNER_NAME: &str = "agon-desk";
const BLOCK_OPENING: &str = "```agon\n";
const BLOCK_CLOSING: &str = "\n```";
const NOTE_OPENING: &str = "[Agon app]\n";

#[derive(Debug, Default)]
pub struct AgonTalk {
    run_id: Option<String>,
    pub shares_the_runner: bool,
    pub agent_kind: Option<&'static str>,
}

pub fn read_last_message(run: &Value) -> &str {
    let messages = run["chat"].as_array();
    let last_message = messages.and_then(|messages| messages.last());
    last_message
        .and_then(|message| message["text"].as_str())
        .unwrap_or_default()
}

pub fn plan_answer(
    fleet: &Fleet,
    agent_key: &str,
    answer: &str,
) -> Result<(), String> {
    let quoted_answer = json!(answer).to_string();
    let escaped_answer = quoted_answer.trim_matches('"');
    ask_agent_to_report(fleet, agent_key, escaped_answer)?;
    release_agent(fleet, agent_key)
}

fn write_commands(commands: &[Value]) -> String {
    let block = json!(commands);
    format!("I do it now.\n{BLOCK_OPENING}{block}{BLOCK_CLOSING}")
}

fn read_commands(reply: &str) -> Result<Vec<Value>, String> {
    let (_, after_opening) = reply
        .split_once(BLOCK_OPENING)
        .ok_or("the reply holds no commands")?;
    let block = after_opening
        .strip_suffix(BLOCK_CLOSING)
        .ok_or("the block of commands never ends")?;
    serde_json::from_str(block).map_err(describe)
}

pub fn write_note(content: &Value) -> String {
    format!("{NOTE_OPENING}{content}")
}

impl AgonTalk {
    pub fn answer_with_words(
        &mut self,
        fleet: &mut Fleet,
        message: &str,
        words: &str,
    ) -> Result<(), String> {
        let reply = self.exchange(fleet, message, words)?;
        if reply == words {
            return Ok(());
        }
        Err(format!("Agon answered {reply:?} instead of {words:?}"))
    }

    pub fn answer_with_commands(
        &mut self,
        fleet: &mut Fleet,
        message: &str,
        commands: &[Value],
    ) -> Result<Vec<Value>, String> {
        let mut command_replies = Vec::new();
        for command in self.hear_commands(fleet, message, commands)? {
            let command_reply = fleet.run(&command);
            let command_reply = command_reply
                .map_err(|problem| format!("{command} failed: {problem}"))?;
            command_replies.push(command_reply);
        }
        Ok(command_replies)
    }

    pub fn hear_commands(
        &mut self,
        fleet: &mut Fleet,
        message: &str,
        commands: &[Value],
    ) -> Result<Vec<Value>, String> {
        let planned_reply = write_commands(commands);
        let reply = self.exchange(fleet, message, &planned_reply)?;
        read_commands(&reply)
    }

    pub fn read_last_words(&self, fleet: &Fleet) -> Result<String, String> {
        let run_id = self.run_id.as_ref().ok_or("Agon was never asked")?;
        let run = show_run(fleet, run_id)?;
        Ok(read_last_message(&run).to_owned())
    }

    fn exchange(
        &mut self,
        fleet: &mut Fleet,
        message: &str,
        planned_reply: &str,
    ) -> Result<String, String> {
        if !self.shares_the_runner {
            fleet.pair_runner(AGON_RUNNER_NAME)?;
        }
        plan_answer(fleet, AGON_KEY, planned_reply)?;
        self.send(fleet, message)?;
        let run_id = self.run_id.as_ref().ok_or("the chat has no run")?;
        let reply = wait_for_answer_to(fleet, run_id, message)?;
        check_agent_read(fleet, message)?;
        Ok(reply)
    }

    fn send(&mut self, fleet: &Fleet, message: &str) -> Result<(), String> {
        if let Some(run_id) = &self.run_id {
            fleet.run(&json!({
                "command": "send_chat_message",
                "workspace_id": fleet.workspace_id,
                "run_id": run_id,
                "text": message,
            }))?;
            return Ok(());
        }

        let choice = self.agent_kind.map(|kind| json!({ "agent": kind }));
        let chat = fleet.run(&json!({
            "command": "start_agon_chat",
            "workspace_id": fleet.workspace_id,
            "message": message,
            "choice": choice,
        }))?;
        self.run_id = Some(read_text(&chat, "/run_id")?);
        Ok(())
    }
}

fn wait_for_answer_to(
    fleet: &Fleet,
    run_id: &str,
    message: &str,
) -> Result<String, String> {
    wait_for(CLAIM_LIMIT, "Agon to answer", || {
        let run = show_run(fleet, run_id)?;
        if run["status"] == "failed" {
            return Err(format!("the chat with Agon failed: {run}"));
        }
        let last_message = read_last_message(&run);
        let is_answered = run["status"] == "done" && last_message != message;
        Ok(is_answered.then(|| last_message.to_owned()))
    })
}

fn check_agent_read(fleet: &Fleet, message: &str) -> Result<(), String> {
    let starts = read_agent_starts(fleet.records_folder(), AGON_KEY)?;
    let words = read_words(message);
    if starts.iter().any(|start| start.prompt.contains(words)) {
        return Ok(());
    }
    Err(format!("no agent read {message:?}"))
}
