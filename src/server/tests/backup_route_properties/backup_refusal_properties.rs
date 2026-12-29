use axum::http::StatusCode;
use orchestration_api::routes::SERVER_GROUP;
use orchestration_api::server_group::ServerGroupView;
use orchestration_core::server_group::ServerStanding;
use proptest::prelude::*;

use crate::server_group_fixtures::{
    GroupFixture, copy_to_backup, start_group,
};
use crate::test_client::block_on;

const ROUTE_CASES: u32 = 6;

fn start_copied_group() -> Result<GroupFixture, TestCaseError> {
    let fixture = block_on(start_group());
    block_on(copy_to_backup(&fixture))
        .map_err(|problem| TestCaseError::fail(problem.to_string()))?;
    Ok(fixture)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(ROUTE_CASES))]

    #[test]
    fn test_refuse_on_backup_property_a_backup_answers_the_group_view(
        query_value in "[a-z0-9]{0,8}",
    ) {
        let fixture = start_copied_group()?;
        let path = if query_value.is_empty() {
            SERVER_GROUP.to_owned()
        } else {
            format!("{SERVER_GROUP}?seen={query_value}")
        };

        let answer =
            block_on(fixture.backup.get(&fixture.account.owner, &path));

        prop_assert_eq!(answer.status, StatusCode::OK);
        let view: ServerGroupView = answer.json();
        prop_assert_eq!(view.standing, ServerStanding::Backup);
    }
}
