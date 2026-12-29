use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use orchestration_core::attached_files::MAXIMUM_ATTACHED_FILE_BYTES;
use orchestration_core::image_dimensions::read_image_dimensions;
use serde_json::Value;
use thiserror::Error;

use crate::agent_event::{AgentEvent, ShownPicture};
use crate::json_fields::read_text_field;

const TYPE_FIELD: &str = "type";
const PICTURE_TYPE: &str = "image";
const SOURCE_FIELD: &str = "source";
const CLAUDE_KIND_FIELD: &str = "media_type";
const CODEX_KIND_FIELD: &str = "mimeType";
const DATA_FIELD: &str = "data";
const PICTURE_NAMES: [(&str, &str); 4] = [
    ("image/png", "picture.png"),
    ("image/jpeg", "picture.jpg"),
    ("image/gif", "picture.gif"),
    ("image/webp", "picture.webp"),
];

#[derive(Debug, Error)]
enum PictureProblem {
    #[error("A picture is not shown: it is not a PNG, JPEG, GIF or WebP")]
    UnknownKind,
    #[error("A picture is not shown: it is too large")]
    TooLarge,
}

pub(crate) fn describe_shown_pictures(
    answer_content: Option<&Value>,
) -> Vec<AgentEvent> {
    let blocks = answer_content.and_then(Value::as_array);
    let mut events = Vec::new();
    for block in blocks.into_iter().flatten() {
        if read_text_field(block, TYPE_FIELD) == Some(PICTURE_TYPE) {
            events.push(match read_picture(block) {
                Ok(picture) => AgentEvent::ShowedPicture(picture),
                Err(problem) => AgentEvent::ToolFailed(problem.to_string()),
            });
        }
    }
    events
}

fn read_picture(block: &Value) -> Result<ShownPicture, PictureProblem> {
    let source = block.get(SOURCE_FIELD).unwrap_or(block);
    let kind = read_text_field(source, CLAUDE_KIND_FIELD)
        .or_else(|| read_text_field(source, CODEX_KIND_FIELD));
    let (_, name) = PICTURE_NAMES
        .iter()
        .find(|(known_kind, _)| Some(*known_kind) == kind)
        .ok_or(PictureProblem::UnknownKind)?;

    let encoded = read_text_field(source, DATA_FIELD).unwrap_or_default();
    let contents = STANDARD
        .decode(encoded)
        .map_err(|_| PictureProblem::UnknownKind)?;
    let size = u64::try_from(contents.len()).unwrap_or(u64::MAX);
    if size > MAXIMUM_ATTACHED_FILE_BYTES {
        return Err(PictureProblem::TooLarge);
    }
    if read_image_dimensions(&contents).is_none() {
        return Err(PictureProblem::UnknownKind);
    }
    Ok(ShownPicture {
        name: (*name).to_owned(),
        contents,
    })
}
