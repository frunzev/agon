pub const GIT_DIRECTORY_NAME: &str = ".git";

#[must_use]
pub fn is_git_data(repository_path: &str) -> bool {
    repository_path
        .split('/')
        .next()
        .is_some_and(|first| first.eq_ignore_ascii_case(GIT_DIRECTORY_NAME))
}
