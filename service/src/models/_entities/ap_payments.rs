//! `SeaORM` entity for the `ap_payments` table.

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "ap_payments")]
pub struct Model {
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub vendor_id: Uuid,
    pub cash_account_id: Option<Uuid>,
    pub credit_card_id: Option<Uuid>,
    pub purchase_order_id: Option<Uuid>,
    pub payment_date: Date,
    pub currency: String,
    #[sea_orm(column_type = "Decimal(Some((19, 2)))")]
    pub amount: Decimal,
    pub method: Option<String>,
    pub reference: Option<String>,
    pub status: String,
    pub journal_entry_id: Option<Uuid>,
    pub reversal_journal_entry_id: Option<Uuid>,
    pub voided_on: Option<Date>,
    #[sea_orm(column_type = "JsonBinary", nullable)]
    pub pending_request: Option<Json>,
    pub pending_attempt: Option<Uuid>,
    pub pending_claimed_until: Option<DateTimeWithTimeZone>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(has_many = "super::ap_payment_allocations::Entity")]
    ApPaymentAllocations,
}

impl Related<super::ap_payment_allocations::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::ApPaymentAllocations.def()
    }
}
