use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;
use zerpto_proto::partner::v1::{vendors_client::VendorsClient, GetVendorRequest, VendorStatus};

use super::{Peer, PeerClients};

/// Whether the tenant has this vendor and it can take new documents, from
/// partner. An archived or unknown vendor is `false` (`unknown_vendor`).
///
/// # Errors
///
/// `503 partner_unavailable`.
pub async fn vendor_active(
    ctx: &AppContext,
    tenant_id: Uuid,
    vendor_id: Uuid,
) -> Result<bool, Problem> {
    let mut client = VendorsClient::new(PeerClients::require(ctx, Peer::Partner)?.partner);
    let reply = client
        .get_vendor(GetVendorRequest {
            tenant_id: tenant_id.to_string(),
            vendor_id: vendor_id.to_string(),
        })
        .await
        .map_err(|status| Peer::Partner.failed(&status))?
        .into_inner();
    match reply.status() {
        VendorStatus::Unspecified => Err(Peer::Partner.broken("no vendor status")),
        VendorStatus::Active => Ok(true),
        VendorStatus::Archived | VendorStatus::NotFound => Ok(false),
    }
}
