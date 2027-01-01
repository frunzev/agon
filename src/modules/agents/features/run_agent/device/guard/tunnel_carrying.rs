use std::io::{Error, ErrorKind};
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, split};
use tokio::sync::watch;
use tokio::time::timeout;

const CARRIED_AT_ONCE: usize = 16 * 1024;

pub async fn carry_until_quiet(
    client: impl AsyncRead + AsyncWrite + Unpin,
    site: impl AsyncRead + AsyncWrite + Unpin,
    quiet_limit: Duration,
) -> Result<(), Error> {
    let (from_client, to_client) = split(client);
    let (from_site, to_site) = split(site);
    let (movement, mut moved) = watch::channel(());
    let carrying = async {
        tokio::try_join!(
            carry_one_way(from_client, to_site, &movement),
            carry_one_way(from_site, to_client, &movement),
        )
    };
    let waiting_for_quiet =
        async { while timeout(quiet_limit, moved.changed()).await.is_ok() {} };
    tokio::select! {
        carried = carrying => carried.map(|_both_ways| ()),
        () = waiting_for_quiet => Err(ErrorKind::TimedOut.into()),
    }
}

async fn carry_one_way(
    mut source: impl AsyncRead + Unpin,
    mut target: impl AsyncWrite + Unpin,
    movement: &watch::Sender<()>,
) -> Result<(), Error> {
    let mut carried = vec![0; CARRIED_AT_ONCE];
    loop {
        let length = source.read(&mut carried).await?;
        if length == 0 {
            return target.shutdown().await;
        }
        target.write_all(&carried[..length]).await?;
        target.flush().await?;
        movement.send_replace(());
    }
}
