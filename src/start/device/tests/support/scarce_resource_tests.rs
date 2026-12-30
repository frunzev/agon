use std::collections::BTreeMap;
use std::error::Error;
use std::fs::File;
use std::io;
use std::net::{Ipv4Addr, SocketAddr};
use std::time::Duration;

use agon_modules::agents::EgressProxy;
use agon_shared::content::TerminalSize;
use agon_shared::processes::{
    CommandSpecification, InteractiveTerminal, SupervisorError,
    start_interactive_terminal, start_process,
};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpSocket, TcpStream};
use tokio::time::{sleep, timeout};

use crate::support::restricted_rerun::{is_restricted, rerun_restricted};
use crate::support::shell_support::shell_command;

const WAITING_OUTPUT_LIMIT: usize = 64;
pub(crate) type TestResult = Result<(), Box<dyn Error>>;
type StartOutcome = Result<(), SupervisorError>;

const SHELL: &str = "/bin/sh";
const LIMIT_OPEN_FILES: &str = "ulimit -n 64; exec \"$0\" \"$@\"";
const EMPTY_DEVICE: &str = "/dev/null";
const MOST_SPARE_HANDLES: usize = 24;
const MOST_OPEN_CLIENTS: usize = 6;
const ANSWER_LIMIT: Duration = Duration::from_secs(20);
const SHORTAGE_TIME: Duration = Duration::from_millis(200);
const REFUSED_REQUEST: &[u8] = b"CONNECT example.org:443 HTTP/1.1\r\n\r\n";
const REFUSED_STATUS: &str = "HTTP/1.1 403 ";
const TERMINAL_SIZE: TerminalSize = TerminalSize {
    columns: 80,
    rows: 24,
};

fn take_every_handle() -> Vec<File> {
    let mut handles = Vec::new();
    while let Ok(handle) = File::open(EMPTY_DEVICE) {
        handles.push(handle);
    }
    handles
}

fn start_with_spare_handles(
    spare_count: usize,
    start: fn(&CommandSpecification) -> StartOutcome,
) -> StartOutcome {
    let command = shell_command("exit 0", &[], BTreeMap::new(), None);
    let mut handles = take_every_handle();
    handles.truncate(handles.len().saturating_sub(spare_count));
    start(&command)
}

fn run_in_plain_terminal(command: &CommandSpecification) -> StartOutcome {
    let mut process = start_process(command)?;
    process.wait_for_exit()?;
    Ok(())
}

fn start_terminal(
    command: &CommandSpecification,
) -> Result<InteractiveTerminal, SupervisorError> {
    start_interactive_terminal(command, TERMINAL_SIZE, WAITING_OUTPUT_LIMIT)
}

fn run_in_interactive_terminal(
    command: &CommandSpecification,
) -> StartOutcome {
    let mut terminal = start_terminal(command)?;
    terminal.process.wait_for_exit()?;
    Ok(())
}

fn check_every_shortage(start: fn(&CommandSpecification) -> StartOutcome) {
    let without_handles = start_with_spare_handles(0, start);
    assert!(
        matches!(without_handles, Err(SupervisorError::OpenTerminal(_))),
        "{without_handles:?}"
    );

    for spare_count in 1..MOST_SPARE_HANDLES {
        let outcome = start_with_spare_handles(spare_count, start);
        let is_defined = matches!(
            outcome,
            Ok(())
                | Err(SupervisorError::OpenTerminal(_)
                    | SupervisorError::ReadOutput(_)
                    | SupervisorError::StartProcess { .. }
                    | SupervisorError::WatchProcess(_))
        );
        assert!(is_defined, "{spare_count} spare handles: {outcome:?}");
    }

    let with_enough = start_with_spare_handles(MOST_SPARE_HANDLES, start);
    assert!(with_enough.is_ok(), "{with_enough:?}");
}

async fn read_answer_after_shortage(
    open_client_count: usize,
) -> Result<String, io::Error> {
    let proxy = EgressProxy::start(&[]).await?;
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, proxy.port()));
    let mut open_clients = Vec::new();
    for _ in 0..open_client_count {
        open_clients.push(TcpStream::connect(address).await?);
    }
    let socket = TcpSocket::new_v4()?;
    let handles = take_every_handle();

    let _unserved_client = socket.connect(address).await;
    sleep(SHORTAGE_TIME).await;
    drop(handles);

    let mut client = TcpStream::connect(address).await?;
    client.write_all(REFUSED_REQUEST).await?;
    let mut answer = String::new();
    client.read_to_string(&mut answer).await?;
    Ok(answer)
}

