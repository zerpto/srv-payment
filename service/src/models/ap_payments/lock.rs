use loco_rs::prelude::*;

use super::{Column, Entity, Model};

impl Model {
    /// Reads the tenant's payment and locks its row until the transaction
    /// ends, so changes to one payment happen one after another.
    ///
    /// # Errors
    ///
    /// When the query fails, or the payment is gone.
    pub(crate) async fn lock<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        id: Uuid,
    ) -> ModelResult<Self> {
        Entity::find()
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::Id.eq(id))
            .lock_exclusive()
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }
}
