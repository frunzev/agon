use std::net::Ipv4Addr;

use orchestration_p2p::peer_endpoint::PeerEndpoint;
use orchestration_p2p::peer_error::PeerError;
use orchestration_p2p::record_board::RecordBoard;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};

use crate::endpoint_setup::{
    SecretKeyBytes, build_runtime, local_configuration,
};

const READER_SECRET: SecretKeyBytes = [31; 32];
const BODY_LENGTH_HEADER: &str = "content-length:";

#[derive(Clone, Debug)]
pub struct BoardAnswer {
    pub status: u16,
    pub body: Vec<u8>,
}

pub fn ask_answering_board<Found>(
    answer: &BoardAnswer,
    ask: impl AsyncFnOnce(&RecordBoard) -> Result<Found, PeerError>,
) -> Result<Found, PeerError> {
    with_loopback_listener(async |listener, board_address| {
        tokio::select! {
            outcome = ask_board(&board_address, ask) => outcome,
            problem = answer_every_request(&listener, answer) => {
                Err(PeerError::Stream(problem))
            }
        }
    })
}

pub fn ask_missing_board<Found>(
    ask: impl AsyncFnOnce(&RecordBoard) -> Result<Found, PeerError>,
) -> Result<Found, PeerError> {
    with_loopback_listener(async |listener, board_address| {
        drop(listener);
        ask_board(&board_address, ask).await
    })
}

fn with_loopback_listener<Found, UseListener>(
    use_listener: UseListener,
) -> Result<Found, PeerError>
where
    UseListener: AsyncFnOnce(TcpListener, String) -> Result<Found, PeerError>,
{
    let runtime = build_runtime().map_err(PeerError::Stream)?;
    runtime.block_on(async {
        let listener = listen_on_loopback().await?;
        let board_address = address_of(&listener)?;
        use_listener(listener, board_address).await
    })
}

async fn ask_board<Found>(
    board_address: &str,
    ask: impl AsyncFnOnce(&RecordBoard) -> Result<Found, PeerError>,
) -> Result<Found, PeerError> {
    let endpoint =
        PeerEndpoint::bind(local_configuration(READER_SECRET)).await?;
    let board = endpoint.open_record_board(board_address)?;
    let outcome = ask(&board).await;
    endpoint.close().await;
    outcome
}

async fn listen_on_loopback() -> Result<TcpListener, PeerError> {
    TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .await
        .map_err(PeerError::Stream)
}

fn address_of(listener: &TcpListener) -> Result<String, PeerError> {
    let local_address = listener.local_addr().map_err(PeerError::Stream)?;
    Ok(format!("http://{local_address}"))
}

async fn answer_every_request(
    listener: &TcpListener,
    answer: &BoardAnswer,
) -> std::io::Error {
    loop {
        let answered = match listener.accept().await {
            Ok((stream, _)) => answer_request(stream, answer).await,
            Err(problem) => Err(problem),
        };
        if let Err(problem) = answered {
            return problem;
        }
    }
}

async fn read_request(stream: &mut TcpStream) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream);
    let mut body_length = 0;
    loop {
        let mut line = String::new();
        reader.read_line(&mut line).await?;
        let header = line.trim().to_lowercase();
        if header.is_empty() {
            break;
        }
        if let Some(length) = header.strip_prefix(BODY_LENGTH_HEADER) {
            body_length =
                length.trim().parse().map_err(std::io::Error::other)?;
        }
    }
    let mut body = vec![0; body_length];
    reader.read_exact(&mut body).await?;
    Ok(())
}

async fn answer_request(
    mut stream: TcpStream,
    answer: &BoardAnswer,
) -> std::io::Result<()> {
    read_request(&mut stream).await?;
    let head = format!(
        "HTTP/1.1 {} Answer\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
        answer.status,
        answer.body.len()
    );
    stream.write_all(head.as_bytes()).await?;
    stream.write_all(&answer.body).await?;
    stream.shutdown().await
}
