use std::net::TcpStream;
use std::time::Duration;

use agon_modules::tasks::RunEvent;
use serde_json::{Value, json};

use crate::support::requirements::agent_starts::read_agent_starts;
use crate::support::requirements::fleet_work::CLAIM_LIMIT;
use crate::support::requirements::task_agents::{ASKING_POLICY, TaskAgents};
use crate::support::requirements::watch_trust_steps::LOCAL_NETWORK_LINK;
use crate::support::waiting::wait_for;

const LOG_EVENT_KIND: &str = "log_appended";
const OPENED_SIGN: &str = "the task is open";
const LIVE_LIMIT: Duration = Duration::from_secs(2);
const MOST_HEAVY_EVENTS_AT_ONCE: usize = 5;

#[derive(Debug, Default)]
pub struct TaskWindowWorld {
    pub agents: TaskAgents,
    pub last_title: Option<String>,
    pub question: Option<String>,
    pub program: Option<String>,
    pub edited_path: Option<String>,
    pub slash_command: Option<String>,
    pub sent_text: Option<String>,
    pub opened_chat: Option<Value>,
    pub unanswered_push: Option<TcpStream>,
    pub stopped_run_id: Option<String>,
    pub refusal: Option<String>,
    pub unread_flood: Option<UnreadFlood>,
}

#[derive(Debug)]
pub struct UnreadFlood {
    pub sent: Vec<RunEvent>,
    pub taken_in_unread: Vec<RunEvent>,
    pub taken_in_later: Vec<RunEvent>,
}

impl UnreadFlood {
    pub fn is_held_back(&self) -> bool {
        let count = self.taken_in_unread.len();
        (1..=MOST_HEAVY_EVENTS_AT_ONCE).contains(&count)
    }

    pub fn is_whole(&self) -> bool {
        let taken_in = self.taken_in_unread.iter().chain(&self.taken_in_later);
        taken_in.eq(&self.sent)
    }
}

impl TaskWindowWorld {
    pub fn last_title(&self) -> Result<String, String> {
        self.last_title
            .clone()
            .ok_or_else(|| "no task is named".to_owned())
    }

    pub fn save_task(&mut self, title: &str) -> Result<(), String> {
        self.last_title = Some(title.to_owned());
        self.agents.save_task(title, &json!(ASKING_POLICY))
    }

    pub fn start_working_agent(&mut self, title: &str) -> Result<(), String> {
        self.save_task(title)?;
        self.agents.start_agent(title)
    }

    pub fn wait_for_line(
        &mut self,
        is_expected: impl Fn(&Value) -> bool,
    ) -> Result<(), String> {
        self.wait_for_live_line(CLAIM_LIMIT, is_expected)
    }

    fn wait_for_live_line(
        &mut self,
        limit: Duration,
        is_expected: impl Fn(&Value) -> bool,
    ) -> Result<(), String> {
        let run_id = self.agents.run_id(&self.last_title()?)?;
        let watch = json!({ "command": "watch_run", "run_id": run_id });
        let fleet = self.agents.fleet()?;
        wait_for(limit, "the live line in the task window", || {
            let view = fleet.run(&watch)?;
            let mut events = view["events"].as_array().into_iter().flatten();
            let is_shown = events.any(|event| {
                event["kind"] == LOG_EVENT_KIND && is_expected(&event["line"])
            });
            Ok(is_shown.then_some(()))
        })
    }

    pub fn open_task(&mut self, title: &str) -> Result<(), String> {
        self.start_working_agent(title)?;
        let run_id = self.agents.run_id(title)?;
        let watch = json!({ "command": "watch_run", "run_id": run_id });
        let fleet = self.agents.fleet()?;
        wait_for(CLAIM_LIMIT, "the link to the runner", || {
            let view = fleet.run(&watch)?;
            Ok((view["link"] == LOCAL_NETWORK_LINK).then_some(()))
        })?;
        let sign = json!({ "order": "print_line", "line": OPENED_SIGN });
        self.agents.order(title, &sign)?;
        self.wait_for_line(|line| line["text"] == OPENED_SIGN)
    }

    pub fn check_line_shows_live(
        &mut self,
        is_expected: impl Fn(&Value) -> bool,
    ) -> Result<(), String> {
        self.wait_for_live_line(LIVE_LIMIT, is_expected)
    }

    pub fn read_only_start_prompt(&mut self) -> Result<String, String> {
        let title = self.last_title()?;
        let key = self.agents.agent(&title)?.key;
        let records = self.agents.fleet()?.records_folder();
        let starts = read_agent_starts(records, &key)?;
        let [only_start] = starts.as_slice() else {
            return Err(format!("the agent has the starts {starts:?}"));
        };
        Ok(only_start.prompt.clone())
    }

    pub fn list_started_programs(&mut self) -> Result<Vec<String>, String> {
        let title = self.last_title()?;
        let key = self.agents.agent(&title)?.key;
        let records = self.agents.fleet()?.records_folder();
        let mut programs = Vec::new();
        for start in read_agent_starts(records, &key)? {
            programs.push(start.program);
        }
        Ok(programs)
    }

    pub fn wait_for_two_messages(
        &mut self,
        earlier: &str,
        later: &str,
    ) -> Result<String, String> {
        let title = self.last_title()?;
        wait_for(CLAIM_LIMIT, "both messages", || {
            let mut heard_text = String::new();
            for heard in self.agents.read_heard(&title)? {
                let message = heard["message"].as_str().unwrap_or_default();
                heard_text.push_str(message);
                heard_text.push('\n');
            }
            let has_both =
                heard_text.contains(earlier) && heard_text.contains(later);
            Ok(has_both.then_some(heard_text))
        })
    }
}
