use orchestration_core::approval::ApprovalAction;
use orchestration_core::attached_files::AttachedFile;
use orchestration_core::tool_activity::{ToolCall, ToolOutput};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolUse {
    pub description: String,
    pub call: ToolCall,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolAnswer {
    pub output: ToolOutput,
    pub has_failed: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShownPicture {
    pub name: String,
    pub contents: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AgentEvent {
    Said(String),
    UsedTool(ToolUse),
    ToolAnswered(ToolAnswer),
    ToolFailed(String),
    ShowedPicture(ShownPicture),
    AttachedFile(AttachedFile),
    Finished,
    Failed(String),
    SessionStarted(String),
    ListedSlashCommands(Vec<String>),
    AskedForApproval(ApprovalAction),
}
