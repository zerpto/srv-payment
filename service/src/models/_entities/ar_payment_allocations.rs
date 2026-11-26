//! `SeaORM` entity for the `ar_payment_allocations` table.

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "ar_payment_allocations")]
pub struct Model {
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub ar_payment_id: Uuid,
    pub ar_invoice_id: Uuid,
    #[sea_orm(column_type = "Decimal(Some((19, 2)))")]
    pub amount: Decimal,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::ar_payments::Entity",
        from = "Column::ArPaymentId",
        to = "super::ar_payments::Column::Id",
        on_update = "NoAction",
        on_delete = "Cascade"
    )]
    ArPayments,
}

impl Related<super::ar_payments::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::ArPayments.def()
    }
}
