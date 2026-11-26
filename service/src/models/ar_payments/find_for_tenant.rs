use loco_rs::prelude::*;

use super::{Column, Entity, Model, Status};

impl Model {
    /// The tenant's payment with this `id`, also one still in `posting`.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn find_for_tenant<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        id: Uuid,
    ) -> ModelResult<Option<Self>> {
        Ok(Entity::find()
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::Id.eq(id))
            .one(db)
            .await?)
    }

    /// The tenant's posted payment with this `id`: what the API shows.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn find_posted<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        id: Uuid,
    ) -> ModelResult<Option<Self>> {
        Ok(Entity::find()
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::Id.eq(id))
            .filter(Column::Status.eq(Status::Posted.as_str()))
            .one(db)
            .await?)
    }
}
