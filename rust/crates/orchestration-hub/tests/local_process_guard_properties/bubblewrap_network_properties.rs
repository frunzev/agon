use std::io;
use std::net::{Ipv4Addr, TcpListener};
use std::time::Duration;

use orchestration_hub::command_specification::CommandSpecification;
use orchestration_hub::egress_proxy::EgressProxy;
use orchestration_hub::local_process_guard::guard_local_process;
use orchestration_hub::program_questions::{ProgramAnswer, ask_program};
use proptest::prelude::*;
use tokio::runtime::Runtime;

use super::guarded_folders::{command_of, prepare_folders, to_case_error};

const NETWORK_CASES: u32 = 4;
const ANSWER_LIMIT: Duration = Duration::from_secs(30);
const REFUSAL: &str = "HTTP/1.1 403 Forbidden";

fn run_behind_proxy(
    script: &str,
    argument: &str,
) -> Result<ProgramAnswer, TestCaseError> {
    let runtime = Runtime::new()?;
    let proxy = runtime.block_on(EgressProxy::start(&[]))?;
    let mut folders = prepare_folders("home", 0)?;
    folders.guard.proxy_port = proxy.port();
    folders.guard.proxy_socket = proxy.socket();
    let arguments = ["-c", script, "sh", argument].map(str::to_owned);
    let command: CommandSpecification = command_of("/bin/sh", &arguments);
    let guarded =
        guard_local_process(&command, &folders.mounts, &folders.guard)?;
    let answer = ask_program(&guarded, ANSWER_LIMIT)?;
    answer.ok_or_else(|| to_case_error("the program hangs"))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(NETWORK_CASES))]

    #[test]
    fn test_guard_with_bubblewrap_property_the_proxy_judges_every_host(
        host in "[a-z]{1,12}[.]example",
    ) {
        let asking = "proxy=${HTTPS_PROXY#http://}; \
            printf 'CONNECT %s:443 HTTP/1.1\\r\\n\\r\\n' \"$1\" \
            | socat - \"TCP:$proxy\"";

        let answer = run_behind_proxy(asking, &host)?;

        prop_assert!(answer.printed_text.starts_with(REFUSAL), "{answer:?}");
    }

    #[test]
    fn test_guard_with_bubblewrap_property_no_other_port_is_reached(
        _case in any::<u8>(),
    ) {
        let outside = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
        outside.set_nonblocking(true)?;
        let address = outside.local_addr()?.to_string();

        let calling = "socat -u /dev/null \"TCP:$1\"";
        let answer = run_behind_proxy(calling, &address)?;

        prop_assert!(!answer.has_succeeded);
        let visit = outside.accept().map_err(|problem| problem.kind());
        prop_assert_eq!(visit.err(), Some(io::ErrorKind::WouldBlock));
    }
}
