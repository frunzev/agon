use serde_json::{Value, json};

use crate::support::requirements::agent_starts::read_agent_starts;
use crate::support::requirements::fleet_work::{CLAIM_LIMIT, show_run};
use crate::support::requirements::task_agents::TaskAgents;
use crate::support::waiting::wait_for;

const SERVER_IS_AWAY: &str = "could not reach the app server";
const AGENT_AUTHOR: &str = "agent";
const WORK_SIGN: &str = "still at work";
pub const STOP_COMMAND: &str = "cancel_run";
pub const RETRY_COMMAND: &str = "retry_run";
pub const FILES_HEADING: &str = "\n\nAttached files:\n";

fn list_agent_texts(run: &Value) -> Vec<String> {
    let mut texts = Vec::new();
    for message in run["chat"].as_array().into_iter().flatten() {
        if message["author"] == AGENT_AUTHOR {
            let text = message["text"].as_str().unwrap_or_default();
            texts.push(text.to_owned());
        }
    }
    texts
}

pub fn read_words(message: &str) -> &str {
    match message.split_once(FILES_HEADING) {
        Some((words, _files)) => words,
        None => message,
    }
}

impl TaskAgents {
    pub fn wait_for_message(
        &mut self,
        title: &str,
        text: &str,
    ) -> Result<String, String> {
        let description = format!("the agent of {title} to hear {text}");
        wait_for(CLAIM_LIMIT, &description, || {
            for heard in self.read_heard(title)? {
                let message = heard["message"].as_str().unwrap_or_default();
                if read_words(message) == text {
                    return Ok(Some(message.to_owned()));
                }
            }
            Ok(None)
        })
    }

    pub fn send_message(
        &mut self,
        title: &str,
        text: &str,
    ) -> Result<(), String> {
        let run_id = self.run_id(title)?;
        self.send_message_to_run(&run_id, text)
    }

    pub fn send_message_to_run(
        &mut self,
        run_id: &str,
        text: &str,
    ) -> Result<(), String> {
        let fleet = self.fleet()?;
        fleet.run(&json!({
            "command": "send_chat_message",
            "workspace_id": fleet.workspace_id,
            "run_id": run_id,
            "text": text,
        }))?;
        Ok(())
    }

    pub fn change_run(
        &mut self,
        title: &str,
        command: &str,
    ) -> Result<(), String> {
        let run_id = self.run_id(title)?;
        let change = json!({ "command": command, "run_id": run_id });
        self.fleet()?.run(&change)?;
        Ok(())
    }

    pub fn read_run(&mut self, title: &str) -> Result<Value, String> {
        let run_id = self.run_id(title)?;
        show_run(self.fleet()?, &run_id)
    }

    pub fn wait_for_run_status(
        &mut self,
        title: &str,
        status: &str,
    ) -> Result<Value, String> {
        let description = format!("the run of {title} to be {status}");
        wait_for(CLAIM_LIMIT, &description, || {
            let run = match self.read_run(title) {
                Err(problem) if problem.starts_with(SERVER_IS_AWAY) => {
                    return Ok(None);
                }
                read => read?,
            };
            Ok((run["status"] == status).then_some(run))
        })
    }

    pub fn wait_for_agent_text(
        &mut self,
        title: &str,
        expected_part: &str,
    ) -> Result<(), String> {
        let description = format!("the chat to show {expected_part}");
        wait_for(CLAIM_LIMIT, &description, || {
            let texts = list_agent_texts(&self.read_run(title)?);
            let is_shown =
                texts.iter().any(|text| text.contains(expected_part));
            Ok(is_shown.then_some(()))
        })
    }

    pub fn check_goes_on_working(
        &mut self,
        title: &str,
    ) -> Result<(), String> {
        self.order(title, &json!({ "order": "say", "text": WORK_SIGN }))?;
        self.wait_for_agent_text(title, WORK_SIGN)?;
        self.wait_for_run_status(title, "running")?;
        let key = self.agent(title)?.key;
        let records = self.fleet()?.records_folder();
        let start_count = read_agent_starts(records, &key)?.len();
        if start_count != 1 {
            return Err(format!("the agent was started {start_count} times"));
        }
        Ok(())
    }
}
