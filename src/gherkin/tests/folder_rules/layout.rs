pub const MODULES: [&str; 6] = [
    "agents",
    "devices",
    "projects",
    "tasks",
    "workflows",
    "workspaces",
];
pub const PARTS_BEFORE_THE_SPLIT: [&str; 12] = [
    "api",
    "core",
    "ffi",
    "gherkin",
    "hub",
    "node",
    "p2p",
    "runner",
    "secure_enclave",
    "security",
    "server",
    "ui",
];
pub const NEEDED_ENTRIES: [&str; 4] =
    ["Cargo.toml", "api.rs", "features", "shared"];
pub const TEST_FOLDER: &str = "tests";

pub fn find_wrong_entries(entries: &[&str]) -> Vec<String> {
    let loose = entries
        .iter()
        .filter(|entry| {
            !NEEDED_ENTRIES.contains(entry) && **entry != TEST_FOLDER
        })
        .map(|entry| (*entry).to_owned());
    let missing = NEEDED_ENTRIES
        .iter()
        .filter(|needed| !entries.contains(needed))
        .map(|needed| format!("no {needed}"));
    loose.chain(missing).collect()
}
