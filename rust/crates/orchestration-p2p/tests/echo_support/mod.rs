use orchestration_p2p::peer_address::PeerAddress;
use orchestration_p2p::peer_error::PeerError;
use orchestration_p2p::service_endpoint::ServiceEndpoint;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

use crate::link_support::{
    SecretKeyBytes, local_configuration, localhost_address_of,
};

pub async fn echo_through(
    serving: &ServiceEndpoint,
    dialing_secret: SecretKeyBytes,
    protocol: &[u8],
    payload: &[u8],
) -> Result<Vec<u8>, PeerError> {
    let dialing =
        ServiceEndpoint::bind(local_configuration(dialing_secret), Vec::new())
            .await?;
    let serving_address = localhost_address_of(serving.peer_address());
    let (echoed, answer) = tokio::join!(
        echo_one_stream(serving),
        send_and_read_back(&dialing, &serving_address, protocol, payload)
    );
    dialing.close().await;
    echoed?;
    answer
}

async fn echo_one_stream(serving: &ServiceEndpoint) -> Result<(), PeerError> {
    let connection = serving.accept().await?;
    let mut stream = connection.accept_stream().await?;
    let mut received = Vec::new();
    stream
        .read_to_end(&mut received)
        .await
        .map_err(PeerError::Stream)?;
    stream
        .write_all(&received)
        .await
        .map_err(PeerError::Stream)?;
    stream.shutdown().await.map_err(PeerError::Stream)?;
    connection.closed().await;
    Ok(())
}

async fn send_and_read_back(
    dialing: &ServiceEndpoint,
    serving_address: &PeerAddress,
    protocol: &[u8],
    payload: &[u8],
) -> Result<Vec<u8>, PeerError> {
    let connection = dialing.connect(serving_address, protocol).await?;
    let mut stream = connection.open_stream().await?;
    stream.write_all(payload).await.map_err(PeerError::Stream)?;
    stream.shutdown().await.map_err(PeerError::Stream)?;
    let mut answer = Vec::new();
    stream
        .read_to_end(&mut answer)
        .await
        .map_err(PeerError::Stream)?;
    connection.close();
    Ok(answer)
}
