use std::io::{self, ErrorKind};
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use tokio::process::Command;
use tokio::time::timeout;

use crate::keep_awake_command::{OperatingSystem, THIS_SYSTEM};

const MAC_PROGRAM: &str = "open";
const NAMED_APP_OPTION: &str = "-b";
const MAC_BROWSERS: [&str; 2] = ["com.google.Chrome", "com.apple.Safari"];
const LINUX_PROGRAM: &str = "xdg-open";
const WINDOWS_PROGRAM: &str = "rundll32.exe";
const WINDOWS_HANDLER: &str = "url.dll,FileProtocolHandler";
const LONGEST_START: Duration = Duration::from_secs(5);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageOpening {
    pub program: &'static str,
    pub options: Vec<&'static str>,
}

#[must_use]
pub fn list_page_openings(system: OperatingSystem) -> Vec<PageOpening> {
    match system {
        OperatingSystem::MacOs => MAC_BROWSERS
            .map(|browser| PageOpening {
                program: MAC_PROGRAM,
                options: vec![NAMED_APP_OPTION, browser],
            })
            .to_vec(),
        OperatingSystem::Linux => vec![PageOpening {
            program: LINUX_PROGRAM,
            options: Vec::new(),
        }],
        OperatingSystem::Windows => vec![PageOpening {
            program: WINDOWS_PROGRAM,
            options: vec![WINDOWS_HANDLER],
        }],
    }
}

pub async fn open_in_browser(page: &Path) -> io::Result<()> {
    let mut outcome = Err(io::Error::from(ErrorKind::NotFound));
    for opening in list_page_openings(THIS_SYSTEM) {
        outcome = start_browser(&opening, page).await;
        if outcome.is_ok() {
            break;
        }
    }
    outcome
}

async fn start_browser(opening: &PageOpening, page: &Path) -> io::Result<()> {
    let mut command = Command::new(opening.program);
    command
        .args(&opening.options)
        .arg(page)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(unix)]
    command.process_group(0);
    let mut browser = command.spawn()?;
    let Ok(ending) = timeout(LONGEST_START, browser.wait()).await else {
        return Ok(());
    };
    let status = ending?;
    if status.success() {
        return Ok(());
    }
    let program = opening.program;
    Err(io::Error::other(format!("{program} ended with {status}")))
}
