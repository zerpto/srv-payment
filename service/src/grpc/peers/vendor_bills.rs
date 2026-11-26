use std::collections::HashMap;

use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;
use zerpto_proto::invoicing::v1::{
    vendor_bills_client::VendorBillsClient, BatchGetVendorBillsRequest, VendorBillStatus,
};

use super::{Peer, PeerClients, PeerInvoice};

/// The tenant's vendor bills among `bill_ids` (no duplicates), from
/// invoicing. An id the tenant does not have is left out.
///
/// # Errors
///
/// `503 invoicing_unavailable`.
pub async fn vendor_bills(
    ctx: &AppContext,
    tenant_id: Uuid,
    bill_ids: &[Uuid],
) -> Result<HashMap<Uuid, PeerInvoice>, Problem> {
    // The most ids the contract takes in one call.
    const BATCH: usize = 500;

    let mut found = HashMap::new();
    if bill_ids.is_empty() {
        return Ok(found);
    }
    let mut client = VendorBillsClient::new(PeerClients::require(ctx, Peer::Invoicing)?.invoicing);
    for batch in bill_ids.chunks(BATCH) {
        let reply = client
            .batch_get_vendor_bills(BatchGetVendorBillsRequest {
                tenant_id: tenant_id.to_string(),
                bill_ids: batch.iter().map(Uuid::to_string).collect(),
            })
            .await
            .map_err(|status| Peer::Invoicing.failed(&status))?
            .into_inner();
        for bill in reply.bills {
            let status = bill.status();
            if status == VendorBillStatus::Unspecified {
                return Err(Peer::Invoicing.broken("no bill status"));
            }
            found.insert(
                Peer::Invoicing.uuid(&bill.bill_id)?,
                PeerInvoice {
                    party_id: Peer::Invoicing.uuid(&bill.vendor_id)?,
                    payable: matches!(
                        status,
                        VendorBillStatus::Posted | VendorBillStatus::PartiallyPaid
                    ),
                    amount_due: Peer::Invoicing.decimal(&bill.amount_due)?,
                    currency: bill.currency,
                },
            );
        }
    }
    Ok(found)
}
