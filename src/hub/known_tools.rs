use crate::tool_description::{DetailKind, KnownTool, ToolAction};
use crate::tool_inputs::{InputShape, ShapedTool};

const FILE_PATH_FIELD: &str = "file_path";

pub(crate) const CLAUDE_SHAPED_TOOLS: [ShapedTool; 5] = [
    ShapedTool {
        tool_name: "Bash",
        shape: InputShape::ShellCommand,
    },
    ShapedTool {
        tool_name: "Edit",
        shape: InputShape::Replacement {
            path_field: FILE_PATH_FIELD,
        },
    },
    ShapedTool {
        tool_name: "MultiEdit",
        shape: InputShape::Replacements {
            path_field: FILE_PATH_FIELD,
        },
    },
    ShapedTool {
        tool_name: "Write",
        shape: InputShape::WrittenText {
            path_field: FILE_PATH_FIELD,
            text_field: "content",
        },
    },
    ShapedTool {
        tool_name: "NotebookEdit",
        shape: InputShape::WrittenText {
            path_field: "notebook_path",
            text_field: "new_source",
        },
    },
];

pub(crate) const GEMINI_SHAPED_TOOLS: [ShapedTool; 3] = [
    ShapedTool {
        tool_name: "run_shell_command",
        shape: InputShape::ShellCommand,
    },
    ShapedTool {
        tool_name: "replace",
        shape: InputShape::Replacement {
            path_field: FILE_PATH_FIELD,
        },
    },
    ShapedTool {
        tool_name: "write_file",
        shape: InputShape::WrittenText {
            path_field: FILE_PATH_FIELD,
            text_field: "content",
        },
    },
];

pub(crate) const CLAUDE_TOOLS: [KnownTool; 10] = [
    KnownTool {
        action: ToolAction {
            tool_name: "Bash",
            verb: "Ran",
            detail_kind: DetailKind::Text,
        },
        input_field: "command",
    },
    KnownTool {
        action: ToolAction {
            tool_name: "Edit",
            verb: "Edited",
            detail_kind: DetailKind::FilePath,
        },
        input_field: FILE_PATH_FIELD,
    },
    KnownTool {
        action: ToolAction {
            tool_name: "MultiEdit",
            verb: "Edited",
            detail_kind: DetailKind::FilePath,
        },
        input_field: FILE_PATH_FIELD,
    },
    KnownTool {
        action: ToolAction {
            tool_name: "NotebookEdit",
            verb: "Edited",
            detail_kind: DetailKind::FilePath,
        },
        input_field: "notebook_path",
    },
    KnownTool {
        action: ToolAction {
            tool_name: "Write",
            verb: "Wrote",
            detail_kind: DetailKind::FilePath,
        },
        input_field: FILE_PATH_FIELD,
    },
    KnownTool {
        action: ToolAction {
            tool_name: "Read",
            verb: "Read",
            detail_kind: DetailKind::FilePath,
        },
        input_field: FILE_PATH_FIELD,
    },
    KnownTool {
        action: ToolAction {
            tool_name: "Grep",
            verb: "Searched for",
            detail_kind: DetailKind::Text,
        },
        input_field: "pattern",
    },
    KnownTool {
        action: ToolAction {
            tool_name: "Glob",
            verb: "Looked for files matching",
            detail_kind: DetailKind::Text,
        },
        input_field: "pattern",
    },
    KnownTool {
        action: ToolAction {
            tool_name: "WebFetch",
            verb: "Fetched",
            detail_kind: DetailKind::Text,
        },
        input_field: "url",
    },
    KnownTool {
        action: ToolAction {
            tool_name: "WebSearch",
            verb: "Searched the web for",
            detail_kind: DetailKind::Text,
        },
        input_field: "query",
    },
];

pub(crate) const GEMINI_TOOLS: [KnownTool; 8] = [
    KnownTool {
        action: ToolAction {
            tool_name: "run_shell_command",
            verb: "Ran",
            detail_kind: DetailKind::Text,
        },
        input_field: "command",
    },
    KnownTool {
        action: ToolAction {
            tool_name: "replace",
            verb: "Edited",
            detail_kind: DetailKind::FilePath,
        },
        input_field: FILE_PATH_FIELD,
    },
    KnownTool {
        action: ToolAction {
            tool_name: "write_file",
            verb: "Wrote",
            detail_kind: DetailKind::FilePath,
        },
        input_field: FILE_PATH_FIELD,
    },
    KnownTool {
        action: ToolAction {
            tool_name: "read_file",
            verb: "Read",
            detail_kind: DetailKind::FilePath,
        },
        input_field: FILE_PATH_FIELD,
    },
    KnownTool {
        action: ToolAction {
            tool_name: "list_directory",
            verb: "Listed",
            detail_kind: DetailKind::FilePath,
        },
        input_field: "dir_path",
    },
    KnownTool {
        action: ToolAction {
            tool_name: "grep_search",
            verb: "Searched for",
            detail_kind: DetailKind::Text,
        },
        input_field: "pattern",
    },
    KnownTool {
        action: ToolAction {
            tool_name: "glob",
            verb: "Looked for files matching",
            detail_kind: DetailKind::Text,
        },
        input_field: "pattern",
    },
    KnownTool {
        action: ToolAction {
            tool_name: "google_web_search",
            verb: "Searched the web for",
            detail_kind: DetailKind::Text,
        },
        input_field: "query",
    },
];
