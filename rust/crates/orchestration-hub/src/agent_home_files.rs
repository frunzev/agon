use crate::agent_command::{CLAUDE_PROGRAM, CODEX_PROGRAM, GEMINI_PROGRAM};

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
};
const CODEX_FILES: AgentHomeFiles = AgentHomeFiles {
    own_folders: &[".codex"],
    own_file_beginnings: &[],
    unchangeable: &[".codex/config.toml"],
};
const GEMINI_FILES: AgentHomeFiles = AgentHomeFiles {
    own_folders: &[".gemini"],
    own_file_beginnings: &[],
    unchangeable: &[".gemini/settings.json"],
};
const NO_FILES: AgentHomeFiles = AgentHomeFiles {
    own_folders: &[],
    own_file_beginnings: &[],
    unchangeable: &[],
};

pub(crate) fn find_agent_home_files(program: &str) -> AgentHomeFiles {
    match program {
        CLAUDE_PROGRAM => CLAUDE_FILES,
        CODEX_PROGRAM => CODEX_FILES,
        GEMINI_PROGRAM => GEMINI_FILES,
        _ => NO_FILES,
    }
}
