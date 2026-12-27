use orchestration_core::image_dimensions::ImageDimensions;

use crate::core_rules_properties::image_headers::{
    JPEG_MARKER_PREFIX, webp_start,
};

pub const JPEG_FRAME_MARKERS: [u8; 13] = [
    0xC0, 0xC1, 0xC2, 0xC3, 0xC5, 0xC6, 0xC7, 0xC9, 0xCA, 0xCB, 0xCD, 0xCE,
    0xCF,
];
pub const JPEG_STANDALONE_MARKERS: [u8; 10] =
    [0x01, 0xD0, 0xD1, 0xD2, 0xD3, 0xD4, 0xD5, 0xD6, 0xD7, 0xD8];
pub const LARGEST_FOURTEEN_BITS: u32 = 1 << 14;
pub const LARGEST_TWENTY_FOUR_BITS: u32 = 1 << 24;

const JPEG_LENGTH_BYTES: usize = 2;
const LOSSLESS_CHUNK: &[u8] = b"VP8L";
const EXTENDED_CHUNK: &[u8] = b"VP8X";
const LOSSLESS_SIGNATURE: u8 = 0x2F;
const LOSSLESS_HEIGHT_SHIFT: u32 = 14;
const TRIPLE_LENGTH: usize = 3;

pub fn dimensions(width: u32, height: u32) -> ImageDimensions {
    ImageDimensions { width, height }
}

pub fn jpeg_segment(marker: u8, payload: &[u8]) -> Vec<u8> {
    let length = payload.len() + JPEG_LENGTH_BYTES;
    let length = u16::try_from(length).unwrap_or(u16::MAX);
    let mut bytes = vec![JPEG_MARKER_PREFIX, marker];
    bytes.extend_from_slice(&length.to_be_bytes());
    bytes.extend_from_slice(payload);
    bytes
}

pub fn lossless_webp(width: u32, height: u32, top_bits: u32) -> Vec<u8> {
    lossless_webp_with_size([0; 4], width, height, top_bits)
}

pub fn lossless_webp_with_size(
    riff_size: [u8; 4],
    width: u32,
    height: u32,
    top_bits: u32,
) -> Vec<u8> {
    let mut bytes = webp_start(riff_size, LOSSLESS_CHUNK);
    bytes.push(LOSSLESS_SIGNATURE);
    let stored_size = (width - 1) | ((height - 1) << LOSSLESS_HEIGHT_SHIFT);
    let packed = stored_size | (top_bits << (2 * LOSSLESS_HEIGHT_SHIFT));
    bytes.extend_from_slice(&packed.to_le_bytes());
    bytes
}

pub fn extended_webp(width: u32, height: u32, flags: u8) -> Vec<u8> {
    let mut bytes = webp_start([0; 4], EXTENDED_CHUNK);
    bytes.extend_from_slice(&[flags, 0, 0, 0]);
    bytes.extend_from_slice(&(width - 1).to_le_bytes()[..TRIPLE_LENGTH]);
    bytes.extend_from_slice(&(height - 1).to_le_bytes()[..TRIPLE_LENGTH]);
    bytes
}

pub fn webp_with_chunk(chunk: &[u8], tail: &[u8]) -> Vec<u8> {
    let mut bytes = webp_start([0; 4], chunk);
    bytes.extend_from_slice(tail);
    bytes
}
