//! Field parsers shared by the payment requests.

use chrono::NaiveDate;
use sea_orm::prelude::Decimal;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;
use validator::Validate;
use zerpto_core::{
    helpers::parse_amount,
    http::{filters::QueryParam, problem::Problem},
};

use crate::{
    http::ids::ids,
    models::{NewAllocation, Sort},
};

/// One `allocations` entry: an amount for one invoice or bill.
#[derive(Debug, Clone, Deserialize, Serialize, Validate, TS)]
pub struct AllocationRequest {
    pub invoice_id: String,
    pub amount: String,
}

/// `400 invalid_amount` unless `text` is a decimal above zero with at most
/// two decimals.
pub(super) fn amount(text: &str) -> Result<Decimal, Problem> {
    parse_amount(text.trim())
        .filter(|amount| *amount > Decimal::ZERO)
        .ok_or_else(|| {
            Problem::bad_request(
                "invalid_amount",
                "`amount` must be a decimal above zero with at most two decimals.",
            )
            .field("amount")
        })
}

/// `400 invalid_payment_date` unless `text` is `YYYY-MM-DD`.
pub(super) fn payment_date(text: &str) -> Result<NaiveDate, Problem> {
    NaiveDate::parse_from_str(text.trim(), "%Y-%m-%d").map_err(|_| {
        Problem::bad_request(
            "invalid_payment_date",
            "`payment_date` must be a real date written YYYY-MM-DD.",
        )
        .field("payment_date")
    })
}

/// `400 invalid_currency` unless `text` is a three-letter code; upper cased.
pub(super) fn currency(text: &str) -> Result<String, Problem> {
    let code = text.trim().to_uppercase();
    if code.len() != 3 || !code.chars().all(|c| c.is_ascii_uppercase()) {
        return Err(Problem::bad_request(
            "invalid_currency",
            "Currency must be a three-letter ISO 4217 code.",
        )
        .field("currency"));
    }
    Ok(code)
}

/// The UUID of an API id of `prefix`; `refused` when it is not one (it names
/// no record, so it is the same refusal as an unknown record).
pub(super) fn reference(
    text: &str,
    prefix: &'static str,
    refused: impl FnOnce() -> Problem,
) -> Result<Uuid, Problem> {
    ids(prefix).parse(text.trim()).ok_or_else(refused)
}

/// The `allocations` of a request, ids of `prefix`.
pub(super) fn allocations(
    items: Vec<AllocationRequest>,
    prefix: &'static str,
    unknown: impl Fn() -> Problem,
) -> Result<Vec<NewAllocation>, Problem> {
    items
        .into_iter()
        .map(|item| {
            let amount = parse_amount(item.amount.trim())
                .filter(|amount| *amount > Decimal::ZERO)
                .ok_or_else(|| {
                    Problem::unprocessable(
                        "invalid_allocation",
                        "Each allocation `amount` must be a decimal above zero with at most two decimals.",
                    )
                    .field("allocations")
                })?;
            Ok(NewAllocation {
                invoice_id: reference(&item.invoice_id, prefix, &unknown)?,
                amount,
            })
        })
        .collect()
}

/// `?sort=`.
pub(super) fn sort(value: Option<&str>) -> Result<Sort, Problem> {
    value.map_or_else(
        || Ok(Sort::default()),
        |value| {
            Sort::parse(value).ok_or_else(|| {
                Problem::bad_request(
                    "invalid_sort",
                    "`sort` must be `created_at` or `payment_date`, with `-` in front for descending.",
                )
                .field("sort")
            })
        },
    )
}

/// A filter id of `prefix`; one that is not of this kind matches nothing.
pub(super) fn filter_id(value: &str, prefix: &'static str) -> Uuid {
    ids(prefix).parse(value.trim()).unwrap_or(Uuid::nil())
}

/// The `created_after` and `created_before` bounds.
type CreatedRange = (
    Option<chrono::DateTime<chrono::Utc>>,
    Option<chrono::DateTime<chrono::Utc>>,
);

/// `created_after` and `created_before`.
pub(super) fn created(after: Option<&str>, before: Option<&str>) -> Result<CreatedRange, Problem> {
    Ok((
        QueryParam::new(after, "created_after", "invalid_created_after").timestamp()?,
        QueryParam::new(before, "created_before", "invalid_created_before").timestamp()?,
    ))
}
