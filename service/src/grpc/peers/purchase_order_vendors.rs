use std::collections::HashMap;

use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;
use zerpto_proto::order::v1::{
    purchase_orders_client::PurchaseOrdersClient, BatchGetPurchaseOrdersRequest,
};

use super::{Peer, PeerClients};

/// The vendor of each of the tenant's purchase orders among `order_ids` (no
/// duplicates), from order. An id the tenant does not have is left out.
///
/// # Errors
///
/// `503 order_unavailable`.
pub async fn purchase_order_vendors(
    ctx: &AppContext,
    tenant_id: Uuid,
    order_ids: &[Uuid],
) -> Result<HashMap<Uuid, Uuid>, Problem> {
    // The most ids the contract takes in one call.
    const BATCH: usize = 100;

    let mut found = HashMap::new();
    if order_ids.is_empty() {
        return Ok(found);
    }
    let mut client = PurchaseOrdersClient::new(PeerClients::require(ctx, Peer::Order)?.order);
    for batch in order_ids.chunks(BATCH) {
        let reply = client
            .batch_get_purchase_orders(BatchGetPurchaseOrdersRequest {
                tenant_id: tenant_id.to_string(),
                purchase_order_ids: batch.iter().map(Uuid::to_string).collect(),
            })
            .await
            .map_err(|status| Peer::Order.failed(&status))?
            .into_inner();
        for order in reply.purchase_orders {
            found.insert(
                Peer::Order.uuid(&order.purchase_order_id)?,
                Peer::Order.uuid(&order.vendor_id)?,
            );
        }
    }
    Ok(found)
}
