use std::time::Duration;

use orchestration_hub::process_supervisor::RunningProcess;
use tokio::time::timeout;

pub const OUTPUT_TIMEOUT: Duration = Duration::from_secs(10);

pub async fn read_all_lines(process: &mut RunningProcess) -> Vec<String> {
    let mut lines = Vec::new();
    while let Ok(Some(line)) =
        timeout(OUTPUT_TIMEOUT, process.output_lines.recv()).await
    {
        lines.push(line);
    }
    lines
}
