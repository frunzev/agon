use std::fmt::Display;

pub fn describe(error: impl Display) -> String {
    error.to_string()
}
