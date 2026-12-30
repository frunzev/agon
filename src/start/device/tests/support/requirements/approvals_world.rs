use std::collections::BTreeSet;
use std::time::Duration;

use serde_json::{Value, json};

use crate::support::git_origin::LOCAL_REPOSITORY_ADDRESS;
use crate::support::json_text::read_text;
use crate::support::requirements::agon_talk::AgonTalk;
use crate::support::requirements::fleet::Fleet;
use crate::support::requirements::fleet_work::CLAIM_LIMIT;
use crate::support::requirements::task_agents::{ASKING_POLICY, TaskAgents};
use crate::support::shown_approvals::decide_as_shown;
use crate::support::waiting::wait_for;

pub const APPROVED: &str = "approved";
pub const DENIED: &str = "denied";
pub const NEVER_ASKING_POLICY: &str = "never_ask";
const SETTLING_PAUSE: Duration = Duration::from_secs(3);
const PUSHED_COMMIT: &str = "Fix the login";
const LATE_REFUSAL: &str = "the agent no longer waits for this decision";

#[derive(Debug, Default)]
pub struct ApprovalsWorld {
    pub agents: TaskAgents,
    pub talk: AgonTalk,
    pub last_title: Option<String>,
    pub approval_id: Option<String>,
    pub earlier_approval_id: Option<String>,
    pub decision_outcome: Option<Result<Value, String>>,
    pub shown_approvals: Option<Value>,
    pub push_place: Option<String>,
    pub named_branch: Option<String>,
    pub is_observing: bool,
    pub two_titles: Vec<String>,
    pub shared_command: Option<String>,
}

fn read_views(listed: &Value) -> Vec<Value> {
    listed["approvals"].as_array().cloned().unwrap_or_default()
}

pub fn list_approval_views(fleet: &Fleet) -> Result<Vec<Value>, String> {
    let listed = fleet.run(&json!({ "command": "list_approvals" }))?;
    Ok(read_views(&listed))
}

pub fn find_waiting_approval(
    listed: &Value,
    run_id: &str,
) -> Result<Option<String>, String> {
    for view in read_views(listed) {
        let approval = &view["approval"];
        if approval["run_id"] == run_id && view["is_waiting"] == true {
            return read_text(approval, "/id").map(Some);
        }
    }
    Ok(None)
}

pub fn ask_to_push(
    agents: &mut TaskAgents,
    title: &str,
    branch: &str,
) -> Result<String, String> {
    let agent = agents.agent(title)?;
    let request = json!({
        "command": "create_approval",
        "run_id": agent.run_id,
        "action": {
            "kind": "push_commits",
            "repository": LOCAL_REPOSITORY_ADDRESS,
            "branch": branch,
            "commits": [PUSHED_COMMIT],
        },
    });
    let approval = agents
        .fleet()?
        .run_on_machine(&agent.runner_name, &request)?;
    read_text(&approval, "/id")
}

fn name_target_folder(command: &str) -> Result<String, String> {
    let folder = command.split_whitespace().last();
    folder
        .map(str::to_owned)
        .ok_or_else(|| "the command names no folder".to_owned())
}

impl TaskAgents {
    pub fn wait_for_approval_of(
        &mut self,
        title: &str,
    ) -> Result<String, String> {
        let run_id = self.run_id(title)?;
        let fleet = self.fleet()?;
        wait_for(CLAIM_LIMIT, "the approval request", || {
            let listed = fleet.run(&json!({ "command": "list_approvals" }))?;
            find_waiting_approval(&listed, &run_id)
        })
    }
}

impl ApprovalsWorld {
    pub fn last_title(&self) -> Result<String, String> {
        self.last_title
            .clone()
            .ok_or_else(|| "no task is named".to_owned())
    }

    pub fn approval_id(&self) -> Result<String, String> {
        self.approval_id
            .clone()
            .ok_or_else(|| "no approval was asked for".to_owned())
    }

    pub fn save_task(
        &mut self,
        title: &str,
        approval_policy: &str,
    ) -> Result<(), String> {
        self.last_title = Some(title.to_owned());
        self.agents.save_task(title, &json!(approval_policy))
    }

    pub fn start_asking_agent(&mut self, title: &str) -> Result<(), String> {
        self.save_task(title, ASKING_POLICY)?;
        self.agents.start_agent(title)
    }

