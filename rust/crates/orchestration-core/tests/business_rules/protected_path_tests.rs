use orchestration_core::protected_files::ProtectedFiles;
use orchestration_core::protected_paths::is_protected_path;
use proptest::collection::vec;
use proptest::prelude::*;

use crate::protected_files_strategies::{
    ENV_FILE_NAME, ENV_VARIANTS_PATTERN, folder_name, folder_path,
    only_patterns, sample_home,
};

proptest! {
    #[test]
    fn test_is_protected_path_property_env_file_matches_at_any_depth(
        folders in folder_path(),
        home in folder_path(),
    ) {
        let protected = ProtectedFiles::default();
        let path = format!("{folders}/{ENV_FILE_NAME}");

        prop_assert!(is_protected_path(&protected, &path, &home));
    }

    #[test]
    fn test_is_protected_path_property_env_variants_follow_the_patterns(
        folders in folder_path(),
        suffix in "[a-z]{1,8}",
    ) {
        let variant = format!("{folders}/{ENV_FILE_NAME}.{suffix}");
        let only_env_file = only_patterns(&[ENV_FILE_NAME]);
        let only_variants = only_patterns(&[ENV_VARIANTS_PATTERN]);
        let env_file = format!("{folders}/{ENV_FILE_NAME}");
        let home = sample_home();

        prop_assert!(!is_protected_path(&only_env_file, &variant, &home));
        prop_assert!(is_protected_path(&only_variants, &variant, &home));
        prop_assert!(!is_protected_path(&only_variants, &env_file, &home));
    }

    #[test]
    fn test_is_protected_path_property_names_never_match_inside_words(
        folders in folder_path(),
        prefix in "[a-z]{1,4}",
        suffix in "[a-z]{1,4}",
    ) {
        let protected = only_patterns(&[ENV_FILE_NAME]);
        let before = format!("{folders}/{prefix}{ENV_FILE_NAME}");
        let after = format!("{folders}/{ENV_FILE_NAME}{suffix}");
        let home = sample_home();

        prop_assert!(!is_protected_path(&protected, &before, &home));
        prop_assert!(!is_protected_path(&protected, &after, &home));
    }

    #[test]
    fn test_is_protected_path_property_protects_everything_inside(
        folders in folder_path(),
        inside in folder_path(),
    ) {
        let protected = only_patterns(&[ENV_FILE_NAME]);
        let path = format!("{folders}/{ENV_FILE_NAME}{inside}");

        prop_assert!(is_protected_path(&protected, &path, &sample_home()));
    }

    #[test]
    fn test_is_protected_path_property_home_patterns_match_only_under_home(
        home in folder_path().prop_filter("not the root", |home| {
            !home.is_empty()
        }),
        secret in folder_name(),
        inside in folder_path(),
    ) {
        let pattern = format!("~/.{secret}");
        let protected = ProtectedFiles { patterns: vec![pattern] };
        let under_home = format!("{home}/.{secret}{inside}");
        let elsewhere = format!("/elsewhere{home}/.{secret}{inside}");

        prop_assert!(is_protected_path(&protected, &under_home, &home));
        prop_assert!(!is_protected_path(&protected, &elsewhere, &home));
    }

    #[test]
    fn test_is_protected_path_property_absolute_patterns_match_from_root(
        folders in folder_path(),
        name in folder_name(),
    ) {
        let pattern = format!("/secrets/{name}");
        let protected = ProtectedFiles { patterns: vec![pattern] };
        let at_root = format!("/secrets/{name}{folders}");
        let deeper = format!("/deeper/secrets/{name}");
        let home = sample_home();

        prop_assert!(is_protected_path(&protected, &at_root, &home));
        prop_assert!(!is_protected_path(&protected, &deeper, &home));
    }

    #[test]
    fn test_is_protected_path_property_double_star_spans_folders(
        folders in folder_path(),
        name in folder_name(),
    ) {
        let protected = only_patterns(&["~/.config/**/token.json"]);
        let home = sample_home();
        let path = format!("{home}/.config{folders}/token.json");
        let other = format!("{home}/.config{folders}/{name}.txt");

        prop_assert!(is_protected_path(&protected, &path, &home));
        prop_assert!(!is_protected_path(&protected, &other, &home));
    }

    #[test]
    fn test_is_protected_path_property_ignores_letter_case(
        folders in folder_path(),
    ) {
        let protected = ProtectedFiles::default();
        let path = format!("{folders}/.ENV");

        prop_assert!(is_protected_path(&protected, &path, &sample_home()));
    }

    #[test]
    fn test_is_protected_path_property_empty_list_protects_nothing(
        folders in folder_path(),
        name in folder_name(),
    ) {
        let protected = ProtectedFiles { patterns: Vec::new() };
        let path = format!("{folders}/{name}");

        prop_assert!(!is_protected_path(&protected, &path, &sample_home()));
    }

    #[test]
    fn test_is_protected_path_property_never_panics_on_any_text(
        patterns in vec(any::<String>(), 0..4),
        path in any::<String>(),
        home in any::<String>(),
    ) {
        let protected = ProtectedFiles { patterns };

        let _ = is_protected_path(&protected, &path, &home);
    }
}
