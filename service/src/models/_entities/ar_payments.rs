//! `SeaORM` entity for the `ar_payments` table.

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "ar_payments")]
pub struct Model {
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub customer_id: Uuid,
    pub cash_account_id: Uuid,
    pub payment_date: Date,
    pub currency: String,
    #[sea_orm(column_type = "Decimal(Some((19, 2)))")]
    pub amount: Decimal,
    pub method: String,
    pub reference: Option<String>,
    pub status: String,
    pub journal_entry_id: Option<Uuid>,
    #[sea_orm(column_type = "JsonBinary", nullable)]
    pub pending_request: Option<Json>,
    pub pending_attempt: Option<Uuid>,
    pub pending_claimed_until: Option<DateTimeWithTimeZone>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(has_many = "super::ar_payment_allocations::Entity")]
    ArPaymentAllocations,
}

impl Related<super::ar_payment_allocations::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::ArPaymentAllocations.def()
    }
}
