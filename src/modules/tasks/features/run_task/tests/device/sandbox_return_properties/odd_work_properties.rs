use proptest::collection::vec;
use proptest::prelude::*;

use super::return_desk::{OPEN_FILE, OPEN_TEXT, ReturnDesk, StepEnd};
use crate::support::runner::support::{TestResult, to_case_error};

const ODD_CASES: u32 = 8;
const MOST_PIECES: usize = 4;

#[derive(Clone, Debug)]
enum OddPiece {
    OwnRepository { is_committed: bool },
    OldEncoding { letter: u32 },
    LockedFile,
    LockedFolder,
    LinkOutside,
}

fn any_piece() -> impl Strategy<Value = OddPiece> {
    prop_oneof![
        any::<bool>()
            .prop_map(|is_committed| OddPiece::OwnRepository { is_committed }),
        (0o300_u32..0o370).prop_map(|letter| OddPiece::OldEncoding { letter }),
        Just(OddPiece::LockedFile),
        Just(OddPiece::LockedFolder),
        Just(OddPiece::LinkOutside),
    ]
}

fn write_piece(piece: &OddPiece, place: &str) -> String {
    match piece {
        OddPiece::OwnRepository { is_committed } => {
            let committing = if *is_committed {
                "git add --all; git commit --quiet --message start"
            } else {
                "true"
            };
            format!(
                "(mkdir {place}; cd {place}; git init --quiet; \
                 echo odd > work.txt; {committing})"
            )
        }
        OddPiece::OldEncoding { letter } => {
            format!("echo odd > \"$(printf '{place}\\{letter:o}.txt')\"")
        }
        OddPiece::LockedFile => {
            format!("echo odd > {place}; chmod 000 {place}")
        }
        OddPiece::LockedFolder => format!(
            "mkdir {place}; echo odd > {place}/work.txt; chmod 000 {place}"
        ),
        OddPiece::LinkOutside => format!("ln -s /etc/hostname {place}"),
    }
}

fn leave_pieces(
    pieces: &[OddPiece],
    commits: bool,
) -> TestResult<(ReturnDesk, StepEnd)> {
    let mut desk = ReturnDesk::new(&[(OPEN_FILE, OPEN_TEXT)])?;
    let mut script = Vec::new();
    for (number, piece) in pieces.iter().enumerate() {
        script.push(write_piece(piece, &name_place(number)));
    }
    script.push(format!("echo changed > {OPEN_FILE}"));
    if commits {
        script.push(format!("git commit --quiet -m work {OPEN_FILE}"));
    }
    let end = desk.run_step(&script.join("\n"))?;
    Ok((desk, end))
}

fn name_place(number: usize) -> String {
    format!("odd-{number}")
}

proptest! {
    #![proptest_config(ProptestConfig {
        max_shrink_iters: 4,
        ..ProptestConfig::with_cases(ODD_CASES)
    })]

    #[test]
    fn test_sandbox_return_property_all_work_arrives_or_is_named(
        pieces in vec(any_piece(), 1..MOST_PIECES),
        commits in any::<bool>(),
    ) {
        let (desk, end) =
            leave_pieces(&pieces, commits).map_err(to_case_error)?;

        let changed = Some("changed\n".to_owned());
        prop_assert_eq!(
            desk.read(OPEN_FILE), changed, "{}", end.describe()
        );
        for (number, piece) in pieces.iter().enumerate() {
            let place = name_place(number);
            let work_file = match piece {
                OddPiece::LockedFile => place.clone(),
                _ => format!("{place}/work.txt"),
            };
            let has_arrived =
                desk.read(&work_file) == Some("odd\n".to_owned());
            let is_lock = matches!(
                piece,
                OddPiece::LockedFile | OddPiece::LockedFolder
            );
            prop_assert_eq!(has_arrived, is_lock, "{}", end.describe());
            prop_assert!(
                has_arrived || end.names_left_out(&place),
                "{}", end.describe()
            );
        }
    }
}
