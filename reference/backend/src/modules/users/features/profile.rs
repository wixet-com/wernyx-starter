//! The authenticated user's profile: `GET` and `PATCH /me/profile`, declared once with
//! `resource!`. It is created with the user, so there is no create or delete.

use schemars::JsonSchema;
use serde::Deserialize;
use utoipa::ToSchema;
use validator::Validate;

use super::super::domain::{
    model::{AppUser, Language, Profile, ProfileChanges},
    repository::ProfileRepository,
};
use wernyx::input::{multiline_text, non_null, trim_multiline_some};

/// Fields to change; a field left out keeps its value.
#[wernyx::dto]
#[derive(Debug, Deserialize, ToSchema, JsonSchema, Validate)]
#[serde(deny_unknown_fields)]
pub struct ProfileUpdateRequest {
    /// An empty text clears it. Several lines: line breaks are kept (`\r\n` and `\r` become
    /// `\n`); tabs and other control characters are rejected.
    #[serde(default, deserialize_with = "trim_multiline_some")]
    #[validate(length(max = 500), custom(function = "multiline_text"))]
    #[schema(example = "Backend developer")]
    pub bio: Option<String>,
    #[serde(default, deserialize_with = "non_null")]
    pub language: Option<Language>,
}

impl From<ProfileUpdateRequest> for ProfileChanges {
    fn from(request: ProfileUpdateRequest) -> Self {
        Self {
            bio: request.bio,
            language: request.language,
        }
    }
}

wernyx_resource::resource! {
    /// The authenticated user's profile, through REST and MCP.
    pub singular ProfileResource<R: ProfileRepository>: Profile {
        path: "/me/profile",
        tag: "Users",
        user: AppUser,
        operations: [
            get,
            /// Changes the bio or the language of the authenticated user's profile.
            ///
            /// Fields left out keep their value; an empty bio clears it. Repeating the same
            /// change has no further effect. Returns the profile after the change.
            update(ProfileUpdateRequest),
        ],
    }
}

#[cfg(test)]
#[path = "profile_tests.rs"]
mod tests;
