use agon_modules::agents::{
    AgentEvent, AgentKind, ShownPicture, describe_agent_event_log_lines,
};
use agon_modules::tasks::{
    AttachedFile, MAXIMUM_ATTACHED_FILE_BYTES, read_attached_file,
};
use agon_shared::ids::AttachedFileId;
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::select;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::run_agent::device::agent_streams::codex_lines::completed_line;
use crate::run_agent::device::claude_tool_results::user_line;
use crate::run_agent::device::hub_files_and_terminal_properties::whole_output::read_events;
use crate::support::core_rules_properties::image_headers::{
    GIF_SIGNATURES, JPEG_BASELINE_FRAME, gif_header, jpeg_frame, jpeg_image,
    lossy_webp, png_header,
};

const PNG_KIND: &str = "image/png";
const PICTURE_AGENTS: [AgentKind; 2] =
    [AgentKind::ClaudeCode, AgentKind::Codex];

type MadeUpPicture = (&'static str, &'static str, Vec<u8>);

fn any_picture() -> impl Strategy<Value = MadeUpPicture> {
    let sides = (1_u16..5000, 1_u16..5000);
    let rest = vec(any::<u8>(), 0..200);
    (0_usize..4, sides, rest).prop_map(|(kind, (width, height), rest)| {
        let (media_type, name, mut contents) = match kind {
            0 => {
                let header = png_header(width.into(), height.into());
                (PNG_KIND, "picture.png", header)
            }
            1 => {
                let frame = jpeg_frame(JPEG_BASELINE_FRAME, width, height);
                ("image/jpeg", "picture.jpg", jpeg_image(&[], &frame))
            }
            2 => {
                let header = gif_header(GIF_SIGNATURES[1], width, height);
                ("image/gif", "picture.gif", header)
            }
            _ => {
                let header = lossy_webp(width, height, (0, 0));
                ("image/webp", "picture.webp", header)
            }
        };
        contents.extend(rest);
        (media_type, name, contents)
    })
}

fn write_tool_answer(
    agent: AgentKind,
    media_type: &str,
    encoded_picture: &str,
) -> String {
    write_answer_with_pictures(agent, &[(media_type, encoded_picture)])
}

fn write_answer_with_pictures(
    agent: AgentKind,
    encoded_pictures: &[(&str, &str)],
) -> String {
    let mut content = Vec::new();
    for (media_type, encoded_picture) in encoded_pictures {
        content.push(if agent == AgentKind::Codex {
            json!({
                "type": "image",
                "data": encoded_picture,
                "mimeType": media_type,
            })
        } else {
            let source = json!({
                "type": "base64",
                "media_type": media_type,
                "data": encoded_picture,
            });
            json!({"type": "image", "source": source})
        });
    }
    if agent == AgentKind::Codex {
        return completed_line(&json!({
            "id": "item_1",
            "type": "mcp_tool_call",
            "server": "browser",
            "tool": "take_screenshot",
            "arguments": {},
            "result": {"content": content},
            "error": Value::Null,
            "status": "completed",
        }));
    }
    user_line(&json!([{
        "type": "tool_result",
        "tool_use_id": "toolu_1",
        "content": content,
    }]))
}

fn is_refused(events: &[AgentEvent]) -> bool {
    matches!(
        events,
        [AgentEvent::ToolAnswered(_), AgentEvent::ToolFailed(reason)]
            if reason.starts_with("A picture is not shown")
    )
}

