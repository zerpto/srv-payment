use std::collections::HashMap;

use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;
use zerpto_proto::invoicing::v1::{
    customer_invoices_client::CustomerInvoicesClient, BatchGetCustomerInvoicesRequest,
    CustomerInvoiceStatus,
};

use super::{Peer, PeerClients, PeerInvoice};

/// The tenant's customer invoices among `invoice_ids` (no duplicates), from
/// invoicing. An id the tenant does not have is left out.
///
/// # Errors
///
/// `503 invoicing_unavailable`.
pub async fn customer_invoices(
    ctx: &AppContext,
    tenant_id: Uuid,
    invoice_ids: &[Uuid],
) -> Result<HashMap<Uuid, PeerInvoice>, Problem> {
    // The most ids the contract takes in one call.
    const BATCH: usize = 500;

    let mut found = HashMap::new();
    if invoice_ids.is_empty() {
        return Ok(found);
    }
    let mut client =
        CustomerInvoicesClient::new(PeerClients::require(ctx, Peer::Invoicing)?.invoicing);
    for batch in invoice_ids.chunks(BATCH) {
        let reply = client
            .batch_get_customer_invoices(BatchGetCustomerInvoicesRequest {
                tenant_id: tenant_id.to_string(),
                invoice_ids: batch.iter().map(Uuid::to_string).collect(),
            })
            .await
            .map_err(|status| Peer::Invoicing.failed(&status))?
            .into_inner();
        for invoice in reply.invoices {
            let status = invoice.status();
            if status == CustomerInvoiceStatus::Unspecified {
                return Err(Peer::Invoicing.broken("no invoice status"));
            }
            found.insert(
                Peer::Invoicing.uuid(&invoice.invoice_id)?,
                PeerInvoice {
                    party_id: Peer::Invoicing.uuid(&invoice.customer_id)?,
                    payable: matches!(
                        status,
                        CustomerInvoiceStatus::Posted | CustomerInvoiceStatus::PartiallyPaid
                    ),
                    amount_due: Peer::Invoicing.decimal(&invoice.amount_due)?,
                    currency: invoice.currency,
                },
            );
        }
    }
    Ok(found)
}
