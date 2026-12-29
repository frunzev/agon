use serde::{Deserialize, Serialize};

pub const DEFAULT_PROTECTED_PATTERNS: [&str; 50] = [
    ".env",
    ".env.*",
    "~/.ssh",
    "~/.aws",
    "~/.azure",
    "~/.config/gcloud",
    "~/.kube",
    "~/.docker",
    "~/.npmrc",
    "~/.netrc",
    "~/.gnupg",
    "~/.gitconfig",
    "~/.git-credentials",
    "~/.pgpass",
    "~/.boto",
    "~/.m2/settings.xml",
    "~/.pypirc",
    "~/.terraform.d",
    "~/.vault-token",
    "~/.condarc",
    "~/.gem/credentials",
    "~/Library/Keychains",
    "~/Library/Cookies",
    "~/.claude.json",
    "~/.claude.json.backup",
    "~/.bash_history",
    "~/.zsh_history",
    "~/.python_history",
    "~/.psql_history",
    "~/.rediscli_history",
    "~/.octave_hist",
    "~/.config/gh/hosts.yml",
    "~/.config/op",
    "~/.oci",
    "~/.putty",
    "~/.yarnrc",
    "~/.yarnrc.yml",
    "~/.erlang.cookie",
    "~/.emulator_console_auth_token",
    "~/.gradle/gradle.properties",
    "~/.streamlit/secrets.toml",
    "~/Library/Application Support/Firefox",
    "~/Library/Application Support/Google/Chrome",
    "~/Library/Application Support/BraveSoftware",
    "~/Library/Application Support/Microsoft Edge",
    "~/Library/Application Support/Vivaldi",
    "~/Library/Application Support/Opera Software",
    "~/Library/Safari",
    "~/.anydesk",
    "~/.parsec",
];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtectedFiles {
    pub patterns: Vec<String>,
}

impl Default for ProtectedFiles {
    fn default() -> Self {
        let patterns = DEFAULT_PROTECTED_PATTERNS
            .iter()
            .map(ToString::to_string)
            .collect();
        Self { patterns }
    }
}
