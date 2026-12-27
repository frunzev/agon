use std::collections::BTreeSet;

use orchestration_core::device::{Device, DeviceRole};
use orchestration_core::identifiers::WorkspaceId;
use proptest::collection::btree_set;
use proptest::prelude::*;
use uuid::Uuid;

use crate::support::file_reader_samples::{ReaderShape, build_device};
use crate::support::test_device::fail;

const WORKSPACE_NUMBERS: u128 = 4;
const MOST_WORKSPACES: usize = 4;
const TRUSTED_CLIENT_SHAPE: ReaderShape = ReaderShape {
    role: DeviceRole::Client,
    revoked: false,
    in_workspace: true,
    signs_address: true,
};

pub fn workspace_numbers() -> impl Strategy<Value = BTreeSet<u128>> {
    btree_set(0..WORKSPACE_NUMBERS, 0..MOST_WORKSPACES)
}

pub fn put_into(mut device: Device, numbers: &BTreeSet<u128>) -> Device {
    let workspaces = numbers.iter().map(|number| Uuid::from_u128(*number));
    device.workspaces = workspaces.map(WorkspaceId).collect();
    device
}

pub fn build_client_in(
    numbers: &BTreeSet<u128>,
    seed: u8,
) -> Result<Device, TestCaseError> {
    let client = build_device(TRUSTED_CLIENT_SHAPE, seed).map_err(fail)?;
    Ok(put_into(client, numbers))
}