fn check_every_shortage_passes() -> TestResult {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    for open_client_count in 0..MOST_OPEN_CLIENTS {
        let answer = runtime.block_on(async {
            let answering = read_answer_after_shortage(open_client_count);
            timeout(ANSWER_LIMIT, answering).await
        })??;
        assert!(answer.starts_with(REFUSED_STATUS), "{answer}");
    }
    Ok(())
}

#[test]
fn test_egress_proxy_property_serves_again_after_a_handle_shortage()
-> TestResult {
    if is_restricted() {
        return check_every_shortage_passes();
    }
    rerun_restricted(
        SHELL,
        &["-c", LIMIT_OPEN_FILES],
        "support::scarce_resource_tests::\
         test_egress_proxy_property_serves_again_after_a_handle_shortage",
    )
}

#[test]
fn test_start_process_property_too_few_handles_give_a_defined_error()
-> TestResult {
    if is_restricted() {
        check_every_shortage(run_in_plain_terminal);
        return Ok(());
    }
    rerun_restricted(
        SHELL,
        &["-c", LIMIT_OPEN_FILES],
        "support::scarce_resource_tests::\
         test_start_process_property_too_few_handles_give_a_defined_error",
    )
}

#[test]
fn test_start_interactive_terminal_property_too_few_handles_are_an_error()
-> TestResult {
    if is_restricted() {
        check_every_shortage(run_in_interactive_terminal);
        return Ok(());
    }
    rerun_restricted(
        SHELL,
        &["-c", LIMIT_OPEN_FILES],
        "support::scarce_resource_tests::\
         test_start_interactive_terminal_property_too_few_handles_are_an_error",
    )
}

#[cfg(target_os = "macos")]
mod denied_power_control {
    use agon_modules::tasks::{RunActivity, SleepPrevention};

    use crate::support::restricted_rerun::{
        denied_power_control, is_restricted,
    };
    use crate::support::scarce_resource_tests::TestResult;

    #[test]
    fn test_prevent_sleep_property_a_run_starts_even_if_the_mac_may_sleep()
    -> TestResult {
        if !is_restricted() {
            return denied_power_control::rerun_without_power_control(
                "support::scarce_resource_tests::denied_power_control::\
                 test_prevent_sleep_property_\
                 a_run_starts_even_if_the_mac_may_sleep",
            );
        }
        let mut activity = RunActivity::new(1);

        activity.start_run();

        assert_eq!(activity.slots().busy_slots(), 1);
        let prevention = activity.sleep_prevention();
        assert!(
            matches!(prevention, SleepPrevention::Unavailable(_)),
            "{prevention:?}"
        );
        Ok(())
    }
}

#[cfg(target_os = "macos")]
mod denied_terminal_resizing {
    use std::collections::BTreeMap;

    use agon_shared::content::TerminalSize;
    use agon_shared::processes::{ProcessExit, SupervisorError};
    use proptest::prelude::*;

    use crate::support::restricted_rerun::denied_power_control::SANDBOX_PROGRAM;
    use crate::support::restricted_rerun::{is_restricted, rerun_restricted};
    use crate::support::scarce_resource_tests::{TestResult, start_terminal};
    use crate::support::shell_support::shell_command;

    const RESIZE_CASES: u32 = 6;
    const DENY_TERMINAL_RESIZING: &str = "(version 1)(allow default)\
        (deny file-ioctl (ioctl-command TIOCSWINSZ))";

    fn check_refused_sizes() {
        let configuration = ProptestConfig::with_cases(RESIZE_CASES);
        proptest!(configuration, |(columns in 1_u16.., rows in 1_u16..)| {
            let command = shell_command("exit 0", &[], BTreeMap::new(), None);
            let mut terminal = start_terminal(&command)?;

            let resizing =
                terminal.resizer.resize(TerminalSize { columns, rows });
            let exit = terminal.process.wait_for_exit()?;

            let is_reported =
                matches!(resizing, Err(SupervisorError::ResizeTerminal(_)));
            prop_assert!(is_reported, "{:?}", resizing);
            prop_assert_eq!(exit, ProcessExit::Succeeded);
        });
    }

    #[test]
    fn test_resize_property_a_refused_size_is_reported() -> TestResult {
        if !is_restricted() {
            return rerun_restricted(
                SANDBOX_PROGRAM,
                &["-p", DENY_TERMINAL_RESIZING],
                "support::scarce_resource_tests::denied_terminal_resizing::\
                 test_resize_property_a_refused_size_is_reported",
            );
        }
        check_refused_sizes();
        Ok(())
    }
}