proptest! {
    #[test]
    fn test_describe_shown_pictures_property_hands_over_the_same_bytes(
        (media_type, name, contents) in any_picture(),
    ) {
        for agent in PICTURE_AGENTS {
            let encoded_picture = STANDARD.encode(&contents);
            let line = write_tool_answer(agent, media_type, &encoded_picture);

            let events = read_events(agent, &[line]);

            let picture = ShownPicture {
                name: name.to_owned(),
                contents: contents.clone(),
            };
            prop_assert_eq!(events.len(), 2, "{:?}", &events);
            prop_assert!(matches!(events[0], AgentEvent::ToolAnswered(_)));
            prop_assert_eq!(&events[1], &AgentEvent::ShowedPicture(picture));
        }
    }

    #[test]
    fn test_describe_shown_pictures_property_keeps_the_order_of_the_answer(
        pictures in vec(any_picture(), 2..6),
    ) {
        let mut encoded_pictures = Vec::new();
        let mut shown_pictures = Vec::new();
        for (media_type, name, contents) in pictures {
            encoded_pictures.push((media_type, STANDARD.encode(&contents)));
            let name = name.to_owned();
            shown_pictures.push(ShownPicture { name, contents });
        }
        let answer: Vec<(&str, &str)> = encoded_pictures
            .iter()
            .map(|(media_type, encoded)| (*media_type, encoded.as_str()))
            .collect();

        for agent in PICTURE_AGENTS {
            let line = write_answer_with_pictures(agent, &answer);
            let events = read_events(agent, &[line]);

            let mut expected = Vec::new();
            for picture in &shown_pictures {
                expected.push(AgentEvent::ShowedPicture(picture.clone()));
            }
            prop_assert!(matches!(events[0], AgentEvent::ToolAnswered(_)));
            prop_assert_eq!(&events[1..], expected.as_slice());
        }
    }

    #[test]
    fn test_describe_shown_pictures_property_refuses_what_is_no_picture(
        (_, _, contents) in any_picture(),
        other_kind in "image/(svg|tiff|bmp)|text/[a-z]{1,8}",
        text in "[a-z ]{0,60}",
    ) {
        for agent in PICTURE_AGENTS {
            let picture = STANDARD.encode(&contents);
            let words = STANDARD.encode(&text);
            let lines = [
                write_tool_answer(agent, &other_kind, &picture),
                write_tool_answer(agent, PNG_KIND, &words),
                write_tool_answer(agent, PNG_KIND, &format!("{picture}?")),
            ];

            for line in lines {
                let events = read_events(agent, &[line]);

                prop_assert!(is_refused(&events), "{events:?}");
            }
        }
    }

    #[test]
    fn test_describe_agent_event_property_a_kept_picture_is_said_once(
        name in "[a-z]{1,12}\\.png",
        id in any::<u128>(),
    ) {
        let file = AttachedFile {
            id: AttachedFileId(Uuid::from_u128(id)),
            name,
        };
        let kept = AgentEvent::AttachedFile(file.clone());
        let shown = AgentEvent::ShowedPicture(ShownPicture {
            name: file.name.clone(),
            contents: Vec::new(),
        });

        let log_lines = describe_agent_event_log_lines(&[shown, kept]);

        prop_assert_eq!(log_lines.len(), 1);
        let text = &log_lines[0].text;
        prop_assert!(text.starts_with("Said: Attached files:\n"), "{text}");
        let last_line = text.lines().last().unwrap_or_default();
        prop_assert_eq!(read_attached_file(last_line), Some(file));
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2))]

    #[test]
    fn test_read_picture_property_refuses_the_first_byte_over_the_limit(
        agent in select(PICTURE_AGENTS.to_vec()),
        filling in any::<u8>(),
    ) {
        let limit = usize::try_from(MAXIMUM_ATTACHED_FILE_BYTES)?;
        let mut contents = png_header(8, 8);
        contents.resize(limit, filling);
        let largest_picture = STANDARD.encode(&contents);
        contents.push(filling);
        let too_large_picture = STANDARD.encode(&contents);

        let [shown, refused] = [largest_picture, too_large_picture]
            .map(|picture| write_tool_answer(agent, PNG_KIND, &picture))
            .map(|line| read_events(agent, &[line]));

        let is_shown =
            matches!(shown.last(), Some(AgentEvent::ShowedPicture(_)));
        prop_assert!(is_shown);
        prop_assert!(is_refused(&refused));
    }
}
