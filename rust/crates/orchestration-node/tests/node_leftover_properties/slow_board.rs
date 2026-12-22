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
