use orchestration_api::earlier_names::{
    EarlierNames, SealEarlierNamesRequest,
};
use orchestration_api::routes::EARLIER_NAMES;
use reqwest::Method;

use super::signed_server_client::SignedServerClient;
use crate::node_error::NodeError;

impl SignedServerClient<'_> {
    pub async fn list_earlier_names(&self) -> Result<EarlierNames, NodeError> {
        self.fetch(EARLIER_NAMES).await
    }

    pub async fn seal_earlier_names(
        &self,
        request: &SealEarlierNamesRequest,
    ) -> Result<(), NodeError> {
        self.submit(Method::PUT, EARLIER_NAMES, request).await
    }
}
