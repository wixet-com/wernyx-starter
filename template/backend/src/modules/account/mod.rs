//! "Authenticated user's account" process: coordinates `users` and the modules with data of
//! the user (`users::api::OwnedData`) through their public interfaces. It has no tables, repository, or adapters (see the inter-module rules in
//! AGENTS.md).

pub mod application;
pub mod features;
pub mod router;
