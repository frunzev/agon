use std::collections::BTreeMap;
use std::time::Duration;

use serde_json::{Value, json};

use crate::support::requirements::backups_world::BackupsWorld;
use crate::support::requirements::fleet::{CLIENT_DEVICE_NAME, Fleet};
use crate::support::requirements::notice_texts::{
    list_machine_notices, list_task_notices,
};
use crate::support::requirements::project_files_world::run_as;
use crate::support::requirements::task_agents::TaskAgents;
use crate::support::waiting::wait_for;

const NOTIFICATION_LIMIT: Duration = Duration::from_secs(120);
const CLIENT_ROLE: &str = "client";

#[derive(Debug, Default)]
pub struct NotificationsWorld {
    pub agents: TaskAgents,
    pub backups: Option<BackupsWorld>,
    pub last_title: Option<String>,
    clients: Vec<String>,
    earlier_sequences: BTreeMap<String, u64>,
}

fn read_sequence(events: &Value) -> Result<u64, String> {
    events["latest_sequence"]
        .as_u64()
        .ok_or_else(|| format!("the events have no sequence: {events}"))
}

fn describe_poll(after: u64) -> Value {
    json!({ "command": "poll_events", "after": after })
}

impl NotificationsWorld {
    pub fn name_clients(&mut self, names: Vec<String>) {
        self.agents.client_name = names.first().cloned();
        self.clients = names;
    }

    pub fn list_client_names(&self) -> Vec<String> {
        if self.clients.is_empty() {
            return vec![CLIENT_DEVICE_NAME.to_owned()];
        }
        self.clients.clone()
    }

    pub fn fleet(&mut self) -> Result<&mut Fleet, String> {
        let other_clients = self.clients.iter().skip(1);
        let fleet = self.agents.fleet()?;
        for client in other_clients {
            fleet.pair_machine(client, CLIENT_ROLE)?;
        }
        Ok(fleet)
    }

    pub fn last_title(&self) -> Result<String, String> {
        self.last_title
            .clone()
            .ok_or_else(|| "no task is named".to_owned())
    }

    fn run_on_client(
        &mut self,
        client: &str,
        command: &Value,
    ) -> Result<Value, String> {
        if let Some(backups) = &self.backups {
            return backups.machine(client)?.run(command);
        }
        let is_first_client =
            self.list_client_names().first().map(String::as_str)
                == Some(client);
        let reader = if is_first_client {
            CLIENT_DEVICE_NAME
        } else {
            client
        };
        run_as(self.fleet()?, reader, command)
    }

    pub fn start_listening(&mut self) -> Result<(), String> {
        for client in self.list_client_names() {
            let events = self.run_on_client(&client, &describe_poll(0))?;
            let sequence = read_sequence(&events)?;
            self.earlier_sequences.insert(client, sequence);
        }
        Ok(())
    }

    fn list_notices(&mut self, client: &str) -> Result<Vec<String>, String> {
        let has_tasks = self.backups.is_none();
        let workspace_id = if has_tasks {
            Some(self.fleet()?.workspace_id.clone())
        } else {
            None
        };
        let mut ask = |command: &Value| self.run_on_client(client, command);
        let mut notices = list_machine_notices(&mut ask)?;
        if let Some(workspace_id) = workspace_id {
            notices.extend(list_task_notices(&mut ask, &workspace_id)?);
        }
        Ok(notices)
    }

    pub fn wait_until_notified(
        &mut self,
        client: &str,
        text: &str,
    ) -> Result<(), String> {
        let description = format!("{client} to be notified {text}");
        wait_for(NOTIFICATION_LIMIT, &description, || {
            let notices = self.list_notices(client)?;
            let is_notified = notices.iter().any(|notice| notice == text);
            Ok(is_notified.then_some(()))
        })?;

        let earlier = self
            .earlier_sequences
            .get(client)
            .copied()
            .ok_or_else(|| format!("{client} was not listening"))?;
        let events = self.run_on_client(client, &describe_poll(earlier))?;
        let news = events["notifications"].as_array();
        if news.is_none_or(Vec::is_empty) {
            return Err(format!("{client} got no notification"));
        }
        Ok(())
    }

    pub fn wait_until_user_notified(
        &mut self,
        text: &str,
    ) -> Result<(), String> {
        for client in self.list_client_names() {
            self.wait_until_notified(&client, text)?;
        }
        Ok(())
    }

    pub fn list_machine_events(
        &mut self,
        machine: &str,
    ) -> Result<Vec<String>, String> {
        let stored_state = self.fleet()?.server.read_stored_state()?;
        let opening = format!("{machine} is ");
        let mut events = Vec::new();
        for entry in &stored_state.audit_log {
            let stored_event = entry.event.split_once(' ');
            let (_reporter, event_text) =
                stored_event.ok_or("an event names no reporter")?;
            if event_text.starts_with(&opening) {
                events.push(event_text.to_owned());
            }
        }
        Ok(events)
    }
}
