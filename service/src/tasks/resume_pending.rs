use async_trait::async_trait;
use loco_rs::{
    prelude::*,
    task::{Task, TaskInfo, Vars},
};

use crate::{
    grpc::peers::PeerClients,
    models::{
        ap_payments, ar_payments, down_payment_applications,
        ledger::{self, Table},
    },
};

/// How many rows of each table one run looks at.
const BATCH: u64 = 100;

/// `cargo loco task payment:resume` finishes pending payment changes.
///
/// These are the changes left pending by a lost answer from accounting or a crash (a customer payment in `posting`, a
/// vendor payment change, a down payment application), by sending their
/// stored journal calls again. Accounting books nothing twice. Scheduled every
/// five minutes in `config/*.yaml`; a failure is logged and retried next run.
pub struct ResumePending;

#[async_trait]
impl Task for ResumePending {
    fn task(&self) -> TaskInfo {
        TaskInfo {
            name: "payment:resume".to_string(),
            detail: "Finish payment changes whose journal calls got no answer.".to_string(),
        }
    }

    async fn run(&self, ctx: &AppContext, _vars: &Vars) -> Result<()> {
        PeerClients::ensure(ctx)?;
        let mut finished = 0_usize;
        let mut failed = 0_usize;
        for (tenant_id, id) in ledger::due(&ctx.db, Table::ArPayments, BATCH).await? {
            match ar_payments::Model::resume(ctx, tenant_id, id).await {
                Ok(_) => finished += 1,
                Err(problem) => {
                    failed += 1;
                    tracing::warn!(%id, ?problem, "customer payment still pending");
                }
            }
        }
        for (tenant_id, id) in ledger::due(&ctx.db, Table::ApPayments, BATCH).await? {
            match ap_payments::Model::resume(ctx, tenant_id, id).await {
                Ok(_) => finished += 1,
                Err(problem) => {
                    failed += 1;
                    tracing::warn!(%id, ?problem, "vendor payment change still pending");
                }
            }
        }
        for (tenant_id, id) in ledger::due(&ctx.db, Table::DownPaymentApplications, BATCH).await? {
            match down_payment_applications::Model::resume(ctx, tenant_id, id).await {
                Ok(_) => finished += 1,
                Err(problem) => {
                    failed += 1;
                    tracing::warn!(%id, ?problem, "down payment application still pending");
                }
            }
        }
        tracing::info!(finished, failed, "payment:resume done");
        Ok(())
    }
}
