//! `SeaORM` entity for the `ap_payment_allocations` table.

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "ap_payment_allocations")]
pub struct Model {
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub ap_payment_id: Uuid,
    pub ap_invoice_id: Uuid,
    #[sea_orm(column_type = "Decimal(Some((19, 2)))")]
    pub amount: Decimal,
    pub allocated_on: Date,
    pub status: String,
    pub cause: String,
    pub journal_entry_id: Option<Uuid>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::ap_payments::Entity",
        from = "Column::ApPaymentId",
        to = "super::ap_payments::Column::Id",
        on_update = "NoAction",
        on_delete = "Cascade"
    )]
    ApPayments,
}

impl Related<super::ap_payments::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::ApPayments.def()
    }
}
