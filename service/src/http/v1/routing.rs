use axum::middleware::from_fn;
use loco_rs::prelude::*;
use zerpto_core::http::problem::with_request_id;

use super::controllers::{ap_payments, ar_payments};

/// Every `/v1` route group of this service.
///
/// Mounted in `App::routes` with `AppRoutes::add_routes`. A group has one
/// prefix, so each controller gets its own `Routes` here, with the request-id
/// layer so errors quote it.
///
/// Health checks are not here: Loco's `/_health`, `/_ping` and `/_readiness`
/// are mounted by `AppRoutes::with_default_routes()`.
pub fn routes() -> Vec<Routes> {
    vec![
        Routes::new()
            .prefix("/v1/ar/payments")
            .add("/", get(ar_payments::list).post(ar_payments::create))
            .add("/{id}", get(ar_payments::show))
            .layer(from_fn(with_request_id)),
        Routes::new()
            .prefix("/v1/ap/payments")
            .add("/", get(ap_payments::list).post(ap_payments::create))
            .add("/{id}", get(ap_payments::show).patch(ap_payments::update))
            .add("/{id}/cancel", post(ap_payments::cancel))
            .add("/{id}/confirm", post(ap_payments::confirm))
            .add("/{id}/void", post(ap_payments::void))
            .add("/{id}/allocations", post(ap_payments::allocate))
            .add(
                "/{id}/allocations/{invoice_id}",
                delete(ap_payments::remove_allocation),
            )
            .layer(from_fn(with_request_id)),
    ]
}
