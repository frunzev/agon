use agon_shared::answering::ServerError;
use serde::Serialize;

use crate::devices::shared::mark_entry;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum EntryStanding {
    Settled,
    ChangedOnlyHere,
    ChangedOnBothSides,
}

pub(super) fn compare_entry(
    earlier_mark: Option<&String>,
    own: &impl Serialize,
    other: Option<&impl Serialize>,
) -> Result<EntryStanding, ServerError> {
    let own_mark = mark_entry(own)?;
    let other_mark = other.map(mark_entry).transpose()?;
    if other_mark.as_ref() == Some(&own_mark)
        || earlier_mark == Some(&own_mark)
    {
        return Ok(EntryStanding::Settled);
    }
    if other_mark.as_ref() == earlier_mark {
        return Ok(EntryStanding::ChangedOnlyHere);
    }
    Ok(EntryStanding::ChangedOnBothSides)
}
