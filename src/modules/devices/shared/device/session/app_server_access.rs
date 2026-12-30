use std::sync::{Arc, PoisonError, RwLockWriteGuard};

use super::device_session::DeviceSession;
#[cfg(feature = "server")]
use crate::devices::shared::HostedAppServer;
use crate::devices::shared::{
    AppServerRecord, DeviceFiles, Node, NodeError, OwnServerRoute, PeerDialer,
    ServerAddress, ServerClient, ServerGroup, ServerGroupView,
    check_server_group, keep_proven_group, order_server_addresses,
};

impl Node {
    pub fn app_server(&self) -> Result<ServerClient, NodeError> {
        let app_server = self
            .app_server
            .read()
            .unwrap_or_else(PoisonError::into_inner);
        app_server.clone().ok_or(NodeError::NoAppServer)
    }

    pub fn find_current_server_address(
        &self,
    ) -> Result<ServerAddress, NodeError> {
        let recorded = self.app_server()?.address().clone();
        let server_group = self.device_files.load_server_group()?;
        let ordered =
            order_server_addresses(&recorded, server_group.as_ref(), None);
        ordered.into_iter().next().ok_or(NodeError::NoAppServer)
    }

    pub fn connect_to_server(
        &self,
        address: &ServerAddress,
    ) -> Result<ServerClient, NodeError> {
        ServerClient::connect(address, &self.server_dialer)
    }

    pub fn remember_app_server(
        &self,
        server: &ServerClient,
    ) -> Result<(), NodeError> {
        let record = AppServerRecord {
            server_address: server.address().to_string(),
        };
        self.device_files.save_app_server(&record)?;
        self.reconnect_app_server()
    }

    pub fn remember_server_group(
        &self,
        server_group: &ServerGroup,
    ) -> Result<(), NodeError> {
        check_server_group(server_group)?;
        let stored_group = self.device_files.load_server_group()?;
        if stored_group.as_ref() == Some(server_group) {
            return Ok(());
        }
        let stored_term = stored_group.unwrap_or_default().term_number();
        let seen_term = stored_term.max(server_group.term_number());
        self.device_files.raise_highest_term(seen_term)?;
        self.device_files.save_server_group(server_group)?;
        self.reconnect_app_server()
    }

    pub async fn refresh_server_group(
        &self,
        session: &DeviceSession,
    ) -> Result<ServerGroupView, NodeError> {
        let answered = session.client().read_server_group().await?;
        let _account_update = self.lock_account_updates().await;
        self.require_current_identity(session)?;
        let record = self.trusted_devices.read()?;
        let group = keep_proven_group(&record, answered.group)?;
        self.remember_server_group(&group)?;
        Ok(ServerGroupView { group, ..answered })
    }

    pub(crate) fn reconnect_app_server(&self) -> Result<(), NodeError> {
        let own_server = describe_own_server_route(self);
        let app_server = connect_recorded_server(
            &self.device_files,
            &self.server_dialer,
            own_server.as_ref(),
        )?;
        *self.write_app_server() = app_server;
        Ok(())
    }

    pub(crate) fn write_app_server(
        &self,
    ) -> RwLockWriteGuard<'_, Option<ServerClient>> {
        self.app_server
            .write()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

pub fn connect_recorded_server(
    device_files: &DeviceFiles,
    dialer: &Arc<PeerDialer>,
    own_server: Option<&OwnServerRoute>,
) -> Result<Option<ServerClient>, NodeError> {
    let Some(record) = device_files.load_app_server()? else {
        return Ok(None);
    };
    let primary = ServerAddress::parse(&record.server_address)?;
    let server_group = device_files.load_server_group()?;
    let ordered =
        order_server_addresses(&primary, server_group.as_ref(), own_server);
    dialer.know_servers(&ordered);
    let client = ServerClient::connect_in_order(&primary, &ordered, dialer)?;
    Ok(Some(client))
}

#[cfg(feature = "server")]
fn describe_own_server_route(node: &Node) -> Option<OwnServerRoute> {
    let hosted_slot = node.lock_hosted_app_server();
    hosted_slot.as_ref().map(HostedAppServer::own_route)
}

#[cfg(not(feature = "server"))]
fn describe_own_server_route(_node: &Node) -> Option<OwnServerRoute> {
    None
}
