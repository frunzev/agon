use crate::agent_command::{CLAUDE_PROGRAM, CODEX_PROGRAM, GEMINI_PROGRAM};
use crate::subscription_folders::{
    CLAUDE_FOLDER_VARIABLE, CODEX_FOLDER_VARIABLE, GEMINI_FOLDER_VARIABLE,
};

pub(crate) const READABLE_TOOL_FILES: [&str; 6] = [
    ".gitconfig",
    ".config/git",
    ".rustup",
    ".cargo/registry",
    ".cargo/git",
    ".pub-cache",
];

#[derive(Clone, Copy, Debug)]
pub(crate) struct AgentHomeFiles {
    pub(crate) own_folders: &'static [&'static str],
    pub(crate) own_file_beginnings: &'static [&'static str],
    pub(crate) unchangeable: &'static [&'static str],
    pub(crate) folder_variable: &'static str,
    pub(crate) shared_by_subscriptions: &'static [&'static str],
    pub(crate) unchangeable_in_subscription: &'static [&'static str],
}

const CLAUDE_FILES: AgentHomeFiles = AgentHomeFiles {
    own_folders: &[
        ".claude",
        ".local/share/claude",
        ".local/state/claude",
        ".cache/claude",
        "Library/Caches/claude-cli-nodejs",
        "Library/Keychains",
    ],
    own_file_beginnings: &[".claude.json"],
    unchangeable: &[
        ".claude/settings.json",
        ".claude/settings.local.json",
        ".claude/hooks",
    ],
    folder_variable: CLAUDE_FOLDER_VARIABLE,
    shared_by_subscriptions: &[
        ".local/share/claude",
        ".local/state/claude",
        ".cache/claude",
        "Library/Keychains",
    ],
    unchangeable_in_subscription: &[
        "settings.json",
        "settings.local.json",
        "hooks",
    ],
};
const CODEX_FILES: AgentHomeFiles = AgentHomeFiles {
    own_folders: &[".codex"],
    own_file_beginnings: &[],
    unchangeable: &[".codex/config.toml"],
    folder_variable: CODEX_FOLDER_VARIABLE,
    shared_by_subscriptions: &[],
    unchangeable_in_subscription: &["config.toml"],
};
const GEMINI_FILES: AgentHomeFiles = AgentHomeFiles {
    own_folders: &[".gemini"],
    own_file_beginnings: &[],
    unchangeable: &[".gemini/settings.json"],
    folder_variable: GEMINI_FOLDER_VARIABLE,
    shared_by_subscriptions: &[],
    unchangeable_in_subscription: &[".gemini/settings.json"],
};
const NO_FILES: AgentHomeFiles = AgentHomeFiles {
    own_folders: &[],
    own_file_beginnings: &[],
    unchangeable: &[],
    folder_variable: "",
    shared_by_subscriptions: &[],
    unchangeable_in_subscription: &[],
};

pub(crate) fn find_agent_home_files(program: &str) -> AgentHomeFiles {
    match program {
        CLAUDE_PROGRAM => CLAUDE_FILES,
        CODEX_PROGRAM => CODEX_FILES,
        GEMINI_PROGRAM => GEMINI_FILES,
        _ => NO_FILES,
    }
}
