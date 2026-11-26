use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// One `VendorPayments/ApplyDownPayments` call per bill (`ap_invoice_id`, an
/// invoicing record with no foreign key): the key that makes the call safe to
/// retry. New in this service; the monolith applied down payments inside the
/// bill's own transaction. `pending` holds the journal requests until every
/// allocation is booked; `applied` keeps the answer, returned again to a
/// repeated call.
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        let db = m.get_connection();
        db.execute_unprepared(
            "CREATE TABLE down_payment_applications (
                created_at timestamptz NOT NULL DEFAULT now(),
                updated_at timestamptz NOT NULL DEFAULT now(),
                id uuid PRIMARY KEY,
                tenant_id uuid NOT NULL,
                ap_invoice_id uuid NOT NULL,
                vendor_id uuid NOT NULL,
                status varchar NOT NULL CHECK (status IN ('pending', 'applied')),
                request jsonb NOT NULL,
                response jsonb NULL,
                pending_attempt uuid NULL,
                pending_claimed_until timestamptz NULL,
                CHECK ((status = 'applied') = (response IS NOT NULL))
            )",
        )
        .await?;
        db.execute_unprepared(
            "CREATE UNIQUE INDEX idx_down_payment_applications_tenant_bill ON down_payment_applications (tenant_id, ap_invoice_id)",
        )
        .await?;
        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        m.get_connection()
            .execute_unprepared("DROP TABLE IF EXISTS down_payment_applications")
            .await?;
        Ok(())
    }
}
