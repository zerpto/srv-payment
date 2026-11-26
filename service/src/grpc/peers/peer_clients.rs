use loco_rs::{app::AppContext, Error, Result};
use tonic::transport::Channel;
use zerpto_core::{helpers, http::problem::Problem, iam::IamSettings, settings::CoreSettings};

use super::{Peer, PeerSettings};

/// One lazy gRPC channel per peer, built at boot and kept in
/// `ctx.shared_store`.
#[derive(Debug, Clone)]
pub struct PeerClients {
    pub iam: Channel,
    pub partner: Channel,
    pub accounting: Channel,
    pub order: Channel,
    pub invoicing: Channel,
}

impl PeerClients {
    /// Builds the channels from config. Nothing connects until the first call.
    ///
    /// # Errors
    ///
    /// When an address is missing or invalid.
    pub fn build(ctx: &AppContext) -> Result<Self> {
        let iam = IamSettings::load(ctx)?;
        let peers: PeerSettings = CoreSettings::section(ctx, "peers")?;
        let channel = |setting: &str, url: &str| {
            if url.trim().is_empty() {
                return Err(Error::string(&format!("settings.{setting} is not set")));
            }
            helpers::channel(url)
        };
        Ok(Self {
            iam: channel("iam.url", &iam.url)?,
            partner: channel("peers.partner_url", &peers.partner_url)?,
            accounting: channel("peers.accounting_url", &peers.accounting_url)?,
            order: channel("peers.order_url", &peers.order_url)?,
            invoicing: channel("peers.invoicing_url", &peers.invoicing_url)?,
        })
    }

    /// Registers the channels in `ctx.shared_store` unless they already are
    /// (a task runs without the server's initializers).
    ///
    /// # Errors
    ///
    /// As [`PeerClients::build`].
    pub fn ensure(ctx: &AppContext) -> Result<()> {
        if !ctx.shared_store.contains::<Self>() {
            ctx.shared_store.insert(Self::build(ctx)?);
        }
        Ok(())
    }

    /// The channels registered at boot, for a call to `peer`.
    ///
    /// # Errors
    ///
    /// The peer's `503` when none are registered.
    pub fn require(ctx: &AppContext, peer: Peer) -> std::result::Result<Self, Problem> {
        ctx.shared_store.get::<Self>().ok_or_else(|| {
            tracing::error!(
                "no PeerClients registered; add the `PeerClientsInitializer` initializer"
            );
            peer.unavailable()
        })
    }
}
