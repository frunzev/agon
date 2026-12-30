use crate::devices::NodeError;

pub fn log_unread_logins(problem: &NodeError) {
    eprintln!("the logins of the agents could not be read: {problem}");
}
