use std::thread;
use std::time::Duration;

use proptest::prop_assert;
use proptest::test_runner::TestCaseError;

use crate::hosting_properties::backup_group::BackupGroup;

const SAMPLE_PAUSE: Duration = Duration::from_millis(300);

pub fn sample_revisions_across_writes(
    group: &BackupGroup,
    write_count: usize,
    sample_count: usize,
    read_revision: impl Fn() -> Result<u64, String>,
) -> Result<Vec<u64>, String> {
    let mut revisions: Vec<u64> = Vec::new();
    for _ in 0..write_count {
        group.write_and_wait_for_copy()?;
        for _ in 0..sample_count {
            revisions.push(read_revision()?);
            thread::sleep(SAMPLE_PAUSE);
        }
    }
    Ok(revisions)
}

pub fn check_revisions_never_fall(
    revisions: &[u64],
) -> Result<(), TestCaseError> {
    for pair in revisions.windows(2) {
        prop_assert!(pair[0] <= pair[1], "{revisions:?}");
    }
    Ok(())
}
