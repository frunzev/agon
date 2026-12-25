use std::future::Future;
use std::io;
use std::net::Ipv4Addr;
use std::time::Duration;

use orchestration_hub::egress_proxy::{EgressProxy, find_allowed_host};
use proptest::collection::vec;
use proptest::prelude::*;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::{sleep, timeout};

const PROXY_CASES: u32 = 12;
const TIME_LIMIT: Duration = Duration::from_secs(20);
const RETRY_PAUSE: Duration = Duration::from_millis(5);
const LOCAL_SITE: &str = "127.0.0.1";
const ENCRYPTED_WEB_PORT: u16 = 443;
const LONGEST_HEAD: usize = 16 * 1024;
const REFUSED_STATUS: &str = "HTTP/1.1 403 ";
const UNREACHABLE_STATUS: &str = "HTTP/1.1 502 ";

fn any_host() -> impl Strategy<Value = String> {
    "[a-z0-9]{1,10}(\\.[a-z0-9]{1,10}){1,2}"
}

fn run_within_limit<Output>(
    work: impl Future<Output = Result<Output, io::Error>>,
) -> Result<Output, TestCaseError> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|problem| describe_failure(&problem))?;
    let finished = runtime.block_on(async { timeout(TIME_LIMIT, work).await });
    finished
        .map_err(|_| TestCaseError::fail("the proxy did not answer"))?
        .map_err(|problem| describe_failure(&problem))
}

fn describe_failure(problem: &io::Error) -> TestCaseError {
    TestCaseError::fail(problem.to_string())
}

async fn collect_answer(mut client: TcpStream) -> String {
    let mut answer = Vec::new();
    let mut buffer = [0; 1024];
    while let Ok(length @ 1..) = client.read(&mut buffer).await {
        answer.extend_from_slice(&buffer[..length]);
    }
    String::from_utf8_lossy(&answer).into_owned()
}

async fn ask_proxy(
    proxy: &EgressProxy,
    request: &[u8],
) -> Result<String, io::Error> {
    let address = (Ipv4Addr::LOCALHOST, proxy.port());
    let mut client = TcpStream::connect(address).await?;
    client.write_all(request).await?;
    client.shutdown().await?;
    Ok(collect_answer(client).await)
}

fn write_request(host: &str, header_count: usize) -> String {
    let headers = "Proxy-Header: value\r\n".repeat(header_count);
    format!("CONNECT {host}:443 HTTP/1.1\r\n{headers}\r\n")
}

