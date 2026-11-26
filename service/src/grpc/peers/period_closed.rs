use chrono::NaiveDate;
use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;
use zerpto_proto::accounting::v1::{
    periods_client::PeriodsClient, GetPeriodForDateRequest, PeriodStatus,
};

use super::{Peer, PeerClients};

/// Whether the tenant's accounting period of `date` refuses postings, from
/// accounting. Asked before a payment is written, for an early answer; the
/// journal call checks again.
///
/// # Errors
///
/// `503 accounting_unavailable`.
pub async fn period_closed(
    ctx: &AppContext,
    tenant_id: Uuid,
    date: NaiveDate,
) -> Result<bool, Problem> {
    let mut client = PeriodsClient::new(PeerClients::require(ctx, Peer::Accounting)?.accounting);
    let reply = client
        .get_period_for_date(GetPeriodForDateRequest {
            tenant_id: tenant_id.to_string(),
            date: date.format("%Y-%m-%d").to_string(),
        })
        .await
        .map_err(|status| Peer::Accounting.failed(&status))?
        .into_inner();
    match reply.status() {
        PeriodStatus::Open => Ok(false),
        PeriodStatus::Closed => Ok(true),
        PeriodStatus::Unspecified => Err(Peer::Accounting.broken("no period status")),
    }
}
