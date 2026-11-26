use loco_rs::{model::query::PageResponse, prelude::*};

use super::{Column, Entity, Filter, Model, Status};
use crate::models::{Sort, SortField};

impl Model {
    /// A page of the tenant's posted payments.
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
        let mut condition = Condition::all()
            .add(Column::TenantId.eq(tenant_id))
            .add(Column::Status.eq(Status::Posted.as_str()));
        if let Some(customer_id) = filter.customer_id {
            condition = condition.add(Column::CustomerId.eq(customer_id));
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
