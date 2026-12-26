use orchestration_node::live_link_messages::{
    FileAnswer, FileRequest, RunnerMessage,
};
use proptest::prelude::*;

use crate::runner_bridge_properties::file_host_fixture::{
    MAIN_BRANCH, ODD_BRANCH, file_host,
};
use crate::runner_bridge_properties::file_host_steps::{
    ask_raw, own_repository, repository_of,
};
use crate::runner_bridge_properties::file_requests::refusal_reason;
use crate::support::test_device::fail;

const FILE_CASES: u32 = 1;
const NAME_PATTERN: &str = "[a-z][a-z0-9-]{0,8}";
const OUTSIDE_PROJECT: &str = "is not part of the project";
const STRANGER_ADDRESS: &str = "local.test/acme/stranger";

proptest! {
    #![proptest_config(ProptestConfig::with_cases(FILE_CASES))]

    #[test]
    fn test_answer_file_request_property_another_repository_is_refused(
        name in NAME_PATTERN,
    ) {
        let host = file_host().map_err(fail)?;
        let address = format!("{STRANGER_ADDRESS}-{name}");
        let request = FileRequest::ListBranches {
            repository: repository_of(host, &address).map_err(fail)?,
        };

        let answer =
            ask_raw(host, host.client_secret, request).map_err(fail)?;

        let reason = refusal_reason(answer)?;
        prop_assert!(reason.contains(OUTSIDE_PROJECT), "{}", reason);
    }

    #[test]
    fn test_read_cached_clone_property_lists_the_pushed_branches(
        _seed in any::<u8>(),
    ) {
        let host = file_host().map_err(fail)?;
        let request = FileRequest::ListBranches {
            repository: own_repository(host).map_err(fail)?,
        };

        let answer =
            ask_raw(host, host.client_secret, request).map_err(fail)?;

        let RunnerMessage::Answered {
            answer: FileAnswer::Branches { branches },
        } = answer
        else {
            return Err(fail(format!("{answer:?}")));
        };
        prop_assert!(branches.branches.contains(&MAIN_BRANCH.to_owned()));
        prop_assert!(branches.branches.contains(&ODD_BRANCH.to_owned()));
    }
}
