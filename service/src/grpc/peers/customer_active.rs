use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;
use zerpto_proto::partner::v1::{
    customers_client::CustomersClient, CustomerStatus, GetCustomerRequest,
};

use super::{Peer, PeerClients};

/// Whether the tenant has this customer and it can take new documents, from
/// partner. An archived or unknown customer is `false` (`unknown_customer`).
///
/// # Errors
///
/// `503 partner_unavailable`.
pub async fn customer_active(
    ctx: &AppContext,
    tenant_id: Uuid,
    customer_id: Uuid,
) -> Result<bool, Problem> {
    let mut client = CustomersClient::new(PeerClients::require(ctx, Peer::Partner)?.partner);
    let reply = client
        .get_customer(GetCustomerRequest {
            tenant_id: tenant_id.to_string(),
            customer_id: customer_id.to_string(),
        })
        .await
        .map_err(|status| Peer::Partner.failed(&status))?
        .into_inner();
    match reply.status() {
        CustomerStatus::Unspecified => Err(Peer::Partner.broken("no customer status")),
        CustomerStatus::Active => Ok(true),
        CustomerStatus::Archived | CustomerStatus::NotFound => Ok(false),
    }
}
