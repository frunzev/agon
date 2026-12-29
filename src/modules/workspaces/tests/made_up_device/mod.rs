mod desk;
mod records;
mod samples;

pub use desk::{MadeUpDesk, SHARED_SKILL, describe_workspace, wait_for};
pub use records::ListedDevice;
pub use samples::{
    chain_at, describe_device, fail, hand_chain, new_identity,
    workspace_number,
};
