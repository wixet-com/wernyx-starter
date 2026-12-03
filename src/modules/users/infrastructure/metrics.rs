//! Business metrics of the users module (see `wx_api::guides::metrics`).
//!
//! They live in `infrastructure/` because automatic provisioning happens in the
//! `UserResolver`, which does not go through a use case. Metrics recorded from a use case go
//! in `application/metrics.rs`.

use wx_api::opentelemetry::metrics::{Counter, Meter};

/// Instruments created once in `build_app` and cloned into each adapter.
#[derive(Clone)]
pub struct UserMetrics {
    provisioned: Counter<u64>,
}

impl UserMetrics {
    /// `meter` is obtained with `wx_api::metrics::meter("users")`.
    pub fn new(meter: &Meter) -> Self {
        Self {
            provisioned: meter
                .u64_counter("users.provisioned")
                .with_unit("{user}")
                .with_description("Local accounts created on the first access of an identity")
                .build(),
        }
    }

    /// A verified identity without a local account has created its own. This happens inside
    /// any authenticated request, so HTTP metrics do not distinguish it.
    pub fn provisioned(&self) {
        self.provisioned.add(1, &[]);
    }
}
