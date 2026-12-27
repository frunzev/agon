use crate::node_error::NodeError;

pub(super) fn log_unread_logins(problem: &NodeError) {
    eprintln!("the logins of the agents could not be read: {problem}");
}
