use std::path::PathBuf;

use agon_modules::agents::{
    ContainerEngine, ContainerMount, ContainerNetwork, ContainerSettings,
    MountedThing, PlaceholderMount, SandboxError, SandboxKind,
    WorkspaceMounts, wrap_in_sandbox,
};
use proptest::prelude::*;
use proptest::sample::select;

use super::container_environment::run_in_task_folder;
use super::hostile_mounts::{
    BREAKING_CHARACTERS, HostileMounts, REPOSITORIES, any_mounts_named_by,
    any_safe_name, has_breaking_character, path_from_names,
};
use super::sandbox_mount_properties::{agent_command, agent_settings};
use crate::run_agent::device::sandbox_support::{
    any_inner_command, wrap_in_container,
};

const PLAIN_HOSTILE_NAME_PATTERN: &str =
    r#"[a-z0-9 ,"'=:;$\\\t\n\réA中😀_-]{1,8}"#;

#[derive(Clone, Copy, Debug)]
enum InjectedPath {
    TaskFolder,
    GitDirectory,
    CoveredPath,
    Placeholder,
}

fn any_injected_path() -> impl Strategy<Value = InjectedPath> {
    select(vec![
        InjectedPath::TaskFolder,
        InjectedPath::GitDirectory,
        InjectedPath::CoveredPath,
        InjectedPath::Placeholder,
    ])
}

fn broken_name(prefix: &str, breaking: char, suffix: &str) -> String {
    format!("{prefix}{breaking}{suffix}")
}

fn inject(
    hostile: &HostileMounts,
    injected_path: InjectedPath,
    name: &str,
) -> (WorkspaceMounts, SandboxError) {
    let mut mounts = hostile.mounts.clone();
    let task_folder = mounts.task_folder.clone();
    match injected_path {
        InjectedPath::TaskFolder => {
            let broken = task_folder.join(name);
            mounts.task_folder.clone_from(&broken);
            (mounts, SandboxError::UnsafeWorkspaceDirectory(broken))
        }
        InjectedPath::GitDirectory => {
            let broken = path_from_names(&[name.to_owned()]).join(".git");
            mounts
                .container_mounts
                .insert(0, show_git_folder(broken.clone()));
            (mounts, SandboxError::UnsafeGitDirectory(broken))
        }
        InjectedPath::CoveredPath | InjectedPath::Placeholder => {
            let mut covered_path = task_folder.join("covered");
            let mut placeholder = PathBuf::from("/placeholders/empty");
            if matches!(injected_path, InjectedPath::CoveredPath) {
                covered_path = task_folder.join(name);
            } else {
                placeholder = placeholder.join(name);
            }
            mounts.placeholder_mounts.insert(
                0,
                PlaceholderMount {
                    covered_path: covered_path.clone(),
                    placeholder,
                },
            );
            (mounts, SandboxError::UnsafeCoveredPath(covered_path))
        }
    }
}

fn show_git_folder(git_folder: PathBuf) -> ContainerMount {
    ContainerMount {
        thing: MountedThing::Changeable(git_folder),
        seen_as: format!("{REPOSITORIES}/0/.git"),
    }
}

fn wrap_for_docker(mounts: &WorkspaceMounts) -> Result<(), SandboxError> {
    let command = agent_command(&[]);
    let settings = agent_settings(ContainerEngine::Docker);
    wrap_in_container(&settings, &command, mounts, &ContainerNetwork::Closed)
        .map(|_wrapped| ())
}

