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
pub const PACKAGE_FILES: [&str; 2] = ["Cargo.toml", "lib.rs"];
pub const NEEDED_ENTRIES: [&str; 3] = ["api.rs", "features", "shared"];
pub const TEST_FOLDER: &str = "tests";
pub const FEATURE_API: &str = "api.rs";
pub const FEATURE_PARTS: [&str; 3] = ["rules", "server", "device"];
const PLACES: [&str; 3] = ["modules", "shared", "start"];

pub fn find_wrong_places(entries: &[&str]) -> Vec<String> {
    list_others(entries, |entry| {
        PLACES.contains(&entry) || PARTS_BEFORE_THE_SPLIT.contains(&entry)
    })
}

pub fn find_wrong_modules(entries: &[&str]) -> Vec<String> {
    list_others(entries, |entry| {
        MODULES.contains(&entry) || PACKAGE_FILES.contains(&entry)
    })
}

pub fn find_wrong_entries(entries: &[&str]) -> Vec<String> {
    let mut wrong = list_others(entries, |entry| {
        NEEDED_ENTRIES.contains(&entry) || entry == TEST_FOLDER
    });
    wrong.extend(list_missing(entries, &NEEDED_ENTRIES));
    wrong
}

pub fn find_wrong_feature_entries(
    feature: &str,
    entries: &[&str],
) -> Vec<String> {
    let requirement = format!("{feature}.feature");
    let mut wrong = list_others(entries, |entry| {
        let part = entry.strip_suffix(".rs").unwrap_or(entry);
        [FEATURE_API, TEST_FOLDER, &requirement].contains(&entry)
            || FEATURE_PARTS.contains(&part)
    });
    wrong.extend(list_missing(entries, &[FEATURE_API]));
    wrong.extend(
        FEATURE_PARTS
            .iter()
            .map(|part| (part, format!("{part}.rs")))
            .filter(|(part, file)| {
                entries.contains(part) && entries.contains(&file.as_str())
            })
            .map(|(part, file)| format!("{file} beside {part}/")),
    );
    wrong
}

fn list_others(
    entries: &[&str],
    is_known: impl Fn(&str) -> bool,
) -> Vec<String> {
    entries
        .iter()
        .filter(|entry| !is_known(entry))
        .map(|entry| (*entry).to_owned())
        .collect()
}

fn list_missing(entries: &[&str], needed: &[&str]) -> Vec<String> {
    needed
        .iter()
        .filter(|name| !entries.contains(name))
        .map(|name| format!("no {name}"))
        .collect()
}
