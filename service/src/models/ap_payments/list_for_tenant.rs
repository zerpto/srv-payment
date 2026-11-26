use loco_rs::{model::query::PageResponse, prelude::*};
use sea_orm::sea_query::Expr;

use super::{Column, Entity, Filter, Model};
use crate::models::{Sort, SortField};

impl Model {
    /// A page of the tenant's payments.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn list_for_tenant(
        db: &DatabaseConnection,
        tenant_id: Uuid,
        filter: &Filter,
        sort: Sort,
        pagination: &query::PaginationQuery,
    ) -> ModelResult<PageResponse<Self>> {
        let mut condition = Condition::all().add(Column::TenantId.eq(tenant_id));
        if let Some(status) = filter.status {
            condition = condition.add(Column::Status.eq(status.as_str()));
        }
        if let Some(vendor_id) = filter.vendor_id {
            condition = condition.add(Column::VendorId.eq(vendor_id));
        }
        if let Some(order_id) = filter.purchase_order_id {
            condition = condition.add(Column::PurchaseOrderId.eq(order_id));
        }
        if let Some(has_unallocated) = filter.has_unallocated {
            let left = "ap_payments.amount - COALESCE((SELECT SUM(a.amount) \
                        FROM ap_payment_allocations a WHERE a.ap_payment_id = ap_payments.id), 0)";
            condition = condition.add(Expr::cust(if has_unallocated {
                format!("{left} > 0")
            } else {
                format!("{left} <= 0")
            }));
        }
        if let Some(after) = filter.created_after {
            condition = condition.add(Column::CreatedAt.gt(after.fixed_offset()));
        }
        if let Some(before) = filter.created_before {
            condition = condition.add(Column::CreatedAt.lt(before.fixed_offset()));
        }
        let column = match sort.field {
            SortField::CreatedAt => Column::CreatedAt,
            SortField::PaymentDate => Column::PaymentDate,
        };
        let order = if sort.descending {
            Order::Desc
        } else {
            Order::Asc
        };
        // `id` breaks ties so pages never overlap.
        let select = Entity::find()
            .order_by(column, order.clone())
            .order_by(Column::Id, order);
        query::paginate(db, select, Some(condition), pagination)
            .await
            .map_err(ModelError::wrap)
    }
}
