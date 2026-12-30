use std::io;

use tokio::io::{AsyncRead, AsyncReadExt};

const HEAD_END: &[u8] = b"\r\n\r\n";
const LENGTH_HEADER: &str = "content-length";
const PIECE_LENGTH: usize = 4096;

fn measure_request(received: &[u8]) -> Option<usize> {
    let head_length = received
        .windows(HEAD_END.len())
        .position(|bytes| bytes == HEAD_END)?;
    let head = String::from_utf8_lossy(&received[..head_length]);
    let mut body_length = 0;
    for line in head.lines() {
        if let Some((name, length)) = line.split_once(':')
            && name.eq_ignore_ascii_case(LENGTH_HEADER)
        {
            body_length = length.trim().parse().ok()?;
        }
    }
    Some(head_length + HEAD_END.len() + body_length)
}

pub async fn read_whole_request(
    stream: &mut (impl AsyncRead + Unpin),
) -> io::Result<()> {
    let mut received = Vec::new();
    let mut piece = [0; PIECE_LENGTH];
    loop {
        let is_whole = measure_request(&received)
            .is_some_and(|length| received.len() >= length);
        if is_whole {
            return Ok(());
        }
        let length = stream.read(&mut piece).await?;
        if length == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        received.extend_from_slice(&piece[..length]);
    }
}
