use proptest::strategy::Strategy;
use proptest::test_runner::{Config, TestCaseResult, TestRunner};

use crate::rendezvous_pairing_properties::approver_desk::ApproverDesk;
use crate::rendezvous_pairing_properties::board_proxy::{
    BoardProxy, ProxiedNode, TunnelAnswer,
};

pub type SilentBoardDevice = ProxiedNode;

#[derive(Debug)]
pub struct SilentBoardProxy {
    proxy: BoardProxy,
}

impl SilentBoardProxy {
    pub fn start() -> Result<Self, String> {
        let proxy = BoardProxy::start(TunnelAnswer::Silence)?;
        Ok(Self { proxy })
    }

    pub fn count_board_tunnels(&self) -> Result<usize, String> {
        self.proxy.count_board_tunnels()
    }
}

impl AsRef<BoardProxy> for SilentBoardProxy {
    fn as_ref(&self) -> &BoardProxy {
        &self.proxy
    }
}

pub struct SilentDesk {
    pub proxy: SilentBoardProxy,
    pub desk: ApproverDesk<SilentBoardDevice>,
}

fn open_silent_desk_or_panic() -> SilentDesk {
    let Ok(proxy) = SilentBoardProxy::start() else {
        panic!("the silent board proxy starts");
    };
    let device = SilentBoardDevice::start(&proxy);
    let Ok(device) = device else {
        panic!("the device starts behind the proxy: {device:?}");
    };
    let desk = ApproverDesk::open_with(device);
    let Ok(desk) = desk else {
        panic!("the approver desk opens: {desk:?}");
    };
    SilentDesk { proxy, desk }
}

pub fn check_on_silent_desk<Cases, Check>(
    case_count: u32,
    cases: &Cases,
    check: Check,
) where
    Cases: Strategy,
    Check: Fn(&SilentDesk, Cases::Value) -> TestCaseResult,
{
    let silent = open_silent_desk_or_panic();
    let mut runner = TestRunner::new(Config::with_cases(case_count));
    let outcome = runner.run(cases, |drawn| check(&silent, drawn));
    assert!(outcome.is_ok(), "{outcome:?}");
}
