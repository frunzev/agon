use std::io;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use proptest::prelude::*;
use quinn::{
    ClientConfig, Connection, Endpoint, RecvStream, SendStream, ServerConfig,
    TransportConfig, VarInt,
};
use tokio::runtime::Runtime;
use tokio::task::spawn_blocking;
use tokio::time::timeout;

use crate::link::any_secret::any_secret;
use crate::link::link_encryption_properties::link_lab::{
    LAB_PROTOCOL, SHOWN_NAME, build_runtime, open_caller, open_host,
};
use crate::link::link_encryption_properties::narrow_link_properties::configure_both;

const MEMORY_CASES: u32 = 4;
const UNSENT_LIMIT: usize = 1024 * 1024;
const LONGEST_PIECE: usize = 256 * 1024;
const QUIET_TIME: Duration = Duration::from_millis(300);
const CALLING: &[u8] = b"send me everything";

struct SleepingCaller {
    _runtime: Runtime,
    _laptop: Endpoint,
    _link: Connection,
    _stream: (SendStream, RecvStream),
}

fn grant_endless_credit(dialing: &mut ClientConfig) {
    let mut transport = TransportConfig::default();
    transport
        .receive_window(VarInt::MAX)
        .stream_receive_window(VarInt::MAX);
    dialing.transport_config(Arc::new(transport));
}

fn call_and_fall_asleep(
    dialing: ClientConfig,
    home_place: SocketAddr,
) -> io::Result<SleepingCaller> {
    let runtime = build_runtime()?;
    let (laptop, link, stream) = runtime.block_on(async {
        let laptop = open_caller()?;
        let connecting = laptop
            .connect_with(dialing, home_place, SHOWN_NAME)
            .map_err(io::Error::other)?;
        let link = connecting.await?;
        let (mut sender, mut receiver) = link.open_bi().await?;
        sender.write_all(CALLING).await?;
        let mut answer = [0; CALLING.len()];
        receiver
            .read_exact(&mut answer)
            .await
            .map_err(io::Error::other)?;
        Ok::<_, io::Error>((laptop, link, (sender, receiver)))
    })?;
    Ok(SleepingCaller {
        _runtime: runtime,
        _laptop: laptop,
        _link: link,
        _stream: stream,
    })
}

async fn write_to_a_sleeping_caller(
    dialing: ClientConfig,
    accepting: ServerConfig,
    piece: &[u8],
) -> io::Result<usize> {
    let home = open_host(accepting)?;
    let home_place = home.local_addr()?;
    let calling =
        spawn_blocking(move || call_and_fall_asleep(dialing, home_place));
    let incoming = home.accept().await.ok_or(io::ErrorKind::NotConnected)?;
    let link = incoming.await?;
    let (mut sender, _receiver) = link.accept_bi().await?;
    sender.write_all(CALLING).await?;
    let caller = calling.await??;

    let mut written_count = 0;
    while let Ok(written) = timeout(QUIET_TIME, sender.write(piece)).await {
        written_count += written?;
    }
    spawn_blocking(move || drop(caller)).await?;
    Ok(written_count)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(MEMORY_CASES))]

    #[test]
    fn test_configure_accepting_property_unsent_words_take_little_memory(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
        piece_length in 1024..LONGEST_PIECE,
    ) {
        let (mut dialing, accepting) =
            configure_both(&laptop_secret, &home_secret, LAB_PROTOCOL)?;
        grant_endless_credit(&mut dialing);

        let written_count =
            build_runtime()?.block_on(write_to_a_sleeping_caller(
                dialing,
                accepting,
                &vec![7; piece_length],
            ))?;

        prop_assert!(written_count > 0);
        prop_assert!(written_count <= UNSENT_LIMIT, "{}", written_count);
    }
}
