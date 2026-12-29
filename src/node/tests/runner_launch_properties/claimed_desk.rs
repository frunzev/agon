use orchestration_api::work::RunAssignment;
use orchestration_core::identifiers::RunId;
use orchestration_node::runner_bridge::NodeRunnerServer;

use crate::runner_launch_properties::server_desk::{ServerDesk, server_desk};

#[derive(Debug)]
pub struct ClaimedDesk {
    pub desk: &'static ServerDesk,
    pub runner: NodeRunnerServer,
    pub assignment: RunAssignment,
}

#[derive(Debug)]
pub struct RivalDesk {
    pub desk: &'static ServerDesk,
    pub claiming: NodeRunnerServer,
    pub stranger: NodeRunnerServer,
    pub run_id: RunId,
}

pub fn open_desk_with_runner()
-> Result<(&'static ServerDesk, NodeRunnerServer), String> {
    let desk = server_desk()?;
    let runner = desk.open_runner()?;
    Ok((desk, runner))
}

pub fn open_claimed_desk(details: &str) -> Result<ClaimedDesk, String> {
    let (desk, runner) = open_desk_with_runner()?;
    let assignment = desk.claim_fresh_run(&runner, details)?;
    Ok(ClaimedDesk {
        desk,
        runner,
        assignment,
    })
}

pub fn open_rival_desk(details: &str) -> Result<RivalDesk, String> {
    let (desk, claiming) = open_desk_with_runner()?;
    let stranger = desk.open_runner()?;
    let assignment = desk.claim_fresh_run(&claiming, details)?;
    Ok(RivalDesk {
        desk,
        claiming,
        stranger,
        run_id: assignment.run.id,
    })
}

pub fn claim_fresh_runs(
    desk: &ServerDesk,
    runner: &NodeRunnerServer,
    texts: &[String],
) -> Result<Vec<RunId>, String> {
    let mut run_ids = Vec::new();
    for text in texts {
        let assignment = desk.claim_fresh_run(runner, text)?;
        run_ids.push(assignment.run.id);
    }
    Ok(run_ids)
}
