use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;
use zerpto_proto::accounting::v1::ControlAccountRole;

use super::PaymentError;
use crate::grpc::peers;

/// The tenant's Accounts Payable and Vendor Advances accounts, in that order,
/// or the refusal naming the one that is missing.
///
/// # Errors
///
/// `503` when accounting cannot answer.
pub(super) async fn allocation_accounts(
    ctx: &AppContext,
    tenant_id: Uuid,
) -> Result<Result<(Uuid, Uuid), PaymentError>, Problem> {
    let control = peers::control_accounts(
        ctx,
        tenant_id,
        &[
            ControlAccountRole::AccountsPayable,
            ControlAccountRole::VendorAdvances,
        ],
    )
    .await?;
    let Some(payable) = control.get(ControlAccountRole::AccountsPayable) else {
        return Ok(Err(PaymentError::PayableAccountMissing));
    };
    let Some(advance) = control.get(ControlAccountRole::VendorAdvances) else {
        return Ok(Err(PaymentError::AdvanceAccountMissing));
    };
    Ok(Ok((payable, advance)))
}
