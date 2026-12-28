use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::sync::Arc;
use std::time::Duration;

use orchestration_node::link_point::LinkPoint;
use orchestration_node::node_error::NodeError;
use orchestration_node::server_address::ServerAddress;
use orchestration_node::server_client::{PeerDialer, ServerClient};
use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::front_door::FrontDoor;
use orchestration_p2p::network::Network;
use orchestration_p2p::surroundings::{NetworkReach, Surroundings};
use proptest::prelude::*;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::time::timeout;

use crate::link_properties::link_runtime::build_runtime;
use crate::support::peer_samples::any_secret;
use crate::support::property_failure::fail;

const REFUSAL_LIMIT: Duration = Duration::from_millis(200);
const OWN_IP: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);
const HOME_NETWORK: Network = Network {
    own_ip: IpAddr::V4(Ipv4Addr::new(192, 0, 2, 3)),
    prefix_length: 25,
};
const FAR_NETWORKS: [[u8; 3]; 2] = [[198, 51, 100], [203, 0, 113]];
const REQUEST_ROOM: usize = 4096;

fn open_dialer(
    secret: &EndpointSecret,
    reach: NetworkReach,
) -> Result<Arc<PeerDialer>, NodeError> {
    let surroundings = Surroundings {
        networks: vec![HOME_NETWORK],
        reach,
    };
    let front_door = FrontDoor::open(OWN_IP, &[], surroundings)?;
    let link_point = Arc::new(LinkPoint::open(&front_door, secret)?);
    let dialer = PeerDialer::default();
    dialer.call_from(&link_point);
    Ok(Arc::new(dialer))
}

fn any_far_host() -> impl Strategy<Value = String> {
    prop_oneof![
        (prop::sample::select(FAR_NETWORKS.to_vec()), any::<u8>()).prop_map(
            |([first, second, third], fourth)| {
                Ipv4Addr::new(first, second, third, fourth).to_string()
            },
        ),
        any::<[u16; 6]>().prop_map(|words| {
            let [third, fourth, fifth, sixth, seventh, eighth] = words;
            let ip = Ipv6Addr::new(
                0x2001, 0xdb8, third, fourth, fifth, sixth, seventh, eighth,
            );
            format!("[{ip}]")
        }),
        (128..=255_u8).prop_map(|fourth| format!("192.0.2.{fourth}")),
        "[a-z]{1,12}\\.invalid",
    ]
}

async fn answer_one_request(listener: TcpListener) -> std::io::Result<()> {
    let (mut stream, _) = listener.accept().await?;
    let mut request = [0; REQUEST_ROOM];
    let _length = stream.read(&mut request).await?;
    let answer = "HTTP/1.1 200 OK\r\ncontent-length: 0\r\n\r\n";
    stream.write_all(answer.as_bytes()).await
}

async fn check_while_answering(
    listener: TcpListener,
    client: &ServerClient,
) -> Result<(), NodeError> {
    let (_, checked) =
        tokio::join!(answer_one_request(listener), client.check_health());
    checked
}

async fn point_to(
    listener: TcpListener,
    target: String,
) -> std::io::Result<()> {
    let (mut stream, _) = listener.accept().await?;
    let mut request = [0; REQUEST_ROOM];
    let _length = stream.read(&mut request).await?;
    let answer = format!(
        "HTTP/1.1 307 Moved\r\n\
         location: {target}\r\n\
         content-length: 0\r\n\r\n",
    );
    stream.write_all(answer.as_bytes()).await
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    #[test]
    fn test_check_health_property_a_far_web_server_is_never_asked(
        secret in any_secret(),
        far_host in any_far_host(),
        port in 1..u16::MAX,
        has_link in any::<bool>(),
    ) {
        let address = format!("https://{far_host}:{port}");
        let address = ServerAddress::parse(&address).map_err(fail)?;

        let checked = build_runtime()?.block_on(async {
            let dialer = if has_link {
                open_dialer(&secret, NetworkReach::SameNetworkOnly)?
            } else {
                Arc::new(PeerDialer::default())
            };
            let client = ServerClient::connect(&address, &dialer)?;
            let checking = client.check_health();
            Ok::<_, NodeError>(timeout(REFUSAL_LIMIT, checking).await)
        }).map_err(fail)?;

        let is_refused =
            matches!(checked, Ok(Err(NodeError::OutsideOwnNetwork)));
        prop_assert!(is_refused, "{:?}", checked);
    }

    #[test]
    fn test_check_health_property_this_computer_always_answers(
        secret in any_secret(),
        is_limited in any::<bool>(),
        is_named in any::<bool>(),
    ) {
        let reach = if is_limited {
            NetworkReach::SameNetworkOnly
        } else {
            NetworkReach::AnyNetwork
        };
        let host = if is_named { "localhost" } else { "127.0.0.1" };

        let checked = build_runtime()?.block_on(async {
            let listener = TcpListener::bind((OWN_IP, 0)).await?;
            let port = listener.local_addr()?.port();
            let address =
                ServerAddress::parse(&format!("http://{host}:{port}"))?;
            let dialer = open_dialer(&secret, reach)?;
            let client = ServerClient::connect(&address, &dialer)?;
            check_while_answering(listener, &client).await
        });

        prop_assert!(checked.is_ok(), "{:?}", checked);
    }

    #[test]
    fn test_check_health_property_no_server_sends_a_request_elsewhere(
        secret in any_secret(),
        is_limited in any::<bool>(),
    ) {
        let reach = if is_limited {
            NetworkReach::SameNetworkOnly
        } else {
            NetworkReach::AnyNetwork
        };

        let has_followed = build_runtime()?.block_on(async {
            let first = TcpListener::bind((OWN_IP, 0)).await?;
            let second = TcpListener::bind((OWN_IP, 0)).await?;
            let port = first.local_addr()?.port();
            let target = format!("http://{}/health", second.local_addr()?);
            let address =
                ServerAddress::parse(&format!("http://127.0.0.1:{port}"))?;
            let dialer = open_dialer(&secret, reach)?;
            let client = ServerClient::connect(&address, &dialer)?;
            let (_, _refused) = tokio::join!(
                point_to(first, target),
                timeout(REFUSAL_LIMIT, client.check_health()),
            );
            let following = timeout(REFUSAL_LIMIT, second.accept()).await;
            Ok::<_, NodeError>(following.is_ok())
        }).map_err(fail)?;

        prop_assert!(!has_followed);
    }

    #[test]
    fn test_check_health_property_a_far_server_blocks_no_near_one(
        secret in any_secret(),
        far_hosts in prop::collection::vec(any_far_host(), 1..4),
    ) {
        let checked = build_runtime()?.block_on(async {
            let listener = TcpListener::bind((OWN_IP, 0)).await?;
            let port = listener.local_addr()?.port();
            let mut addresses = Vec::new();
            for far_host in &far_hosts {
                let far_address = format!("https://{far_host}");
                addresses.push(ServerAddress::parse(&far_address)?);
            }
            let near_address = format!("http://127.0.0.1:{port}");
            addresses.push(ServerAddress::parse(&near_address)?);
            let dialer =
                open_dialer(&secret, NetworkReach::SameNetworkOnly)?;
            let client = ServerClient::connect_in_order(
                &addresses[0],
                &addresses,
                &dialer,
            )?;
            check_while_answering(listener, &client).await
        });

        prop_assert!(checked.is_ok(), "{:?}", checked);
    }
}
