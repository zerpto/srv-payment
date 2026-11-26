use zerpto_core::events::consumer::Subscription;

/// The events this service consumes. Empty for now; add one entry per
/// subscription, for example:
///
/// ```ignore
/// Subscription {
///     stream: "<PUBLISHER>".to_string(),
///     durable: "payment-<purpose>".to_string(),
///     filter_subject: "zerpto.<publisher>.<entity>.<event>".to_string(),
///     handler: std::sync::Arc::new(ExampleHandler),
/// }
/// ```
#[must_use]
pub fn subscriptions() -> Vec<Subscription> {
    Vec::new()
}
