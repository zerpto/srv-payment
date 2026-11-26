use loco_rs::prelude::*;
use sea_orm::{DbBackend, Statement};

use super::{Attempt, Claim, Table};

/// Takes the lease on the pending change of a row, unless another request
/// holds it.
///
/// # Errors
///
/// When a query fails.
pub async fn claim<C: ConnectionTrait>(
    db: &C,
    table: Table,
    tenant_id: Uuid,
    id: Uuid,
) -> ModelResult<Claim> {
    let attempt = Attempt::new();
    let sql = format!(
        "UPDATE {} SET pending_attempt = $1, pending_claimed_until = $2 \
         WHERE tenant_id = $3 AND id = $4 AND {} \
         AND (pending_claimed_until IS NULL OR pending_claimed_until <= now())",
        table.name(),
        table.pending()
    );
    let done = db
        .execute_raw(Statement::from_sql_and_values(
            DbBackend::Postgres,
            sql,
            [
                attempt.token.into(),
                Attempt::expiry().into(),
                tenant_id.into(),
                id.into(),
            ],
        ))
        .await?;
    if done.rows_affected() == 1 {
        return Ok(Claim::Claimed(attempt));
    }
    let sql = format!(
        "SELECT id FROM {} WHERE tenant_id = $1 AND id = $2 AND {}",
        table.name(),
        table.pending()
    );
    let pending = db
        .query_one_raw(Statement::from_sql_and_values(
            DbBackend::Postgres,
            sql,
            [tenant_id.into(), id.into()],
        ))
        .await?;
    Ok(if pending.is_some() {
        Claim::Held
    } else {
        Claim::Free
    })
}

/// Gives the lease back (the change stays pending), so a retry can resume at
/// once instead of waiting for the lease to run out.
///
/// # Errors
///
/// When the query fails.
pub async fn release<C: ConnectionTrait>(
    db: &C,
    table: Table,
    id: Uuid,
    attempt: Attempt,
) -> ModelResult<()> {
    let sql = format!(
        "UPDATE {} SET pending_claimed_until = NULL WHERE id = $1 AND pending_attempt = $2",
        table.name()
    );
    db.execute_raw(Statement::from_sql_and_values(
        DbBackend::Postgres,
        sql,
        [id.into(), attempt.token.into()],
    ))
    .await?;
    Ok(())
}

/// Rows whose pending change nobody holds, oldest first: what
/// `payment:resume` finishes.
///
/// # Errors
///
/// When the query fails.
pub async fn due<C: ConnectionTrait>(
    db: &C,
    table: Table,
    limit: u64,
) -> ModelResult<Vec<(Uuid, Uuid)>> {
    let sql = format!(
        "SELECT tenant_id, id FROM {} WHERE {} \
         AND (pending_claimed_until IS NULL OR pending_claimed_until <= now()) \
         ORDER BY id LIMIT $1",
        table.name(),
        table.pending()
    );
    let rows = db
        .query_all_raw(Statement::from_sql_and_values(
            DbBackend::Postgres,
            sql,
            [i64::try_from(limit).unwrap_or(i64::MAX).into()],
        ))
        .await?;
    rows.into_iter()
        .map(|row| {
            Ok((
                row.try_get::<Uuid>("", "tenant_id")?,
                row.try_get::<Uuid>("", "id")?,
            ))
        })
        .collect::<Result<_, DbErr>>()
        .map_err(Into::into)
}
