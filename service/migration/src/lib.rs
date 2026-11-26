#![allow(elided_lifetimes_in_paths)]
#![allow(clippy::wildcard_imports)]
pub use sea_orm_migration::prelude::*;

mod m20261208_000001_ar_payments;
mod m20261208_000002_ar_payment_allocations;
mod m20261208_000003_ap_payments;
mod m20261208_000004_ap_payment_allocations;
mod m20261208_000005_down_payment_applications;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            // Core migrations first (the transactional outbox).
            Box::new(zerpto_core::events::outbox::Migration),
            Box::new(m20261208_000001_ar_payments::Migration),
            Box::new(m20261208_000002_ar_payment_allocations::Migration),
            Box::new(m20261208_000003_ap_payments::Migration),
            Box::new(m20261208_000004_ap_payment_allocations::Migration),
            Box::new(m20261208_000005_down_payment_applications::Migration),
            // inject-above (do not remove this comment)
        ]
    }
}
