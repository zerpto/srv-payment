use async_trait::async_trait;
use axum::Router as AxumRouter;
use loco_rs::{
    app::{AppContext, Initializer},
    Result,
};

use crate::grpc::peers::PeerClients;

/// Registers the gRPC clients of this service's peers.
pub struct PeerClientsInitializer;

#[async_trait]
impl Initializer for PeerClientsInitializer {
    fn name(&self) -> String {
        "peer-clients".to_string()
    }

    async fn after_routes(&self, router: AxumRouter, ctx: &AppContext) -> Result<AxumRouter> {
        ctx.shared_store.insert(PeerClients::build(ctx)?);
        Ok(router)
    }
}
