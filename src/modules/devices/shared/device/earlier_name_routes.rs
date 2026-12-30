use reqwest::Method;

use super::node_error::NodeError;
use crate::devices::shared::{
    EARLIER_NAMES, EarlierNames, SealEarlierNamesRequest, SignedServerClient,
};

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
