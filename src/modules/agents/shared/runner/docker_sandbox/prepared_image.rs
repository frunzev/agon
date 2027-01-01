use super::sandbox_error::SandboxError;

const OPTION_PREFIX: char = '-';
const USUAL_REGISTRY: &str = "docker.io/";
const USUAL_OWNER: &str = "library/";
const FOLDER_SEPARATOR: char = '/';
const TAG_SEPARATOR: char = ':';
const USUAL_TAG: &str = "latest";

pub fn ensure_valid_image(image: &str) -> Result<(), SandboxError> {
    let is_valid = !image.is_empty()
        && !image.starts_with(OPTION_PREFIX)
        && !image.chars().any(char::is_whitespace);
    if !is_valid {
        return Err(SandboxError::InvalidImage(image.to_string()));
    }
    Ok(())
}

#[must_use]
pub fn holds_template(printed_templates: &str, image: &str) -> bool {
    let wanted_name = complete_name(image);
    printed_templates
        .lines()
        .any(|template| complete_name(template.trim()) == wanted_name)
}

fn complete_name(image: &str) -> String {
    let name = image.strip_prefix(USUAL_REGISTRY).unwrap_or(image);
    let name = name.strip_prefix(USUAL_OWNER).unwrap_or(name);
    let last_part = name.rsplit(FOLDER_SEPARATOR).next().unwrap_or(name);
    if last_part.contains(TAG_SEPARATOR) {
        return name.to_owned();
    }
    format!("{name}{TAG_SEPARATOR}{USUAL_TAG}")
}
