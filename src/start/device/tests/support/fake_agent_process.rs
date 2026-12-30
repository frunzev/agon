use std::path::Path;

use serde_json::Value;

use crate::support::error_description::describe;
use crate::support::node_process::{NodeProcess, ProcessSetup};

const FAKE_AGENT_FOLDER: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/bin");
const RECORDS_VARIABLE: &str = "AGENT_RECORDS";
const SEARCH_PATH_VARIABLE: &str = "PATH";

pub fn start_process_with_fake_agent(
    configuration: &Value,
    records: &Path,
) -> Result<NodeProcess, String> {
    let inherited_path =
        std::env::var(SEARCH_PATH_VARIABLE).map_err(describe)?;
    let environment = [
        (
            SEARCH_PATH_VARIABLE,
            format!("{FAKE_AGENT_FOLDER}:{inherited_path}"),
        ),
        (RECORDS_VARIABLE, records.display().to_string()),
    ];
    NodeProcess::start(&ProcessSetup {
        configuration,
        environment: &environment,
    })
}
