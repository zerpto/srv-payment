use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;

use super::{CheckedDraft, Funding, NewPayment, PaymentError};
use crate::{grpc::peers, models::merge_shares};

impl NewPayment {
    /// Asks the peers what a draft is made of: the tenant's currency (IAM),
    /// the vendor (partner), `paid_via` (accounting), the purchase order
    /// (order) and the bills (invoicing). Call it with no transaction open.
    ///
    /// # Errors
    ///
    /// `503` when a peer cannot answer. `Ok(Err(..))` says why the draft is
    /// refused.
    pub async fn check_draft(
        self,
        ctx: &AppContext,
        tenant_id: Uuid,
    ) -> Result<Result<CheckedDraft, PaymentError>, Problem> {
        let tenant = peers::tenant(ctx, tenant_id).await?;
        if self.currency != tenant.base_currency {
            return Ok(Err(PaymentError::CurrencyMismatch));
        }
        if !peers::vendor_active(ctx, tenant_id, self.vendor_id).await? {
            return Ok(Err(PaymentError::UnknownVendor));
        }
        match self.funding {
            Funding::CashAccount(id) => {
                if !peers::cash_account(ctx, tenant_id, id)
                    .await?
                    .is_some_and(|cash| cash.usable)
                {
                    return Ok(Err(PaymentError::UnknownCashAccount));
                }
            }
            Funding::CreditCard(id) => {
                let Some(card) = peers::credit_card(ctx, tenant_id, id)
                    .await?
                    .filter(|card| card.accepts_postings)
                else {
                    return Ok(Err(PaymentError::UnknownCreditCard));
                };
                if !card.active {
                    return Ok(Err(PaymentError::CreditCardArchived));
                }
            }
        }
        if let Some(order_id) = self.purchase_order_id {
            let vendors = peers::purchase_order_vendors(ctx, tenant_id, &[order_id]).await?;
            match vendors.get(&order_id) {
                None => return Ok(Err(PaymentError::UnknownPurchaseOrder)),
                Some(vendor_id) if *vendor_id != self.vendor_id => {
                    return Ok(Err(PaymentError::VendorMismatch))
                }
                Some(_) => {}
            }
        }
        let shares = merge_shares(&self.allocations);
        let ids: Vec<Uuid> = shares.iter().map(|share| share.invoice_id).collect();
        let bills = peers::vendor_bills(ctx, tenant_id, &ids).await?;
        for share in &shares {
            let Some(bill) = bills.get(&share.invoice_id) else {
                return Ok(Err(PaymentError::UnknownInvoice));
            };
            if bill.party_id != self.vendor_id {
                return Ok(Err(PaymentError::VendorMismatch));
            }
            if bill.currency != self.currency {
                return Ok(Err(PaymentError::CurrencyMismatch));
            }
        }
        Ok(Ok(CheckedDraft { new: self, shares }))
    }
}
