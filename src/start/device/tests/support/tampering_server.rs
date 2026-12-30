use std::future::IntoFuture;
use std::sync::Arc;

use agon_modules::devices::build_router;
use agon_shared::clock::Clock;
use agon_shared::encryption::RequestReceiver;
use axum::Router;
use serde_json::Value;
use tempfile::TempDir;
use tokio::runtime::Runtime;

use crate::support::local_app_server::{
    build_create_account_command_for, open_on_loopback,
};
use crate::support::server_opening::read_setup_code_in;

#[derive(Debug)]
pub struct TamperingServer<Tampering> {
    pub address: String,
    pub tampering: Tampering,
    _serving_runtime: Runtime,
    data_directory: TempDir,
}

impl<Tampering> TamperingServer<Tampering> {
    pub fn serve(
        tampering: Tampering,
        clock: Arc<dyn Clock>,
        wrap_router: impl FnOnce(Router) -> Router,
    ) -> Result<Self, String> {
        let opened = open_on_loopback(clock)?;
        let router = wrap_router(build_router(
            Arc::new(opened.server),
            RequestReceiver::WebServer,
        ));
        let serving = axum::serve(opened.listener, router).into_future();
        opened.runtime.spawn(serving);
        Ok(Self {
            address: opened.address,
            tampering,
            _serving_runtime: opened.runtime,
            data_directory: opened.data_directory,
        })
    }

    pub fn read_setup_code(&self) -> Result<String, String> {
        read_setup_code_in(self.data_directory.path())
    }

    pub fn build_create_account_command(&self) -> Result<Value, String> {
        let data_directory = self.data_directory.path();
        build_create_account_command_for(&self.address, data_directory)
    }
}
