use std::io;
use std::net::Ipv4Addr;
use std::sync::PoisonError;
use std::time::Duration;

use agon_modules::agents::EgressProxy;
use proptest::prelude::*;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::time::sleep;
use tokio::try_join;

use crate::run_agent::device::process_and_cover_properties::egress_proxy_support::{
    ENCRYPTED_WEB_PORT, LOCAL_SITE, LOCAL_SITE_PORT, PROXY_CASES, ask_proxy,
    run_within_limit, write_request,
};

const TUNNEL_OPENED: &str = "HTTP/1.1 200 Connection Established\r\n\r\n";

const TAKEN_PORT_PAUSE: Duration = Duration::from_millis(20);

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
