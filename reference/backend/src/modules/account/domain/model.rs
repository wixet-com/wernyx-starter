use serde::Serialize;
use utoipa::ToSchema;

use crate::modules::users::api::AppUser;

/// Summary of the authenticated account (`GET /me/summary`): the `users` profile and the
/// `products` count, each obtained from its module's public interface.
#[derive(Debug, Serialize, ToSchema)]
pub struct AccountSummary {
    pub user: AppUser,
    pub product_count: i64,
}
