use std::collections::BTreeMap;
use std::path::Path;
use std::{fs, io};

pub type FolderContents = BTreeMap<String, Vec<u8>>;

pub fn read_folder_contents(folder: &Path) -> io::Result<FolderContents> {
    let mut contents = FolderContents::new();
    let mut unread_folders = vec![folder.to_path_buf()];
    while let Some(unread_folder) = unread_folders.pop() {
        for entry in fs::read_dir(unread_folder)? {
            let path = entry?.path();
            if path.is_dir() {
                unread_folders.push(path);
                continue;
            }
            let name = path.strip_prefix(folder).map_err(io::Error::other)?;
            let content = fs::read(&path)?;
            contents.insert(name.to_string_lossy().into_owned(), content);
        }
    }
    Ok(contents)
}
