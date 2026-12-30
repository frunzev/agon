use std::fs::OpenOptions;
use std::io::Write;
use std::time::Duration;

use tokio::time::sleep;

use crate::support::runner::fake_agent::AgentFolders;
use crate::support::runner::support::TestResult;

pub const HOLD_AGENT: &str = "please-gather-2";
pub const GATHERED_FILE: &str = "gathered.txt";

const HOLD_POLL: Duration = Duration::from_millis(10);

pub async fn act_while_held<Seen>(
    folders: &AgentFolders,
    action: impl Future<Output = TestResult<Seen>>,
) -> TestResult<Seen> {
    let gathered_path = folders.records.join(GATHERED_FILE);
    while !gathered_path.exists() {
        sleep(HOLD_POLL).await;
    }
    let seen = action.await?;

    let mut gathered = OpenOptions::new().append(true).open(gathered_path)?;
    writeln!(gathered, "released")?;
    Ok(seen)
}
