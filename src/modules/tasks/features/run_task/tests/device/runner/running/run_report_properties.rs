use agon_modules::tasks::report_step_failure;
use agon_shared::ids::RunId;
use proptest::prelude::*;
use tokio::runtime::Runtime;
use uuid::Uuid;

use crate::support::runner::event_queries::failure_reasons;
use crate::support::runner::executor_support::{RUN_NUMBER, STEP_NAME};
use crate::support::runner::fake_server::FakeServer;

const SECRET_ENDING: &str = "[A-Za-z0-9]{20,40}";

proptest! {
    #[test]
    fn test_report_step_failure_property_a_secret_in_the_reason_is_hidden(
        before in "[a-z:/ ]{0,20}",
        opening in "ghp_|gho_|github_pat_|sk-ant-",
        ending in SECRET_ENDING,
        after in "([ @:/'][a-z ]{0,20})?",
    ) {
        let server = FakeServer::with_queue(Vec::new());
        let run_id = RunId(Uuid::from_u128(RUN_NUMBER));
        let reason = format!("{before}{opening}{ending}{after}");

        let reporting =
            report_step_failure(&server, run_id, STEP_NAME, &reason);
        Runtime::new()?.block_on(reporting);

        let shown_reason = format!("{before}{opening}••••••••{after}");
        let reported_reasons = failure_reasons(&server.events_of(run_id));
        prop_assert_eq!(reported_reasons, [shown_reason]);
    }
}
