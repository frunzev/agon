use serde_json::Value;

use crate::support::answer_changing_server::AnswerChangingServer;
use crate::support::json_text::read_text;
use crate::support::pairing_steps::{
    approve_into_first_workspace, join_at_address,
};
use crate::support::test_device::TestDevice;

#[derive(Debug)]
pub struct TamperedDesk {
    pub server: AnswerChangingServer,
    pub approver: TestDevice,
    pub account: Value,
}

#[derive(Debug)]
pub struct WaitingJoin {
    pub session: Value,
    pub joiner: TestDevice,
}

impl TamperedDesk {
    pub fn open() -> Result<Self, String> {
        let server = AnswerChangingServer::start()?;
        let approver = TestDevice::start()?;
        let account = approver.run(&server.build_create_account_command()?)?;
        Ok(Self {
            server,
            approver,
            account,
        })
    }

    pub fn start_join(&self) -> Result<WaitingJoin, String> {
        let session = self
            .approver
            .run(&serde_json::json!({ "command": "start_pairing" }))?;
        let joiner = TestDevice::start()?;
        let display_code = read_text(&session, "/display_code")?;
        join_at_address(&joiner, &self.server.address, &display_code)?;
        Ok(WaitingJoin { session, joiner })
    }

    pub fn approve(&self, waiting: &WaitingJoin) -> Result<Value, String> {
        approve_into_first_workspace(
            &self.approver,
            &waiting.session,
            &self.account,
        )
    }
}

pub fn open_tampered_desk_or_panic() -> TamperedDesk {
    match TamperedDesk::open() {
        Ok(desk) => desk,
        Err(problem) => panic!("the tampered desk opens: {problem}"),
    }
}
