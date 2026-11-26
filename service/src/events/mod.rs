//! What this service publishes (`published`, through the outbox) and consumes
//! (`subscriptions`). The outbox and the relay are in `zerpto_core::events`.

pub mod published;
pub mod subscriptions;
