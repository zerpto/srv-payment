use loco_rs::app::AppContext;
use sea_orm::{EntityTrait, QueryOrder};
use serde_json::Value;
use uuid::Uuid;
use zerpto_core::events::outbox;

/// The `(subject, envelope)` of every event the tenant's requests put in the
/// outbox, oldest first.
pub async fn outbox_events(ctx: &AppContext, tenant_id: Uuid) -> Vec<(String, Value)> {
    outbox::Entity::find()
        .order_by_asc(outbox::Column::CreatedAt)
        .order_by_asc(outbox::Column::Id)
        .all(&ctx.db)
        .await
        .unwrap()
        .into_iter()
        .filter(|row| row.payload["tenant_id"] == Value::String(tenant_id.to_string()))
        .map(|row| (row.subject, row.payload))
        .collect()
}
