use serde::Deserialize;
use zerpto_core::http::problem::Problem;

use super::super::fields;
use crate::{
    http::ids,
    models::{ar_payments::Filter, Sort},
};

/// The query of `GET /v1/ar/payments`, besides the paging.
#[derive(Debug, Deserialize)]
pub struct ListQuery {
    pub customer_id: Option<String>,
    pub sort: Option<String>,
    pub created_after: Option<String>,
    pub created_before: Option<String>,
}

impl ListQuery {
    /// # Errors
    ///
    /// `400` for an unknown `sort` or a malformed time.
    pub fn into_domain(self) -> Result<(Filter, Sort), Problem> {
        let sort = fields::sort(self.sort.as_deref())?;
        let (created_after, created_before) = fields::created(
            self.created_after.as_deref(),
            self.created_before.as_deref(),
        )?;
        Ok((
            Filter {
                customer_id: self
                    .customer_id
                    .map(|id| fields::filter_id(&id, ids::CUSTOMER)),
                created_after,
                created_before,
            },
            sort,
        ))
    }
}
