use std::collections::BTreeMap;
use std::sync::PoisonError;

use agon_shared::ids::RunId;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{DeviceFiles, read_device_record, write_json_file};
use crate::devices::shared::{NodeError, SignedWorkProblem};

pub(super) const NEWEST_WORK_FILE_NAME: &str = "newest-signed-work.json";
const NEWEST_WORK_RECORD_NAME: &str = "newest signed work";
const MOST_REMEMBERED_RUNS: usize = 500;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignedWork {
    pub domain: &'static str,
    pub kind: &'static str,
    pub name: String,
    pub id: Uuid,
    pub signed_at: DateTime<Utc>,
    pub kept_by_run: Option<RunId>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct NewestWork {
    signed_at: BTreeMap<String, DateTime<Utc>>,
    kept_by_runs: Vec<KeptVersion>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct KeptVersion {
    run_id: RunId,
    signed_at: DateTime<Utc>,
}

impl NewestWork {
    fn admit(&mut self, work: &SignedWork) -> Result<(), SignedWorkProblem> {
        let key = format!("{} {}", work.domain, work.id);
        let kept_version = work.kept_by_run.map(|run_id| KeptVersion {
            run_id,
            signed_at: work.signed_at,
        });
        let is_kept = kept_version
            .as_ref()
            .is_some_and(|version| self.kept_by_runs.contains(version));
        let newest = self.signed_at.get(&key).copied();
        let is_older = newest.is_some_and(|newest| work.signed_at < newest);
        if is_older && !is_kept {
            return Err(SignedWorkProblem::Outdated {
                kind: work.kind,
                name: work.name.clone(),
            });
        }

        if !is_older {
            self.signed_at.insert(key, work.signed_at);
        }
        if let Some(version) = kept_version.filter(|_| !is_kept) {
            self.kept_by_runs.push(version);
        }
        let excess =
            self.kept_by_runs.len().saturating_sub(MOST_REMEMBERED_RUNS);
        self.kept_by_runs.drain(..excess);
        Ok(())
    }
}

impl DeviceFiles {
    pub fn admit_signed_work(
        &self,
        signed_work: &[SignedWork],
    ) -> Result<(), NodeError> {
        let _own_turn = self
            .newest_work_turn
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let path = self.data_directory.join(NEWEST_WORK_FILE_NAME);
        let known: Option<NewestWork> =
            read_device_record(&path, NEWEST_WORK_RECORD_NAME)?;
        let known = known.unwrap_or_default();
        let mut newest = known.clone();
        for work in signed_work {
            newest.admit(work)?;
        }
        if newest == known {
            return Ok(());
        }
        write_json_file(&path, &newest)
    }
}
