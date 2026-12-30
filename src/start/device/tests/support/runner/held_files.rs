use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use agon_modules::tasks::ServerError;
use agon_shared::ids::{AttachedFileId, generate_uuid};

use crate::support::runner::server_refusals::refuse;
use crate::support::runner::support::hold;

#[derive(Debug, Default)]
pub struct HeldFiles {
    contents_by_id: Mutex<BTreeMap<AttachedFileId, Vec<u8>>>,
    planted_link: Option<PlantedLink>,
}

#[derive(Debug)]
struct PlantedLink {
    place: PathBuf,
    target: PathBuf,
}

impl PlantedLink {
    fn plant(&self) -> io::Result<()> {
        if let Some(folder) = self.place.parent() {
            fs::create_dir_all(folder)?;
        }
        symlink(&self.target, &self.place)
    }
}

impl HeldFiles {
    pub fn planting_link_while_read(
        self,
        place: &Path,
        target: &Path,
    ) -> Self {
        Self {
            planted_link: Some(PlantedLink {
                place: place.to_path_buf(),
                target: target.to_path_buf(),
            }),
            ..self
        }
    }

    pub fn save(&self, file_id: AttachedFileId, contents: &[u8]) {
        hold(&self.contents_by_id).insert(file_id, contents.to_vec());
    }

    pub fn save_new(&self, contents: &[u8]) -> AttachedFileId {
        let file_id = AttachedFileId(generate_uuid());
        self.save(file_id, contents);
        file_id
    }

    pub fn read(
        &self,
        file_id: AttachedFileId,
    ) -> Result<Vec<u8>, ServerError> {
        if let Some(planted_link) = &self.planted_link {
            planted_link.plant().map_err(|_| refuse())?;
        }
        let held_contents = hold(&self.contents_by_id).get(&file_id).cloned();
        held_contents.ok_or_else(refuse)
    }
}
