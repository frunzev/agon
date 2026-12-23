use std::path::Path;

pub fn temporary_path(path_inside_temporary_folder: &str) -> String {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(path_inside_temporary_folder);
    path.display().to_string()
}
