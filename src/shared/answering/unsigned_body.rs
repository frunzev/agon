use std::sync::Arc;

use axum::body::Bytes;
use axum::extract::{FromRequest, Request};

use super::server_desk::ServerDesk;
use super::server_error::ServerError;

#[derive(Debug)]
pub struct UnsignedBody(pub Bytes);

impl<Desk: ServerDesk> FromRequest<Arc<Desk>> for UnsignedBody {
    type Rejection = ServerError;

    async fn from_request(
        request: Request,
        server: &Arc<Desk>,
    ) -> Result<Self, ServerError> {
        let bodies = server.request_bodies();
        Ok(Self(bodies.read_unsigned(request.into_body()).await?))
    }
}
