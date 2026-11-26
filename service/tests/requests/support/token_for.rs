use loco_rs::{app::AppContext, auth::jwt::JWT};
use serde_json::{Map, Value};
use uuid::Uuid;

use super::Fixture;

/// A signed access token for `user`, shaped like IAM's. Without a `tenant` it
/// is the token of someone who has not finished onboarding.
pub fn token_for(ctx: &AppContext, user: Fixture, tenant: Option<Uuid>) -> String {
    let secret = &ctx.config.get_jwt_config().expect("jwt config").secret;
    let mut claims = Map::new();
    if let Some(tenant) = tenant {
        claims.insert(
            "tenant_id".to_string(),
            Value::String(format!("ten-{tenant}")),
        );
    }
    JWT::new(secret)
        .generate_token(3600, user.id(), claims)
        .expect("a token")
}
