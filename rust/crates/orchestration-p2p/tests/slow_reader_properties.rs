use std::io;
use std::time::Duration;

use orchestration_p2p::frame_codec::{
    FRAME_LENGTH_PREFIX_SIZE, FrameError, FrameReader, MAXIMUM_FRAME_SIZE,
    encode_frame_length, write_frame,
};
use proptest::prelude::*;
use tokio::io::{AsyncReadExt, AsyncWriteExt, DuplexStream, duplex};
use tokio::runtime::{Builder, Runtime};
use tokio::time::{Instant, sleep, timeout};

const PIECE_LENGTH: usize = 64 * 1024;
const LONGEST_PAYLOAD: usize = 8 * PIECE_LENGTH;
const LONGEST_PAUSE_SECONDS: u64 = 3;
const LONGEST_TRICKLE_PAUSE_SECONDS: u64 = 59;
const SLOWEST_BYTES_PER_SECOND: usize = 16 * 1024;
const LONGEST_QUIET_SECONDS: u64 = 100_000;
const GIVING_UP_TIME: Duration = Duration::from_secs(61);
const PATIENCE: Duration = Duration::from_secs(3600);
const SHORT_WAIT: Duration = Duration::from_secs(1);
const SHORT_WAIT_SECONDS: u64 = 5;
const SLOW_CASES: u32 = 32;

fn build_paused_runtime() -> io::Result<Runtime> {
    Builder::new_current_thread()
        .enable_all()
        .start_paused(true)
        .build()
}

async fn read_slowly(
    mut reader: DuplexStream,
    pause_between_reads: Duration,
) -> io::Result<Vec<u8>> {
    let mut heard = Vec::new();
    let mut piece = vec![0; PIECE_LENGTH];
    loop {
        sleep(pause_between_reads).await;
        let length = reader.read(&mut piece).await?;
        if length == 0 {
            return Ok(heard);
        }
        heard.extend_from_slice(&piece[..length]);
    }
}

fn longest_wait(payload_length: usize) -> Duration {
    let whole_seconds = payload_length / SLOWEST_BYTES_PER_SECOND;
    GIVING_UP_TIME + Duration::from_secs(whole_seconds as u64)
}

