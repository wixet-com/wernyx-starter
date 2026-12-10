//! Closed contract of the fields exposed by the user repository.
//! Adding columns to the model or the table does not expose them automatically.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::super::model::UserRecord;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UserFilters {
    pub first_name: Option<String>,
    pub last_name: Option<String>,
}

wx_api::keyset! {
    /// Users by id (the default), first name or last name.
    pub UserPagination {
        row: UserRecord,
        resource: "users",
        filters: UserFilters,
        id: Uuid,
        sort: { first_name: String, last_name: String },
    }
}
