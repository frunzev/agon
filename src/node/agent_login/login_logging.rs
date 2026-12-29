use crate::node_error::NodeError;

pub(super) fn log_unsettled_login(problem: &NodeError) {
    eprintln!("the folder of an ended login was not settled: {problem}");
}
