//! "Authenticated user's account" process: coordinates `users` and `products` through their
//! public interfaces. It has no tables, repository, or adapters (see the inter-module rules in
//! AGENTS.md).

pub mod application;
pub mod domain;
pub mod features;
pub mod router;