proptest! {
    #[test]
    fn test_find_allowed_host_property_listed_hosts_open_in_any_case(
        hosts in vec(any_host(), 1..5),
        choice in any::<prop::sample::Index>(),
        ending in "( HTTP/1\\.[01])?(\r\n)?",
    ) {
        let host = choice.get(&hosts).to_uppercase();
        let request_line = format!("CONNECT {host}:443{ending}");

        let found = find_allowed_host(&request_line, &hosts);

        prop_assert_eq!(found, Some(host));
    }

    #[test]
    fn test_find_allowed_host_property_anything_else_stays_closed(
        host in any_host(),
        other_host in any_host(),
        method in "[A-Z]{3,7}",
        port in any::<u16>(),
    ) {
        prop_assume!(host != other_host);
        prop_assume!(method != "CONNECT");
        prop_assume!(port != ENCRYPTED_WEB_PORT);
        let refused_lines = [
            format!("CONNECT {other_host}:443 HTTP/1.1"),
            format!("CONNECT sub.{host}:443 HTTP/1.1"),
            format!("CONNECT {host}.{other_host}:443 HTTP/1.1"),
            format!("CONNECT {host}:{port} HTTP/1.1"),
            format!("CONNECT {host}"),
            format!("{method} {host}:443 HTTP/1.1"),
            "CONNECT".to_owned(),
            String::new(),
        ];

        let hosts = [host];
        for refused_line in refused_lines {
            prop_assert_eq!(find_allowed_host(&refused_line, &hosts), None);
        }
    }

    #[test]
    fn test_find_allowed_host_property_never_leaves_the_list(
        request_line in any::<String>(),
        hosts in vec(any_host(), 0..4),
    ) {
        if let Some(found) = find_allowed_host(&request_line, &hosts) {
            prop_assert!(hosts.contains(&found.to_lowercase()));
        }
        prop_assert_eq!(find_allowed_host(&request_line, &[]), None);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(PROXY_CASES))]

    #[test]
    fn test_egress_proxy_property_every_other_host_is_refused(
        allowed_hosts in vec(any_host(), 0..3),
        host in any_host(),
        header_count in 0_usize..5,
        request_count in 1_usize..4,
    ) {
        prop_assume!(!allowed_hosts.contains(&host));
        let request = write_request(&host, header_count);

        let answers = run_within_limit(async {
            let proxy = EgressProxy::start(&allowed_hosts).await?;
            let mut answers = Vec::new();
            for _ in 0..request_count {
                answers.push(ask_proxy(&proxy, request.as_bytes()).await?);
            }
            Ok(answers)
        })?;

        prop_assert_eq!(answers.len(), request_count);
        for answer in answers {
            prop_assert!(answer.starts_with(REFUSED_STATUS), "{}", answer);
        }
    }

    #[test]
    fn test_egress_proxy_property_a_closed_site_is_reported(
        header_count in 0_usize..5,
    ) {
        let request = write_request(LOCAL_SITE, header_count);

        let (site, answer) = run_within_limit(async {
            let site =
                TcpStream::connect((LOCAL_SITE, ENCRYPTED_WEB_PORT)).await;
            let allowed_hosts = [LOCAL_SITE.to_owned()];
            let proxy = EgressProxy::start(&allowed_hosts).await?;
            let answer = ask_proxy(&proxy, request.as_bytes()).await?;
            Ok((site, answer))
        })?;

        prop_assume!(site.is_err());
        prop_assert!(answer.starts_with(UNREACHABLE_STATUS), "{}", answer);
    }

    #[test]
    fn test_egress_proxy_property_unfinished_requests_get_no_answer(
        host in any_host(),
        invalid_byte in 0x80_u8..=0xff,
        head_length in 0_usize..200,
    ) {
        let mut unreadable = vec![invalid_byte; 3];
        unreadable.extend_from_slice(b"\r\n\r\n");
        let unfinished = format!("CONNECT {host}:443 HTTP/1.1\r\n");
        let requests = [
            unreadable,
            unfinished.into_bytes(),
            vec![b'a'; head_length],
        ];

        let answers = run_within_limit(async {
            let proxy = EgressProxy::start(&[host]).await?;
            let mut answers = Vec::new();
            for request in &requests {
                answers.push(ask_proxy(&proxy, request).await?);
            }
            Ok(answers)
        })?;

        prop_assert_eq!(answers, vec![String::new(); requests.len()]);
    }

    #[test]
    fn test_egress_proxy_property_endless_heads_are_cut_off(
        extra_length in 1_usize..2000,
        host in any_host(),
    ) {
        let filler = "a".repeat(LONGEST_HEAD + extra_length);
        let request =
            format!("CONNECT {host}:443 HTTP/1.1\r\nLong: {filler}");

        let answer = run_within_limit(async {
            let proxy = EgressProxy::start(&[host]).await?;
            let address = (Ipv4Addr::LOCALHOST, proxy.port());
            let mut client = TcpStream::connect(address).await?;
            client.write_all(request.as_bytes()).await?;
            Ok(collect_answer(client).await)
        })?;

        prop_assert_eq!(answer, String::new());
    }

    #[test]
    fn test_egress_proxy_property_a_dropped_proxy_stops_listening(
        allowed_hosts in vec(any_host(), 0..3),
    ) {
        let is_closed = run_within_limit(async {
            let proxy = EgressProxy::start(&allowed_hosts).await?;
            let address = (Ipv4Addr::LOCALHOST, proxy.port());
            drop(TcpStream::connect(address).await?);
            drop(proxy);
            while TcpStream::connect(address).await.is_ok() {
                sleep(RETRY_PAUSE).await;
            }
            Ok(true)
        })?;

        prop_assert!(is_closed);
    }
}
