const SHOWN_SETTINGS: [(&str, &[&str]); 4] = [
    (
        "core",
        &[
            "autocrlf",
            "bare",
            "eol",
            "filemode",
            "ignorecase",
            "logallrefupdates",
            "precomposeunicode",
            "repositoryformatversion",
            "symlinks",
        ],
    ),
    ("extensions", &["objectformat", "refstorage"]),
    ("remote", &["fetch", ADDRESS_NAME]),
    ("branch", &["merge", "remote"]),
];
const ADDRESS_NAME: &str = "url";
const SHOWN_ADDRESS_KINDS: [&str; 3] = ["https://", "http://", "ssh://git@"];
const HIDDEN_ADDRESS: &str = "https://not-in-the-sandbox.invalid";
const LINE_CONTINUATION: char = '\\';
const VALUE_SEPARATOR: char = '=';
const SECTION_MARKS: [char; 2] = ['[', ']'];

#[must_use]
pub fn disguise_configuration(configuration: &str) -> String {
    let mut shown = String::new();
    let mut section = "";
    let mut goes_on = false;
    for line in configuration.lines().map(str::trim) {
        let continues_other_line = goes_on;
        goes_on = line.ends_with(LINE_CONTINUATION);
        if continues_other_line || goes_on {
            continue;
        }
        if line.starts_with(SECTION_MARKS) {
            section = line.trim_matches(SECTION_MARKS);
            if !find_shown_names(section).is_empty() {
                shown.push_str(line);
                shown.push('\n');
            }
        } else if let Some(setting) = disguise_setting(section, line) {
            shown.push_str(&setting);
        }
    }
    shown
}

fn find_shown_names(section: &str) -> &'static [&'static str] {
    let kind = section.split_whitespace().next().unwrap_or_default();
    SHOWN_SETTINGS
        .iter()
        .find(|(shown_kind, _names)| *shown_kind == kind)
        .map_or(&[], |(_shown_kind, names)| *names)
}

fn disguise_setting(section: &str, line: &str) -> Option<String> {
    let (name, value) = line.split_once(VALUE_SEPARATOR)?;
    let name = name.trim().to_ascii_lowercase();
    let value = value.trim();
    if !find_shown_names(section).contains(&name.as_str()) {
        return None;
    }
    if name == ADDRESS_NAME && !is_shown_address(value) {
        return Some(format!("\t{name} = {HIDDEN_ADDRESS}\n"));
    }
    Some(format!("\t{name} = {value}\n"))
}

fn is_shown_address(address: &str) -> bool {
    SHOWN_ADDRESS_KINDS.iter().any(|kind| {
        address
            .strip_prefix(kind)
            .is_some_and(|place| !place.contains('@'))
    })
}
