use orchestration_p2p::board_retry::BOARD_RETRY_PAUSES;

use crate::rendezvous_pairing_properties::board_proxy::{
    BoardProxy, ProxiedNode, TunnelAnswer,
};

pub type ProxiedDevice = ProxiedNode;

#[derive(Debug)]
pub struct RefusingProxy {
    proxy: BoardProxy,
}

impl RefusingProxy {
    pub fn start() -> Result<Self, String> {
        let proxy = BoardProxy::start(TunnelAnswer::Refusal)?;
        Ok(Self { proxy })
    }

    pub fn count_board_attempts(&self) -> Result<usize, String> {
        self.proxy.count_board_tunnels()
    }
}

impl AsRef<BoardProxy> for RefusingProxy {
    fn as_ref(&self) -> &BoardProxy {
        &self.proxy
    }
}

pub fn count_attempts_per_publish() -> usize {
    BOARD_RETRY_PAUSES.len() + 1
}
