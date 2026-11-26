use serde::Deserialize;

/// The `settings.peers` block: the gRPC addresses of the peers this service
/// asks. IAM's address is zerpto-core's `settings.iam.url` (`IAM_GRPC_URL`).
#[derive(Debug, Clone, Default, Deserialize)]
pub struct PeerSettings {
    /// `PARTNER_GRPC_URL`.
    #[serde(default)]
    pub partner_url: String,
    /// `ACCOUNTING_GRPC_URL`.
    #[serde(default)]
    pub accounting_url: String,
    /// `ORDER_GRPC_URL`.
    #[serde(default)]
    pub order_url: String,
    /// `INVOICING_GRPC_URL`.
    #[serde(default)]
    pub invoicing_url: String,
}
