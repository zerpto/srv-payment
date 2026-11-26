use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// What a vendor payment paid of each bill, ported from the monolith's
/// `ap_payment_allocations`. `ap_invoice_id` is an invoicing record, a plain
/// UUID with no foreign key.
///
/// Unlike the monolith, allocations are never merged: each one is booked by its
/// own journal entry (source: the allocation's id), so applying more to a bill
/// later makes a new row and a payment can have several rows for one bill.
/// `draft` rows belong to a draft payment and book nothing; `pending` rows are
/// being booked; `booked` rows carry their `journal_entry_id`.
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        let db = m.get_connection();
        db.execute_unprepared(
            "CREATE TABLE ap_payment_allocations (
                created_at timestamptz NOT NULL DEFAULT now(),
                updated_at timestamptz NOT NULL DEFAULT now(),
                id uuid PRIMARY KEY,
                ap_payment_id uuid NOT NULL REFERENCES ap_payments (id) ON DELETE CASCADE,
                ap_invoice_id uuid NOT NULL,
                amount numeric(19, 2) NOT NULL CHECK (amount > 0),
                allocated_on date NOT NULL,
                status varchar NOT NULL CHECK (status IN ('draft', 'pending', 'booked')),
                cause varchar NOT NULL CHECK (cause IN ('posting', 'manual', 'down_payment')),
                journal_entry_id uuid NULL,
                CHECK ((status = 'booked') = (journal_entry_id IS NOT NULL))
            )",
        )
        .await?;
        db.execute_unprepared(
            "CREATE INDEX idx_ap_payment_allocations_payment ON ap_payment_allocations (ap_payment_id, ap_invoice_id)",
        )
        .await?;
        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        m.get_connection()
            .execute_unprepared("DROP TABLE IF EXISTS ap_payment_allocations")
            .await?;
        Ok(())
    }
}
