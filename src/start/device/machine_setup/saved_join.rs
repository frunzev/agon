use agon_modules::devices::PairingCode;
use serde_json::{Value, json};

use super::setup_joining::{
    MachineSetupProblem, ask_join_status, is_approved, is_waiting, run_command,
};
use crate::node_runtime::NodeRuntime;

#[derive(Debug)]
pub(super) enum SavedJoin {
    Approved(Value),
    WaitsForThisCode,
    NotUsable,
}

pub(super) fn find_saved_join(
    node_runtime: &NodeRuntime,
    code: &str,
) -> Result<SavedJoin, MachineSetupProblem> {
    let status = run_command(node_runtime, &json!({ "command": "status" }))?;
    let Some(saved_code) = status["pending_join"]["display_code"].as_str()
    else {
        return Ok(SavedJoin::NotUsable);
    };
    match ask_join_status(node_runtime) {
        Ok(joined) if is_approved(&joined) => Ok(SavedJoin::Approved(joined)),
        Ok(joined)
            if is_waiting(&joined) && is_same_code(saved_code, code) =>
        {
            Ok(SavedJoin::WaitsForThisCode)
        }
        Err(MachineSetupProblem::SilentServer(_))
            if is_same_code(saved_code, code) =>
        {
            Ok(SavedJoin::WaitsForThisCode)
        }
        _ => Ok(SavedJoin::NotUsable),
    }
}

fn is_same_code(saved_code: &str, code: &str) -> bool {
    match (PairingCode::parse(saved_code), PairingCode::parse(code)) {
        (Ok(saved), Ok(given)) => saved == given,
        _ => false,
    }
}
