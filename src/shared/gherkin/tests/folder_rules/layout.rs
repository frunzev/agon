pub const MODULES: [&str; 6] = [
    "agents",
    "devices",
    "projects",
    "tasks",
    "workflows",
    "workspaces",
];
pub const OLD_FOLDERS: [&str; 12] = [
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
pub const SCREENS: &str = "ui";
pub const SCREEN_FILES: [&str; 4] =
    ["app.dart", "main.dart", "features", "shared"];
pub const MAIN_WINDOW: &str = "main_window";
pub const SCREEN_API: &str = "api.dart";
pub const PACKAGE_FILES: [&str; 2] = ["Cargo.toml", "lib.rs"];
pub const NEEDED_ENTRIES: [&str; 3] = ["api.rs", "features", "shared"];
pub const TEST_FOLDER: &str = "tests";
pub const FEATURE_API: &str = "api.rs";
pub const FEATURE_PARTS: [&str; 3] = ["rules", "server", "device"];
pub const PLACES: [&str; 3] = ["modules", "shared", "start"];
pub const START_PARTS: [&str; 2] = ["server", "device"];
pub const START_FOLDERS: [(&str, &str); 6] = [
    ("device", "bin"),
    ("device", "commands"),
    ("device", "ffi"),
    ("device", "machine_setup"),
    ("device", TEST_FOLDER),
    ("server", TEST_FOLDER),
];
pub const SHARED_PACKAGES: [&str; 2] = ["gherkin", "secure_enclave"];

pub fn find_wrong_places(entries: &[&str]) -> Vec<String> {
    find_differences(entries, &PLACES, &[])
}

pub fn find_wrong_modules(entries: &[&str]) -> Vec<String> {
    let needed = [&PACKAGE_FILES[..], &MODULES, &[SCREENS]].concat();
    find_differences(entries, &needed, &[])
}

pub fn find_wrong_screen_files(entries: &[&str]) -> Vec<String> {
    find_differences(entries, &SCREEN_FILES, &[])
}

pub fn find_wrong_screen_areas(entries: &[&str]) -> Vec<String> {
    let needed = [&MODULES[..], &[MAIN_WINDOW]].concat();
    find_differences(entries, &needed, &[])
}

pub fn find_wrong_screen_features(
    entries: &[&str],
    features: &[&str],
) -> Vec<String> {
    let allowed = [features, &["shared"]].concat();
    find_differences(entries, &[SCREEN_API], &allowed)
}

pub fn find_wrong_entries(entries: &[&str]) -> Vec<String> {
    find_differences(entries, &NEEDED_ENTRIES, &[TEST_FOLDER])
}

pub fn is_extra_test_folder(path: &str) -> bool {
    let parts: Vec<&str> = path.split('/').collect();
    let is_known = matches!(
        parts[..],
        ["modules", _, _] | ["modules", _, "features", _, _]
    );
    parts.last() == Some(&TEST_FOLDER) && !is_known
}

pub fn find_wrong_start_parts(entries: &[&str]) -> Vec<String> {
    find_differences(entries, &START_PARTS, &[])
}

pub fn find_wrong_start_folders(part: &str, folders: &[&str]) -> Vec<String> {
    list_others(folders, |folder| START_FOLDERS.contains(&(part, folder)))
}

pub fn find_wrong_shared_entries(entries: &[&str]) -> Vec<String> {
    let mut wrong = list_others(entries, |entry| {
        SHARED_PACKAGES.contains(&entry) || !has_a_place(entry)
    });
    wrong.extend(list_missing(entries, &SHARED_PACKAGES));
    wrong
}

fn has_a_place(entry: &str) -> bool {
    MODULES.contains(&entry)
        || PLACES.contains(&entry)
        || OLD_FOLDERS.contains(&entry)
}

pub fn find_wrong_feature_entries(
    feature: &str,
    entries: &[&str],
) -> Vec<String> {
    let requirement = format!("{feature}.feature");
    let needed = [FEATURE_API, &requirement, TEST_FOLDER];
    let mut wrong = list_others(entries, |entry| {
        let part = entry.strip_suffix(".rs").unwrap_or(entry);
        needed.contains(&entry) || FEATURE_PARTS.contains(&part)
    });
    wrong.extend(list_missing(entries, &needed));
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

fn find_differences(
    entries: &[&str],
    needed: &[&str],
    allowed: &[&str],
) -> Vec<String> {
    let mut wrong = list_others(entries, |entry| {
        needed.contains(&entry) || allowed.contains(&entry)
    });
    wrong.extend(list_missing(entries, needed));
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
