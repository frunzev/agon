use std::collections::BTreeMap;
use std::mem::take;

use agon_shared::answering::ServerError;
use serde::Serialize;

use super::entries::ReturnedEntry;
use super::entry_standing::{EntryStanding, compare_entry};
use crate::devices::shared::{
    BookMarks, StoredState, list_runs_without_tokens, list_workspaces,
};
use crate::workspaces::{collect_returned_access, has_two_new_keys};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SeparateWork {
    pub left_term: u64,
    pub has_known_start: bool,
    pub entries: Vec<ReturnedEntry>,
    pub set_aside: usize,
}

pub fn collect_separate_work(
    own: &StoredState,
    other: &StoredState,
) -> Result<SeparateWork, ServerError> {
    let mut work = SeparateWork::default();
    let Some(own_term) = &own.server_group.term else {
        return Ok(work);
    };
    work.left_term = own_term.number;
    let point = other.takeover_points.iter().find(|point| {
        point.left_term == own_term.number
            && point.left_server_id == own_term.server_id
    });
    let Some(point) = point else {
        return Ok(work);
    };
    work.has_known_start = true;
    let marks = &point.marks;

    work.collect(
        &marks.workspaces,
        &list_workspaces(own),
        &list_workspaces(other),
        |_, workspace| ReturnedEntry::Workspace(Box::new(workspace)),
    )?;
    work.collect(&marks.projects, &own.projects, &other.projects, {
        |_, project| ReturnedEntry::Project(Box::new(project))
    })?;
    work.collect(&marks.skills, &own.skills, &other.skills, {
        |_, skill| ReturnedEntry::Skill(Box::new(skill))
    })?;
    work.collect(&marks.rules, &own.rules, &other.rules, |_, rule| {
        ReturnedEntry::Rule(Box::new(rule))
    })?;
    work.collect(&marks.workflows, &own.workflows, &other.workflows, {
        |_, record| ReturnedEntry::Workflow(Box::new(record))
    })?;
    work.collect(&marks.tasks, &own.tasks, &other.tasks, |_, task| {
        ReturnedEntry::Task(Box::new(task))
    })?;
    work.collect(
        &marks.runs,
        &list_runs_without_tokens(own),
        &list_runs_without_tokens(other),
        |_, record| ReturnedEntry::Run(Box::new(record)),
    )?;
    work.collect(&marks.approvals, &own.approvals, &other.approvals, {
        |_, approval| ReturnedEntry::Approval(Box::new(approval))
    })?;
    work.collect(&marks.job_marks, &own.job_marks, &other.job_marks, {
        |task_id, marked_at| ReturnedEntry::JobMark {
            task_id: *task_id,
            marked_at,
        }
    })?;
    work.collect(
        &marks.requirement_reviews,
        &own.requirement_reviews,
        &other.requirement_reviews,
        |project_id, reviews| ReturnedEntry::Reviews {
            project_id: *project_id,
            reviews,
        },
    )?;

    if has_two_new_keys(own, other, &marks.access) {
        work.set_aside += take(&mut work.entries).len();
    }
    let access = collect_returned_access(own, other, &marks.access);
    for change in access {
        let access_entry = ReturnedEntry::Access(Box::new(change));
        let position = work.count_workspaces();
        work.entries.insert(position, access_entry);
    }
    Ok(work)
}

impl SeparateWork {
    fn collect<Id: Ord, Entry: Clone + Serialize>(
        &mut self,
        marks: &BookMarks<Id>,
        own: &BTreeMap<Id, Entry>,
        other: &BTreeMap<Id, Entry>,
        describe: impl Fn(&Id, Entry) -> ReturnedEntry,
    ) -> Result<(), ServerError> {
        for (id, entry) in own {
            match compare_entry(marks.get(id), entry, other.get(id))? {
                EntryStanding::Settled => {}
                EntryStanding::ChangedOnlyHere => {
                    self.entries.push(describe(id, entry.clone()));
                }
                EntryStanding::ChangedOnBothSides => self.set_aside += 1,
            }
        }
        Ok(())
    }

    fn count_workspaces(&self) -> usize {
        self.entries
            .iter()
            .take_while(|entry| matches!(entry, ReturnedEntry::Workspace(_)))
            .count()
    }
}
