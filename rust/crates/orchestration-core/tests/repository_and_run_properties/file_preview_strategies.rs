use orchestration_core::repository_files::FilePreview;
use proptest::prelude::*;

pub type ImageParts = (u32, u32, String);

pub fn file_preview_with_image_parts(
    image_parts: impl Strategy<Value = ImageParts> + 'static,
) -> impl Strategy<Value = FilePreview> {
    let image = image_parts.prop_map(|(width, height, base64_content)| {
        FilePreview::Image {
            width,
            height,
            base64_content,
        }
    });
    prop_oneof![
        any::<String>().prop_map(|text| FilePreview::Text { text }),
        image,
        Just(FilePreview::TooLarge),
        Just(FilePreview::Binary),
        Just(FilePreview::Link),
    ]
}
