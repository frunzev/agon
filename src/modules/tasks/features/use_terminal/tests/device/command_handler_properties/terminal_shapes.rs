use crate::support::command_handler_properties::command_shapes::{
    CommandShape, FieldValue,
};

pub const TERMINAL_SHAPES: [CommandShape; 6] = [
    CommandShape {
        name: "open_terminal",
        fields: &[
            ("runner_id", FieldValue::DeviceIdentifier),
            ("columns", FieldValue::Count),
            ("rows", FieldValue::Count),
        ],
    },
    CommandShape {
        name: "open_task_terminal",
        fields: &[
            ("runner_id", FieldValue::DeviceIdentifier),
            ("run_id", FieldValue::Identifier),
            ("columns", FieldValue::Count),
            ("rows", FieldValue::Count),
        ],
    },
    CommandShape {
        name: "read_terminal",
        fields: &[
            ("terminal_id", FieldValue::Identifier),
            ("seen_version", FieldValue::Count),
        ],
    },
    CommandShape {
        name: "type_terminal",
        fields: &[
            ("terminal_id", FieldValue::Identifier),
            ("keys", FieldValue::Text),
        ],
    },
    CommandShape {
        name: "resize_terminal",
        fields: &[
            ("terminal_id", FieldValue::Identifier),
            ("columns", FieldValue::Count),
            ("rows", FieldValue::Count),
        ],
    },
    CommandShape {
        name: "close_terminal",
        fields: &[("terminal_id", FieldValue::Identifier)],
    },
];
