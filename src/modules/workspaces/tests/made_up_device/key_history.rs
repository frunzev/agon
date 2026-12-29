use agon_shared::encryption::{SecurityError, WorkspaceKeyChain};
use proptest::prelude::TestCaseError;

pub fn change_key_often(
    change_count: usize,
) -> Result<Vec<WorkspaceKeyChain>, TestCaseError> {
    let fail =
        |problem: SecurityError| TestCaseError::fail(problem.to_string());
    let mut chains = vec![WorkspaceKeyChain::begin().map_err(fail)?];
    for change in 0..change_count {
        chains.push(chains[change].renew().map_err(fail)?);
    }
    Ok(chains)
}
