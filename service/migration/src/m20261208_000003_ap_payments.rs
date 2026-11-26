use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Vendor payments (AP), ported from the monolith's `ap_payments` (with its
/// later `status` and `cash_account_id` changes folded in). `vendor_id`,
/// `cash_account_id`, `credit_card_id`, `purchase_order_id` and the journal
/// entry ids are other services' records (partner, accounting, order): plain
/// UUIDs with no foreign key. Exactly one of `cash_account_id` and
/// `credit_card_id` is set (`paid_via`).
///
/// `pending_*` hold a journal request asked of accounting that is not yet
/// known to be booked (`models::ledger`); while it is set nothing else may
/// change the payment.
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        let db = m.get_connection();
        db.execute_unprepared(
            "CREATE TABLE ap_payments (
                created_at timestamptz NOT NULL DEFAULT now(),
                updated_at timestamptz NOT NULL DEFAULT now(),
                id uuid PRIMARY KEY,
                tenant_id uuid NOT NULL,
                vendor_id uuid NOT NULL,
                cash_account_id uuid NULL,
                credit_card_id uuid NULL,
                purchase_order_id uuid NULL,
                payment_date date NOT NULL,
                currency varchar NOT NULL,
                amount numeric(19, 2) NOT NULL CHECK (amount > 0),
                method varchar NULL,
                reference varchar NULL,
                status varchar NOT NULL CHECK (status IN ('draft', 'posted', 'cancelled', 'void')),
                journal_entry_id uuid NULL,
                reversal_journal_entry_id uuid NULL,
                voided_on date NULL,
                pending_request jsonb NULL,
                pending_attempt uuid NULL,
                pending_claimed_until timestamptz NULL,
                CHECK ((cash_account_id IS NULL) <> (credit_card_id IS NULL))
            )",
        )
        .await?;
        db.execute_unprepared(
            "CREATE INDEX idx_ap_payments_tenant_created ON ap_payments (tenant_id, created_at, id)",
        )
        .await?;
        db.execute_unprepared(
            "CREATE INDEX idx_ap_payments_tenant_vendor ON ap_payments (tenant_id, vendor_id)",
        )
        .await?;
        // Down payments are looked up by order.
        db.execute_unprepared(
            "CREATE INDEX idx_ap_payments_purchase_order_id ON ap_payments (purchase_order_id)",
        )
        .await?;
        db.execute_unprepared(
            "CREATE INDEX idx_ap_payments_pending ON ap_payments (pending_claimed_until) WHERE pending_request IS NOT NULL",
        )
        .await?;
        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        m.get_connection()
            .execute_unprepared("DROP TABLE IF EXISTS ap_payments")
            .await?;
        Ok(())
    }
}
