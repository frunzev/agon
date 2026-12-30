use std::mem::take;
use std::time::Duration;

use thiserror::Error;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::time::{Instant, timeout, timeout_at};

pub const MAXIMUM_FRAME_SIZE: usize = 16 * 1024 * 1024;
pub const MAXIMUM_REQUEST_SIZE: usize = 1024 * 1024;
pub const FRAME_LENGTH_PREFIX_SIZE: usize = 4;
const PIECE_LENGTH: usize = 64 * 1024;
const SILENCE_LIMIT: Duration = Duration::from_secs(60);
const SLOWEST_BYTES_PER_SECOND: usize = 16 * 1024;

pub type FrameLengthPrefix = [u8; FRAME_LENGTH_PREFIX_SIZE];

#[derive(Debug, Error)]
pub enum FrameError {
    #[error("a frame of {payload_length} bytes is too large to send")]
    FrameTooLarge { payload_length: usize },
    #[error("the peer did not take the words in time")]
    NotTakenInTime,
    #[error("the peer did not finish its words in time")]
    NotSentInTime,
    #[error("an earlier frame on this link was broken off")]
    BrokenOff,
    #[error("frame stream failed: {0}")]
    Stream(#[from] std::io::Error),
}

pub fn encode_frame_length(
    payload_length: usize,
) -> Result<FrameLengthPrefix, FrameError> {
    match u32::try_from(payload_length) {
        Ok(payload_word) if payload_length <= MAXIMUM_FRAME_SIZE => {
            Ok(payload_word.to_be_bytes())
        }
        _ => Err(FrameError::FrameTooLarge { payload_length }),
    }
}

pub fn decode_frame_length(
    length_prefix: FrameLengthPrefix,
) -> Result<usize, FrameError> {
    let payload_word = u32::from_be_bytes(length_prefix);
    let payload_length = payload_word as usize;
    if payload_length > MAXIMUM_FRAME_SIZE {
        return Err(FrameError::FrameTooLarge { payload_length });
    }
    Ok(payload_length)
}

pub async fn write_frame<Writer>(
    writer: &mut Writer,
    payload: &[u8],
) -> Result<(), FrameError>
where
    Writer: AsyncWrite + Unpin,
{
    let length_prefix = encode_frame_length(payload.len())?;
    let writing = async {
        write_in_time(writer, &length_prefix).await?;
        for piece in payload.chunks(PIECE_LENGTH) {
            write_in_time(writer, piece).await?;
        }
        Ok(())
    };
    timeout(longest_frame_time(payload.len()), writing)
        .await
        .unwrap_or(Err(FrameError::NotTakenInTime))
}

async fn write_in_time<Writer>(
    writer: &mut Writer,
    piece: &[u8],
) -> Result<(), FrameError>
where
    Writer: AsyncWrite + Unpin,
{
    timeout(SILENCE_LIMIT, writer.write_all(piece))
        .await
        .map_err(|_| FrameError::NotTakenInTime)??;
    Ok(())
}

#[derive(Debug)]
pub struct FrameReader<Reader> {
    reader: Reader,
    longest_payload: usize,
    length_prefix: FrameLengthPrefix,
    begun_length: usize,
    is_within_frame: bool,
}

impl<Reader> FrameReader<Reader>
where
    Reader: AsyncRead + Unpin,
{
    pub fn new(reader: Reader, longest_payload: usize) -> Self {
        Self {
            reader,
            longest_payload,
            length_prefix: [0; FRAME_LENGTH_PREFIX_SIZE],
            begun_length: 0,
            is_within_frame: false,
        }
    }

    pub async fn wait_for_frame(&mut self) -> Result<(), FrameError> {
        if self.begun_length == 0 {
            self.begun_length =
                self.reader.read(&mut self.length_prefix).await?;
        }
        Ok(())
    }

    pub async fn read_frame(&mut self) -> Result<Option<Vec<u8>>, FrameError> {
        if self.is_within_frame {
            return Err(FrameError::BrokenOff);
        }
        self.wait_for_frame().await?;
        let begun_length = take(&mut self.begun_length);
        if begun_length == 0 {
            return Ok(None);
        }

        self.is_within_frame = true;
        let mut length_prefix = self.length_prefix;
        let rest_of_prefix = &mut length_prefix[begun_length..];
        let started_at = Instant::now();
        read_in_time(&mut self.reader, rest_of_prefix).await?;
        let payload_length = decode_frame_length(length_prefix)?;
        if payload_length > self.longest_payload {
            return Err(FrameError::FrameTooLarge { payload_length });
        }
        let latest_end = started_at + longest_frame_time(payload_length);
        let payload =
            read_payload(&mut self.reader, payload_length, latest_end).await?;
        self.is_within_frame = false;
        Ok(Some(payload))
    }
}

async fn read_payload<Reader>(
    reader: &mut Reader,
    payload_length: usize,
    latest_end: Instant,
) -> Result<Vec<u8>, FrameError>
where
    Reader: AsyncRead + Unpin,
{
    let mut payload = vec![0; payload_length];
    let reading = async {
        for piece in payload.chunks_mut(PIECE_LENGTH) {
            read_in_time(reader, piece).await?;
        }
        Ok(())
    };
    timeout_at(latest_end, reading)
        .await
        .unwrap_or(Err(FrameError::NotSentInTime))?;
    Ok(payload)
}

async fn read_in_time<Reader>(
    reader: &mut Reader,
    piece: &mut [u8],
) -> Result<(), FrameError>
where
    Reader: AsyncRead + Unpin,
{
    timeout(SILENCE_LIMIT, reader.read_exact(piece))
        .await
        .map_err(|_| FrameError::NotSentInTime)??;
    Ok(())
}

fn longest_frame_time(payload_length: usize) -> Duration {
    SILENCE_LIMIT + longest_carrying_time(payload_length)
}

pub(crate) fn longest_carrying_time(payload_length: usize) -> Duration {
    let whole_seconds = payload_length / SLOWEST_BYTES_PER_SECOND;
    Duration::from_secs(whole_seconds as u64)
}
