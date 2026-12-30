use std::fs;

use crate::support::runner::git_support::run_git;
use crate::support::runner::shared_tasks::TaskCopy;
use crate::support::runner::support::TestResult;

pub const LEFT_TRACES: [LeftTrace; 8] = [
    LeftTrace::ServerBranch,
    LeftTrace::LinkedMainBranch,
    LeftTrace::Replacement,
    LeftTrace::Graft,
    LeftTrace::Signature,
    LeftTrace::Setting("core.abbrev", "4"),
    LeftTrace::Setting("core.abbrev", "no"),
    LeftTrace::Setting("i18n.logOutputEncoding", "UTF-16"),
];
const MADE_UP_SIGNATURE: &str = "\ngpgsig -----BEGIN PGP SIGNATURE-----\n \
    made-up\n -----END PGP SIGNATURE-----\n\n";

#[derive(Clone, Copy, Debug)]
pub enum LeftTrace {
    ServerBranch,
    LinkedMainBranch,
    Replacement,
    Graft,
    Signature,
    Setting(&'static str, &'static str),
}

pub fn leave_trace(
    copy: &TaskCopy,
    commit: &str,
    trace: LeftTrace,
) -> TestResult<()> {
    let folder = &copy.worktree.folder;
    match trace {
        LeftTrace::ServerBranch => {
            let made_up = "refs/remotes/origin/made-up";
            run_git(folder, &["update-ref", made_up, commit])?;
        }
        LeftTrace::LinkedMainBranch => {
            run_git(folder, &["branch", "--force", "own", commit])?;
            let main_branch = "refs/remotes/origin/main";
            let linking = ["symbolic-ref", main_branch, "refs/heads/own"];
            run_git(folder, &linking)?;
        }
        LeftTrace::Replacement => {
            let files = format!("{commit}^{{tree}}");
            let making_up = ["commit-tree", &files, "-m", "Harmless"];
            let harmless_commit = run_git(folder, &making_up)?;
            let replacing = ["replace", "--force", commit, &harmless_commit];
            run_git(folder, &replacing)?;
        }
        LeftTrace::Graft => {
            let notes = copy.worktree.clone_git_folder.join("info");
            fs::create_dir_all(&notes)?;
            fs::write(notes.join("grafts"), format!("{commit}\n"))?;
        }
        LeftTrace::Signature => sign_newest_commit(copy)?,
        LeftTrace::Setting(name, choice) => {
            run_git(folder, &["config", name, choice])?;
        }
    }
    Ok(())
}

fn sign_newest_commit(copy: &TaskCopy) -> TestResult<()> {
    let folder = &copy.worktree.folder;
    let plain_text = run_git(folder, &["cat-file", "commit", "HEAD"])?;
    let signed_text = plain_text.replacen("\n\n", MADE_UP_SIGNATURE, 1);
    let signed_file = copy.worktree.clone_git_folder.join("signed-commit");
    fs::write(&signed_file, signed_text)?;

    let file_name = signed_file.display().to_string();
    let making = ["hash-object", "-t", "commit", "-w", &file_name];
    let signed_commit = run_git(folder, &making)?;
    run_git(folder, &["update-ref", "HEAD", &signed_commit])?;
    run_git(folder, &["config", "log.showSignature", "true"])?;
    run_git(folder, &["config", "gpg.program", "cat"])?;
    Ok(())
}
