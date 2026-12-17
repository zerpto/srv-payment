use serde::Deserialize;
use zerpto_core::http::problem::Problem;

use super::super::fields;
use crate::{
    http::ids,
    models::{
        ap_payments::{Filter, Status},
        Sort,
    },
};

/// The query of `GET /v1/ap/payments`, besides the paging.
#[derive(Debug, Deserialize)]
pub struct ListQuery {
    pub status: Option<String>,
    pub vendor_id: Option<String>,
    pub purchase_order_id: Option<String>,
    pub has_unallocated: Option<String>,
    pub sort: Option<String>,
    pub created_after: Option<String>,
    pub created_before: Option<String>,
}

impl ListQuery {
    /// # Errors
    ///
    /// `400` for an unknown `status` or `sort`, a `has_unallocated` that is
    /// not `true` or `false`, or a malformed time.
    pub fn into_domain(self) -> Result<(Filter, Sort), Problem> {
        let sort = fields::sort(self.sort.as_deref())?;
        let status = self
            .status
            .as_deref()
            .map(|value| {
                Status::parse(value).ok_or_else(|| {
                    Problem::bad_request(
                        "invalid_status",
                        "`status` must be `draft`, `posted`, `cancelled` or `void`.",
                    )
                    .field("status")
                })
            })
            .transpose()?;
        let has_unallocated = self
            .has_unallocated
            .as_deref()
            .map(|value| match value {
                "true" => Ok(true),
                "false" => Ok(false),
                _ => Err(Problem::bad_request(
                    "invalid_has_unallocated",
                    "`has_unallocated` must be `true` or `false`.",
                )
                .field("has_unallocated")),
            })
            .transpose()?;
        let (created_after, created_before) = fields::created(
            self.created_after.as_deref(),
            self.created_before.as_deref(),
        )?;
        Ok((
            Filter {
                status,
                vendor_id: self.vendor_id.map(|id| fields::filter_id(&id, ids::VENDOR)),
                purchase_order_id: self
                    .purchase_order_id
                    .map(|id| fields::filter_id(&id, ids::PURCHASE_ORDER)),
                has_unallocated,
                created_after,
                created_before,
            },
            sort,
        ))
    }
}