    pub fn run_command(
        &mut self,
        title: &str,
        command: &str,
    ) -> Result<(), String> {
        let folder = name_target_folder(command)?;
        let file_path = format!("{folder}/output.txt");
        self.agents.order(
            title,
            &json!({
                "order": "write_file",
                "path": file_path,
                "text": "built",
            }),
        )?;
        self.agents.order(
            title,
            &json!({ "order": "run_command", "command": command }),
        )
    }

    pub fn holds_target_folder(
        &self,
        title: &str,
        command: &str,
    ) -> Result<bool, String> {
        let folder = name_target_folder(command)?;
        let target = self.agents.agent(title)?.folder.join(folder);
        Ok(target.exists())
    }

    pub fn wait_until_command_ran(
        &mut self,
        title: &str,
        command: &str,
    ) -> Result<(), String> {
        let expected = json!({ "ran": command });
        self.agents.wait_until_heard(title, &expected)?;
        if self.holds_target_folder(title, command)? {
            return Err(format!("{command} did nothing"));
        }
        Ok(())
    }

    fn list_open_requests(&mut self) -> Result<BTreeSet<String>, String> {
        let title = self.last_title()?;
        let computer = self.agents.agent(&title)?.runner_name;
        let fleet = self.agents.fleet()?;
        let mut views = list_approval_views(fleet)?;
        let list = json!({ "command": "list_approvals" });
        views.extend(read_views(&fleet.run_on_machine(&computer, &list)?));

        let mut open_requests = BTreeSet::new();
        for view in views {
            if view["is_waiting"] == true {
                open_requests.insert(read_text(&view, "/approval/id")?);
            }
        }
        Ok(open_requests)
    }

    pub fn check_open_requests(
        &mut self,
        expected: &BTreeSet<String>,
    ) -> Result<(), String> {
        let open_requests = self.list_open_requests()?;
        if open_requests != *expected {
            return Err(format!("these requests are open: {open_requests:?}"));
        }
        Ok(())
    }

    pub fn wait_for_request_after(
        &mut self,
        earlier_approval_id: &str,
    ) -> Result<String, String> {
        wait_for(CLAIM_LIMIT, "the request of the next agent", || {
            let mut open_requests = self.list_open_requests()?;
            open_requests.remove(earlier_approval_id);
            Ok(open_requests.pop_first())
        })
    }

    pub fn approve_everywhere(
        &mut self,
        approval_id: &str,
    ) -> Result<(), String> {
        let title = self.last_title()?;
        let computer = self.agents.agent(&title)?.runner_name;
        let fleet = self.agents.fleet()?;
        let on_computer = decide_as_shown(
            |command| fleet.run_on_machine(&computer, command),
            approval_id,
            APPROVED,
        );
        let on_client = decide_as_shown(
            |command| fleet.run(command),
            approval_id,
            APPROVED,
        );
        self.decision_outcome = Some(on_computer.or(on_client));
        Ok(())
    }

    pub fn check_refused_as_too_late(
        &mut self,
        approval_id: &str,
    ) -> Result<(), String> {
        let outcome = self.decision_outcome.take().ok_or("nobody decided")?;
        let is_too_late = matches!(
            &outcome,
            Err(refusal) if refusal.contains(LATE_REFUSAL)
        );
        if !is_too_late {
            return Err(format!("the decision ended as {outcome:?}"));
        }

        let stored_state = self.agents.fleet()?.server.read_stored_state()?;
        let is_undecided = stored_state.approvals.values().any(|approval| {
            approval.id.0.to_string() == approval_id
                && approval.decision.is_none()
        });
        if !is_undecided {
            return Err("the approval was decided".to_owned());
        }
        Ok(())
    }

    pub fn list_asking_run_ids(&mut self) -> Result<Vec<String>, String> {
        std::thread::sleep(SETTLING_PAUSE);
        let stored_state = self.agents.fleet()?.server.read_stored_state()?;
        let mut run_ids = Vec::new();
        for approval in stored_state.approvals.values() {
            let run_id = approval.run_id.ok_or("an approval has no run")?;
            run_ids.push(run_id.0.to_string());
        }
        Ok(run_ids)
    }
}
