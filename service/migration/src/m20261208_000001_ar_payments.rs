use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Customer payments (AR), ported from the monolith's `ar_payments` (with
/// `bank_account_id` already renamed `cash_account_id`). `customer_id` and
/// `cash_account_id` are other services' records (partner, accounting): plain
/// UUIDs with no foreign key, as is `journal_entry_id` (accounting).
///
/// `posting` is a payment whose journal entry was asked of accounting and is
/// not yet known to be booked; `pending_*` hold that request until it is
/// (`models::ledger`). Only `posted` payments are shown by the API.
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        let db = m.get_connection();
        db.execute_unprepared(
            "CREATE TABLE ar_payments (
                created_at timestamptz NOT NULL DEFAULT now(),
                updated_at timestamptz NOT NULL DEFAULT now(),
                id uuid PRIMARY KEY,
                tenant_id uuid NOT NULL,
                customer_id uuid NOT NULL,
                cash_account_id uuid NOT NULL,
                payment_date date NOT NULL,
                currency varchar NOT NULL,
                amount numeric(19, 2) NOT NULL CHECK (amount > 0),
                method varchar NOT NULL,
                reference varchar NULL,
                status varchar NOT NULL CHECK (status IN ('posting', 'posted')),
                journal_entry_id uuid NULL,
                pending_request jsonb NULL,
                pending_attempt uuid NULL,
                pending_claimed_until timestamptz NULL,
                CHECK ((status = 'posting') = (pending_request IS NOT NULL))
            )",
        )
        .await?;
        db.execute_unprepared(
            "CREATE INDEX idx_ar_payments_tenant_created ON ar_payments (tenant_id, created_at, id)",
        )
        .await?;
        db.execute_unprepared(
            "CREATE INDEX idx_ar_payments_tenant_customer ON ar_payments (tenant_id, customer_id)",
        )
        .await?;
        db.execute_unprepared(
            "CREATE INDEX idx_ar_payments_pending ON ar_payments (pending_claimed_until) WHERE pending_request IS NOT NULL",
        )
        .await?;
        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        m.get_connection()
            .execute_unprepared("DROP TABLE IF EXISTS ar_payments")
            .await?;
        Ok(())
    }
}
