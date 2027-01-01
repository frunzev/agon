use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Default)]
pub(super) struct SandboxKnowledge {
    objects: BTreeSet<String>,
    brought_hidden_files: BTreeMap<String, String>,
}

impl SandboxKnowledge {
    pub(super) fn of_listing(listing: &[u8]) -> Self {
        let listing = String::from_utf8_lossy(listing);
        Self {
            objects: listing.lines().map(str::to_owned).collect(),
            brought_hidden_files: BTreeMap::new(),
        }
    }

    pub(super) fn add_objects(&mut self, names: Vec<String>) {
        self.objects.extend(names);
    }

    pub(super) fn has_object(&self, name: &str) -> bool {
        self.objects.contains(name)
    }

    pub(super) fn remember_hidden_file(&mut self, path: &str, object: &str) {
        let object = object.to_owned();
        self.brought_hidden_files.insert(path.to_owned(), object);
    }

    pub(super) fn find_hidden_file(&self, path: &str) -> Option<&str> {
        self.brought_hidden_files.get(path).map(String::as_str)
    }
}
