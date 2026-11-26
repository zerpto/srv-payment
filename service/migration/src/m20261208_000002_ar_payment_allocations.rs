use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// What a customer payment paid of each invoice, ported from the monolith's
/// `ar_payment_allocations`. `ar_payment_id` is this service's own table;
/// `ar_invoice_id` is an invoicing record, a plain UUID with no foreign key. A
/// payment has one allocation per invoice.
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        let db = m.get_connection();
        db.execute_unprepared(
            "CREATE TABLE ar_payment_allocations (
                created_at timestamptz NOT NULL DEFAULT now(),
                updated_at timestamptz NOT NULL DEFAULT now(),
                id uuid PRIMARY KEY,
                ar_payment_id uuid NOT NULL REFERENCES ar_payments (id) ON DELETE CASCADE,
                ar_invoice_id uuid NOT NULL,
                amount numeric(19, 2) NOT NULL CHECK (amount > 0)
            )",
        )
        .await?;
        db.execute_unprepared(
            "CREATE UNIQUE INDEX idx_ar_payment_allocations_payment_id_invoice_id ON ar_payment_allocations (ar_payment_id, ar_invoice_id)",
        )
        .await?;
        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        m.get_connection()
            .execute_unprepared("DROP TABLE IF EXISTS ar_payment_allocations")
            .await?;
        Ok(())
    }
}
