use serde_json::Value;

const TEXT_FIELD: &str = "text";
const TEXT_BLOCK_SEPARATOR: &str = "\n";

pub(crate) fn read_text_field<'document>(
    document: &'document Value,
    field: &str,
) -> Option<&'document str> {
    document.get(field).and_then(Value::as_str)
}

pub(crate) fn join_text_blocks(blocks: &[Value]) -> String {
    let mut texts = Vec::new();
    for block in blocks {
        if let Some(text) = read_text_field(block, TEXT_FIELD) {
            texts.push(text);
        }
    }
    texts.join(TEXT_BLOCK_SEPARATOR)
}
