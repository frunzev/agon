use proptest::prelude::*;

use super::return_desk::{
    HIDDEN_NAME, OPEN_FILE, OPEN_TEXT, REPOSITORY, ReturnDesk,
};
use crate::support::runner::support::{TestResult, to_case_error};

const NAMING_CASES: u32 = 8;
const LOOKING_EVERYWHERE: &str = "git cat-file --batch-all-objects --batch\n\
     git log --patch --all\n\
     find . -type l -exec readlink {} \\;\n\
     grep -rha . . ";

#[derive(Clone, Copy, Debug)]
enum Naming {
    StagedFile,
    StagedLink,
    CommittedFile,
    CommittedThenRemoved,
}

fn any_naming() -> impl Strategy<Value = Naming> {
    prop_oneof![
        Just(Naming::StagedFile),
        Just(Naming::StagedLink),
        Just(Naming::CommittedFile),
        Just(Naming::CommittedThenRemoved),
    ]
}

fn write_naming(naming: Naming, name: &str) -> String {
    let mode = match naming {
        Naming::StagedLink => "120000",
        _ => "100644",
    };
    let mut steps = vec![
        format!("object=$(git rev-parse HEAD:{HIDDEN_NAME})"),
        format!("git update-index --add --cacheinfo {mode},$object,{name}"),
        format!("git update-index --skip-worktree {name}"),
    ];
    let commits =
        matches!(naming, Naming::CommittedFile | Naming::CommittedThenRemoved);
    if commits {
        steps.push("git commit --quiet --message note".to_owned());
    }
    if matches!(naming, Naming::CommittedThenRemoved) {
        steps.push(format!("git update-index --force-remove {name}"));
    }
    steps.push(format!("echo changed > {OPEN_FILE}"));
    steps.join("\n")
}

fn name_hidden_contents(
    naming: Naming,
    name: &str,
    secret: &str,
) -> TestResult<(ReturnDesk, [String; 2], bool)> {
    let files = [(HIDDEN_NAME, secret), (OPEN_FILE, OPEN_TEXT)];
    let mut desk = ReturnDesk::new(&files)?;
    let first = desk.run_step(&write_naming(naming, name))?;
    let second = desk.run_step(LOOKING_EVERYWHERE)?;
    let is_named = first.names_left_out(&format!("{REPOSITORY}/{name} "));
    Ok((desk, [first.output, second.output], is_named))
}

proptest! {
    #![proptest_config(ProptestConfig {
        max_shrink_iters: 2,
        ..ProptestConfig::with_cases(NAMING_CASES)
    })]

    #[test]
    fn test_sandbox_return_property_a_hidden_file_has_no_other_name(
        naming in any_naming(),
        name in "[a-z]{3,8}\\.txt",
        secret in "[a-zA-Z0-9]{16,32}",
    ) {
        prop_assume!(name != OPEN_FILE);

        let (desk, outputs, is_named) =
            name_hidden_contents(naming, &name, &secret)
                .map_err(to_case_error)?;

        for output in outputs {
            prop_assert!(!output.contains(&secret), "{}", output);
        }
        let own_entry = desk.worktree.join(&name);
        prop_assert!(own_entry.symlink_metadata().is_err());
        prop_assert_eq!(desk.read(HIDDEN_NAME), Some(secret));
        let changed = Some("changed\n".to_owned());
        prop_assert_eq!(desk.read(OPEN_FILE), changed);
        let stays_in_tree =
            !matches!(naming, Naming::CommittedThenRemoved);
        prop_assert_eq!(is_named, stays_in_tree);
    }
}
