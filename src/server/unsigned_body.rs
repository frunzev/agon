use agon_shared::answering::ServerError;
use axum::body::Bytes;
use axum::extract::{FromRequest, Request};

use crate::server::SharedServer;

#[derive(Debug)]
pub struct UnsignedBody(pub Bytes);

impl FromRequest<SharedServer> for UnsignedBody {
    type Rejection = ServerError;

    async fn from_request(
        request: Request,
        server: &SharedServer,
    ) -> Result<Self, ServerError> {
        let bodies = server.request_bodies();
        Ok(Self(bodies.read_unsigned(request.into_body()).await?))
    }
}