proptest! {
    #[test]
    fn test_breaks_mount_syntax_property_each_breaking_character_is_refused(
        hostile in any_mounts_named_by(any_safe_name()),
        injected_path in any_injected_path(),
        breaking in select(BREAKING_CHARACTERS.to_vec()),
        prefix in "[a-z]{0,3}",
        suffix in "[a-z]{0,3}",
    ) {
        let name = broken_name(&prefix, breaking, &suffix);
        let (mounts, expected) = inject(&hostile, injected_path, &name);

        prop_assert_eq!(wrap_for_docker(&mounts), Err(expected));
    }

    #[test]
    fn test_breaks_mount_syntax_property_newlines_never_drop_read_only(
        hostile in any_mounts_named_by(any_safe_name()),
        line_end in select(vec!["\n", "\r", "\r\n"]),
        prefix in "[a-z]{1,3}",
    ) {
        let name = format!("{prefix}{line_end}");
        let (mounts, expected) =
            inject(&hostile, InjectedPath::CoveredPath, &name);

        prop_assert_eq!(wrap_for_docker(&mounts), Err(expected));
    }

    #[test]
    fn test_breaks_mount_syntax_property_refuses_exactly_the_breaking_paths(
        hostile in any_mounts_named_by(PLAIN_HOSTILE_NAME_PATTERN.boxed()),
    ) {
        let is_refused = wrap_for_docker(&hostile.mounts).is_err();

        prop_assert_eq!(is_refused, has_breaking_character(&hostile.mounts));
    }

    #[test]
    fn test_ensure_mountable_task_folder_property_runs_before_other_checks(
        hostile in any_mounts_named_by(any_safe_name()),
        breaking in select(BREAKING_CHARACTERS.to_vec()),
        image in prop_oneof![Just(String::new()), Just("-x".to_owned())],
    ) {
        let name = broken_name("task", breaking, "");
        let (mounts, expected) =
            inject(&hostile, InjectedPath::TaskFolder, &name);
        let settings = ContainerSettings {
            engine: ContainerEngine::Podman,
            image, login: None, };

        let wrapped = wrap_in_container(
            &settings,
            &agent_command(&[]),
            &mounts,
            &ContainerNetwork::Closed,
        );

        prop_assert_eq!(wrapped, Err(expected));
    }

    #[test]
    fn test_ensure_mountable_task_folder_property_local_runs_accept_any_name(
        hostile in any_mounts_named_by(any_safe_name()),
        breaking in select(BREAKING_CHARACTERS.to_vec()),
        command in any_inner_command(),
    ) {
        let name = broken_name("task", breaking, "");
        let (mounts, _expected) =
            inject(&hostile, InjectedPath::TaskFolder, &name);
        let settings = agent_settings(ContainerEngine::Docker);

        let wrapped = wrap_in_sandbox(
            SandboxKind::LocalProcess,
            &settings,
            &command,
            &mounts,
            &ContainerNetwork::Closed,
        );

        prop_assert_eq!(wrapped, Ok(run_in_task_folder(command, &mounts)));
    }

    #[test]
    fn test_ensure_mountable_task_folder_property_names_the_exact_folder(
        task_names in proptest::collection::vec(
            PLAIN_HOSTILE_NAME_PATTERN,
            1..4,
        ),
    ) {
        let task_folder = path_from_names(&task_names);
        let mounts = WorkspaceMounts {
            project_folders: Vec::new(),
            task_folder: task_folder.clone(),
            git_directories: Vec::new(),
            placeholder_mounts: Vec::new(), container_mounts: Vec::new(), };
        prop_assume!(has_breaking_character(&mounts));

        let expected = SandboxError::UnsafeWorkspaceDirectory(task_folder);
        prop_assert_eq!(wrap_for_docker(&mounts), Err(expected));
    }

    #[test]
    fn test_ensure_mountable_git_directories_property_first_bad_is_named(
        hostile in any_mounts_named_by(any_safe_name()),
        first_breaking in select(BREAKING_CHARACTERS.to_vec()),
        second_breaking in select(BREAKING_CHARACTERS.to_vec()),
    ) {
        let mut mounts = hostile.mounts.clone();
        let first = PathBuf::from(broken_name("/first", first_breaking, ""));
        let second =
            PathBuf::from(broken_name("/second", second_breaking, ""));
        mounts.container_mounts.push(show_git_folder(first.clone()));
        mounts.container_mounts.push(show_git_folder(second));

        let expected = SandboxError::UnsafeGitDirectory(first);
        prop_assert_eq!(wrap_for_docker(&mounts), Err(expected));
    }

    #[test]
    fn test_ensure_mountable_property_only_plain_absolute_paths_are_shown(
        hostile in any_mounts_named_by(any_safe_name()),
        unsafe_path in select(vec!["", "/", "clone/.git", "/clone/../.git"]),
    ) {
        let mut mounts = hostile.mounts.clone();
        let unsafe_path = PathBuf::from(unsafe_path);
        mounts
            .container_mounts
            .insert(0, show_git_folder(unsafe_path.clone()));

        let expected = SandboxError::UnsafeGitDirectory(unsafe_path);
        prop_assert_eq!(wrap_for_docker(&mounts), Err(expected));
    }

    #[test]
    fn test_ensure_valid_image_property_is_checked_before_the_mounts(
        hostile in any_mounts_named_by(any_safe_name()),
        breaking in select(BREAKING_CHARACTERS.to_vec()),
    ) {
        let name = broken_name("clone", breaking, "");
        let (mounts, expected) =
            inject(&hostile, InjectedPath::GitDirectory, &name);
        let settings = ContainerSettings {
            engine: ContainerEngine::Docker,
            image: " ".to_owned(),
            login: None,
        };

        let wrapped = wrap_in_container(
            &settings,
            &agent_command(&[]),
            &mounts,
            &ContainerNetwork::Closed,
        );

        prop_assert_eq!(wrapped, Err(expected));
    }
}