async fn write_slowly(
    mut writer: DuplexStream,
    frame: Vec<u8>,
    step_length: usize,
    pause_between_steps: Duration,
) -> io::Result<()> {
    for step in frame.chunks(step_length) {
        writer.write_all(step).await?;
        sleep(pause_between_steps).await;
    }
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SLOW_CASES))]

    #[test]
    fn test_write_frame_property_a_trickling_reader_is_given_up_in_time(
        payload_length in 1..LONGEST_PAYLOAD,
        pause_seconds in 1..=LONGEST_TRICKLE_PAUSE_SECONDS,
    ) {
        let payload = vec![7; payload_length];

        let waited = build_paused_runtime()?.block_on(async {
            let (mut writer, reader) = duplex(1);
            let pause_between_reads = Duration::from_secs(pause_seconds);
            tokio::spawn(read_slowly(reader, pause_between_reads));
            let started_at = Instant::now();
            let _outcome = write_frame(&mut writer, &payload).await;
            started_at.elapsed()
        });

        let longest_wait = longest_wait(payload_length);
        prop_assert!(waited <= longest_wait, "{:?}", waited);
    }

    #[test]
    fn test_read_frame_property_a_trickling_writer_is_given_up_in_time(
        payload_length in 1..LONGEST_PAYLOAD,
        step_length in 1..PIECE_LENGTH,
        pause_seconds in 1..=2 * LONGEST_TRICKLE_PAUSE_SECONDS,
    ) {
        let prefix = encode_frame_length(payload_length)?;
        let frame = [prefix.as_slice(), &vec![7; payload_length]].concat();

        let (outcome, waited) = build_paused_runtime()?.block_on(async {
            let (writer, reader) = duplex(PIECE_LENGTH);
            let pause = Duration::from_secs(pause_seconds);
            tokio::spawn(write_slowly(writer, frame, step_length, pause));
            let started_at = Instant::now();
            let mut frames = FrameReader::new(reader, MAXIMUM_FRAME_SIZE);
            let reading = frames.read_frame();
            (timeout(PATIENCE, reading).await, started_at.elapsed())
        });

        let is_settled = matches!(
            outcome,
            Ok(Ok(Some(_)) | Err(FrameError::NotSentInTime)),
        );
        prop_assert!(is_settled, "{:?}", outcome);
        let longest_wait = longest_wait(payload_length);
        prop_assert!(waited <= longest_wait, "{:?}", waited);
    }

    #[test]
    fn test_read_frame_property_a_writer_gone_silent_is_given_up_in_time(
        payload_length in PIECE_LENGTH..LONGEST_PAYLOAD,
        sent_length in any::<prop::sample::Index>(),
    ) {
        let sent_length = 1 + sent_length.index(payload_length);
        let prefix = encode_frame_length(payload_length)?;
        let frame = [prefix.as_slice(), &vec![7; payload_length]].concat();

        let (outcome, waited) = build_paused_runtime()?.block_on(async {
            let (mut writer, reader) = duplex(LONGEST_PAYLOAD);
            writer.write_all(&frame[..sent_length]).await?;
            let started_at = Instant::now();
            let mut frames = FrameReader::new(reader, MAXIMUM_FRAME_SIZE);
            let reading = frames.read_frame();
            let outcome = timeout(PATIENCE, reading).await;
            Ok::<_, io::Error>((outcome, started_at.elapsed()))
        })?;

        let is_given_up =
            matches!(outcome, Ok(Err(FrameError::NotSentInTime)));
        prop_assert!(is_given_up, "{:?}", outcome);
        prop_assert!(waited <= GIVING_UP_TIME, "{:?}", waited);
    }

    #[test]
    fn test_read_frame_property_nothing_is_read_after_a_broken_off_frame(
        payload in prop::collection::vec(any::<u8>(), 1..PIECE_LENGTH),
        words in prop::collection::vec(any::<u8>(), 0..PIECE_LENGTH),
        break_position in any::<prop::sample::Index>(),
    ) {
        let prefix = encode_frame_length(payload.len())?;
        let frame = [prefix.as_slice(), &payload].concat();
        let sent_length = 1 + break_position.index(frame.len() - 1);

        let (is_broken_off, later) = build_paused_runtime()?.block_on(async {
            let (mut writer, reader) = duplex(LONGEST_PAYLOAD);
            let mut frames = FrameReader::new(reader, MAXIMUM_FRAME_SIZE);
            writer.write_all(&frame[..sent_length]).await?;
            let reading = timeout(SHORT_WAIT, frames.read_frame());
            let is_broken_off = reading.await.is_err();
            writer.write_all(&frame[sent_length..]).await?;
            write_frame(&mut writer, &words).await?;
            Ok::<_, FrameError>((is_broken_off, frames.read_frame().await))
        })?;

        prop_assert!(is_broken_off);
        prop_assert!(matches!(later, Err(FrameError::BrokenOff)));
    }

    #[test]
    fn test_read_frame_property_a_quiet_link_may_wait_for_its_next_words(
        payload in prop::collection::vec(any::<u8>(), 0..PIECE_LENGTH),
        quiet_seconds in 0..LONGEST_QUIET_SECONDS,
    ) {
        let heard = build_paused_runtime()?.block_on(async {
            let (mut writer, reader) = duplex(PIECE_LENGTH);
            let words = payload.clone();
            tokio::spawn(async move {
                sleep(Duration::from_secs(quiet_seconds)).await;
                write_frame(&mut writer, &words).await
            });
            FrameReader::new(reader, MAXIMUM_FRAME_SIZE)
                .read_frame()
                .await
        })?;

        prop_assert_eq!(heard, Some(payload));
    }

    #[test]
    fn test_wait_for_frame_property_only_the_beginning_is_waited_for(
        payload in prop::collection::vec(any::<u8>(), 0..PIECE_LENGTH),
        quiet_seconds in 0..2 * SHORT_WAIT_SECONDS,
        pause_seconds in 0..=LONGEST_PAUSE_SECONDS,
    ) {
        let (has_begun, heard) = build_paused_runtime()?.block_on(async {
            let (mut writer, reader) = duplex(PIECE_LENGTH);
            let mut frame = Vec::new();
            write_frame(&mut frame, &payload).await?;
            tokio::spawn(async move {
                sleep(Duration::from_secs(quiet_seconds)).await;
                sleep(SHORT_WAIT / 2).await;
                writer.write_all(&frame[..1]).await?;
                sleep(Duration::from_secs(pause_seconds)).await;
                writer.write_all(&frame[1..]).await
            });
            let mut frames = FrameReader::new(reader, MAXIMUM_FRAME_SIZE);
            let limit = Duration::from_secs(SHORT_WAIT_SECONDS);
            let waiting = timeout(limit, frames.wait_for_frame()).await;
            Ok::<_, FrameError>((waiting.is_ok(), frames.read_frame().await?))
        })?;

        prop_assert_eq!(has_begun, quiet_seconds < SHORT_WAIT_SECONDS);
        prop_assert_eq!(heard, Some(payload));
    }

    #[test]
    fn test_write_frame_property_a_deaf_reader_is_given_up_in_time(
        payload_length in 1..LONGEST_PAYLOAD,
        free_length in any::<prop::sample::Index>(),
    ) {
        let payload = vec![7; payload_length];
        let free_length = 1 + free_length.index(payload_length);

        let (outcome, waited) = build_paused_runtime()?.block_on(async {
            let (mut writer, _deaf_reader) = duplex(free_length);
            let started_at = Instant::now();
            let writing = write_frame(&mut writer, &payload);
            (timeout(PATIENCE, writing).await, started_at.elapsed())
        });

        let is_given_up =
            matches!(outcome, Ok(Err(FrameError::NotTakenInTime)));
        prop_assert!(is_given_up, "{:?}", outcome);
        prop_assert!(waited <= GIVING_UP_TIME, "{:?}", waited);
    }

    #[test]
    fn test_write_frame_property_a_slow_reader_gets_every_word(
        payload in prop::collection::vec(any::<u8>(), 0..LONGEST_PAYLOAD),
        pause_seconds in 0..=LONGEST_PAUSE_SECONDS,
    ) {
        let heard = build_paused_runtime()?.block_on(async {
            let (mut writer, reader) = duplex(PIECE_LENGTH);
            let pause_between_reads = Duration::from_secs(pause_seconds);
            let reading =
                tokio::spawn(read_slowly(reader, pause_between_reads));
            write_frame(&mut writer, &payload).await?;
            drop(writer);
            Ok::<_, FrameError>(reading.await)
        })???;

        prop_assert_eq!(&heard[FRAME_LENGTH_PREFIX_SIZE..], &payload[..]);
    }
}
