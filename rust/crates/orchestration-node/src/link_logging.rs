use std::fmt::Display;

pub(crate) const PEERS_NOT_KNOWN: &str =
    "a listed device cannot be linked to this one";
pub(crate) const NETWORKS_NOT_WATCHED: &str =
    "the networks of this computer could not be read";
pub(crate) const PORT_NOT_READ: &str =
    "the earlier link port could not be read, another one is used";
pub(crate) const REACH_NOT_READ: &str = "the choice about other networks could \
    not be read, only this network is used";
pub(crate) const RUNNER_NOT_REACHED: &str = "a runner could not be reached";
pub(crate) const DEVICES_NOT_READ: &str =
    "the devices of the account could not be read";

pub(crate) fn log_link_failure(failure: &str, problem: &impl Display) {
    eprintln!("{failure}: {problem}");
}
