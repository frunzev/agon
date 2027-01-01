use std::path::{Component, Path};

use super::SandboxCopyError;
use super::plain_git::PlainGit;
use super::rules::{ChangedEntry, EntryFacts, EntryRefusal, find_refusal};
use super::sandbox_knowledge::SandboxKnowledge;
use crate::projects::HiddenFiles;

const LONGEST_LINK: usize = 4096;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Target {
    Files,
    History,
}

#[derive(Debug)]
pub(super) struct EntryJudge<'copy> {
    pub(super) git: &'copy PlainGit<'copy>,
    pub(super) hidden_files: &'copy HiddenFiles,
    pub(super) knowledge: &'copy SandboxKnowledge,
}

impl EntryJudge<'_> {
    pub(super) async fn find_refusal(
        &self,
        entry: &ChangedEntry,
        target: Target,
    ) -> Result<Option<EntryRefusal>, SandboxCopyError> {
        if !has_plain_name(&entry.path) {
            return Ok(Some(EntryRefusal::UnreadableName));
        }
        let has_known_contents = self.knowledge.has_object(&entry.new_object);
        let link_target = if entry.is_link() && has_known_contents {
            self.read_link_target(&entry.new_object).await?
        } else {
            None
        };
        let is_hidden = self.hidden_files.hides(&entry.path);
        let facts = EntryFacts {
            is_hidden,
            belongs_to_the_person: is_hidden
                && self.belongs_to_the_person(&entry.path, target).await?,
            has_known_contents,
            link_target: link_target.as_deref(),
        };
        Ok(find_refusal(entry, facts))
    }

    async fn belongs_to_the_person(
        &self,
        path: &str,
        target: Target,
    ) -> Result<bool, SandboxCopyError> {
        let own_file = self.git.worktree.folder.join(path);
        let Ok(facts) = own_file.symlink_metadata() else {
            return Ok(false);
        };
        let Some(brought) = self.knowledge.find_hidden_file(path) else {
            return Ok(true);
        };
        if target == Target::History {
            return Ok(false);
        }
        if !facts.is_file() {
            return Ok(true);
        }
        let hashing = ["hash-object", "--", path];
        Ok(self.git.read(&hashing).await? != brought)
    }

    async fn read_link_target(
        &self,
        object: &str,
    ) -> Result<Option<String>, SandboxCopyError> {
        let size = self.git.read(&["cat-file", "-s", object]).await?;
        let is_short =
            size.parse().is_ok_and(|size: usize| size <= LONGEST_LINK);
        if !is_short {
            return Ok(None);
        }
        let reading = ["cat-file", "blob", object];
        let target = self.git.run(&reading, &[]).await?;
        Ok(String::from_utf8(target).ok())
    }
}

fn has_plain_name(path: &str) -> bool {
    let is_readable = !path.contains(char::REPLACEMENT_CHARACTER);
    let mut components = Path::new(path).components();
    is_readable
        && components
            .all(|component| matches!(component, Component::Normal(_)))
}
