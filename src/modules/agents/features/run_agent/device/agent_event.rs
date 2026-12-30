use crate::agents::shared::{ToolCall, ToolOutput};
use crate::tasks::{ApprovalAction, AttachedFile};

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
