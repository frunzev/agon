use std::io;
use std::net::Ipv4Addr;
use std::sync::PoisonError;
use std::time::Duration;

use agon_modules::agents::{EgressProxy, carry_until_quiet};
use proptest::collection::vec;
use proptest::prelude::*;
use tokio::io::{AsyncReadExt, AsyncWriteExt, duplex};
use tokio::net::TcpListener;
use tokio::runtime::Runtime;
use tokio::time::sleep;
use tokio::try_join;

use crate::run_agent::device::process_and_cover_properties::egress_proxy_support::{
    ENCRYPTED_WEB_PORT, LOCAL_SITE, LOCAL_SITE_PORT, PROXY_CASES, ask_proxy,
    run_within_limit, write_request,
};

const TUNNEL_OPENED: &str = "HTTP/1.1 200 Connection Established\r\n\r\n";

const TAKEN_PORT_PAUSE: Duration = Duration::from_millis(20);
const QUIET_LIMIT: Duration = Duration::from_millis(400);
const PAUSE_BETWEEN_WORDS: Duration = Duration::from_millis(150);
const WAITING_BYTES: usize = 64;

async fn open_site_once_the_port_is_free() -> io::Result<TcpListener> {
    let site_address = (Ipv4Addr::UNSPECIFIED, ENCRYPTED_WEB_PORT);
    loop {
        match TcpListener::bind(site_address).await {
            Err(problem) if problem.kind() == io::ErrorKind::AddrInUse => {
                sleep(TAKEN_PORT_PAUSE).await;
            }
            opened => return opened,
        }
    }
}

fn any_sent_text() -> impl Strategy<Value = String> {
    "[ -~é中\r\n]{0,3000}"
}

async fn answer_one_visitor(
    site: &TcpListener,
    reply: &str,
) -> Result<String, io::Error> {
    let (mut visitor, _address) = site.accept().await?;
    let mut message = String::new();
    visitor.read_to_string(&mut message).await?;
    visitor.write_all(reply.as_bytes()).await?;
    Ok(message)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(PROXY_CASES))]

    #[test]
    fn test_egress_proxy_property_an_allowed_site_hears_and_answers_unchanged(
        header_count in 0_usize..5,
        message in any_sent_text(),
        reply in any_sent_text(),
    ) {
        let _open_site = LOCAL_SITE_PORT
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let request = write_request(LOCAL_SITE, header_count) + &message;

        let (answer, heard_message) = run_within_limit(async {
            let site = open_site_once_the_port_is_free().await?;
            let proxy = EgressProxy::start(&[LOCAL_SITE.to_owned()]).await?;
            try_join!(
                ask_proxy(&proxy, request.as_bytes()),
                answer_one_visitor(&site, &reply),
            )
        })?;

        prop_assert_eq!(heard_message, message);
        prop_assert_eq!(answer, format!("{TUNNEL_OPENED}{reply}"));
    }
}

async fn talk_then_stay_quiet(
    words: &[String],
) -> io::Result<(Vec<String>, Option<io::ErrorKind>)> {
    let (mut client, client_end) = duplex(WAITING_BYTES);
    let (mut site, site_end) = duplex(WAITING_BYTES);
    let carrying = tokio::spawn(async move {
        carry_until_quiet(client_end, site_end, QUIET_LIMIT).await
    });
    let mut heard = Vec::new();
    for word in words {
        sleep(PAUSE_BETWEEN_WORDS).await;
        let mut read_by_site = vec![0; word.len()];
        try_join!(
            client.write_all(word.as_bytes()),
            site.read_exact(&mut read_by_site),
        )?;
        let mut read_by_client = vec![0; word.len()];
        try_join!(
            site.write_all(&read_by_site),
            client.read_exact(&mut read_by_client),
        )?;
        heard.push(String::from_utf8_lossy(&read_by_client).into_owned());
    }
    let ending = carrying.await?.err().map(|problem| problem.kind());
    Ok((heard, ending))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(PROXY_CASES))]

    #[test]
    fn test_carry_until_quiet_property_only_a_quiet_tunnel_is_closed(
        words in vec("[a-z]{1,200}", 0..6),
    ) {
        let talk = talk_then_stay_quiet(&words);

        let (heard, ending) = Runtime::new()?.block_on(talk)?;

        prop_assert_eq!(heard, words);
        prop_assert_eq!(ending, Some(io::ErrorKind::TimedOut));
    }
}
