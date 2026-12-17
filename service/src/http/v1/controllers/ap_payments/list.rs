use axum::http::{StatusCode, Uri};
use loco_rs::prelude::*;
use zerpto_core::{
    helpers::json,
    http::{
        envelope::{PageListMeta, PagePagination},
        paging::Paging,
        problem::ApiResult,
        session::CurrentSession,
    },
};

use crate::{
    http::v1::{controllers::Access, requests::ap_payments::ListQuery, response::ApPayment},
    models::ap_payments::Model,
};

/// `GET /v1/ap/payments` (`listApPayments`): newest first, with allocations.
///
/// # Errors
///
/// `403` without the permission to read vendor payments, `422` for an invalid filter, sort
/// or page, `503` when IAM cannot answer.
#[debug_handler]
pub async fn list(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    uri: Uri,
    Query(query): Query<ListQuery>,
    Query(paging): Query<Paging>,
) -> ApiResult {
    let tenant_id = Access::ApRead.require(&session, &ctx).await?;
    let pagination = paging.resolve()?;
    let (filter, sort) = query.into_domain()?;
    let page = Model::list_for_tenant(&ctx.db, tenant_id, &filter, sort, &pagination).await?;
    let payments: Vec<ApPayment> = Model::details(&ctx.db, page.page)
        .await?
        .into_iter()
        .map(Into::into)
        .collect();
    Ok(json(
        StatusCode::OK,
        payments,
        PageListMeta {
            pagination: PagePagination::new(&page.meta, &uri),
        },
    ))
}
