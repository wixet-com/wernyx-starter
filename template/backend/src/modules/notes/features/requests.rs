//! The validated inputs of the notes operations and their conversion to the domain types the
//! repository takes.

use schemars::JsonSchema;
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};
use validator::Validate;

use super::super::domain::{
    model::{NewNote, NoteChanges},
    repository::NoteFilters,
};
use wx_api::input::{
    multiline_text, trim, trim_multiline, trim_multiline_some, trim_optional, trim_some,
};

#[wx_api::dto]
#[derive(Debug, Deserialize, ToSchema, JsonSchema, Validate)]
#[serde(deny_unknown_fields)]
pub struct NoteCreateRequest {
    /// One line: control characters, line breaks included, are rejected.
    #[serde(deserialize_with = "trim")]
    #[validate(length(min = 1, max = 100), non_control_character)]
    #[schema(example = "Groceries")]
    pub title: String,
    /// Several lines: line breaks are kept (`\r\n` and `\r` become `\n`); tabs and other
    /// control characters are rejected.
    #[serde(deserialize_with = "trim_multiline")]
    #[validate(length(min = 1, max = 2000), custom(function = "multiline_text"))]
    pub body: String,
}

impl From<NoteCreateRequest> for NewNote {
    fn from(request: NoteCreateRequest) -> Self {
        Self {
            title: request.title,
            body: request.body,
        }
    }
}

/// Fields to change; a field left out keeps its value.
#[wx_api::dto]
#[derive(Debug, Deserialize, ToSchema, JsonSchema, Validate)]
#[serde(deny_unknown_fields)]
pub struct NoteUpdateRequest {
    /// One line: control characters, line breaks included, are rejected.
    #[serde(default, deserialize_with = "trim_some")]
    #[validate(length(min = 1, max = 100), non_control_character)]
    #[schema(example = "Groceries")]
    pub title: Option<String>,
    /// Several lines: line breaks are kept (`\r\n` and `\r` become `\n`); tabs and other
    /// control characters are rejected.
    #[serde(default, deserialize_with = "trim_multiline_some")]
    #[validate(length(min = 1, max = 2000), custom(function = "multiline_text"))]
    pub body: Option<String>,
}

impl From<NoteUpdateRequest> for NoteChanges {
    fn from(request: NoteUpdateRequest) -> Self {
        Self {
            title: request.title,
            body: request.body,
        }
    }
}

/// Note listing filters; `limit`, `after`, `sort` and `direction` come from
/// `wx_api::pagination::ListQuery`.
#[wx_api::dto]
#[derive(Debug, Deserialize, IntoParams, JsonSchema, Validate)]
#[into_params(parameter_in = Query)]
#[serde(deny_unknown_fields)]
pub struct ListNotesFilters {
    /// Case-insensitive literal substring; % and _ are literal characters. One line: control
    /// characters, line breaks included, are rejected.
    #[serde(default, deserialize_with = "trim_optional")]
    #[validate(length(min = 1, max = 100), non_control_character)]
    pub title: Option<String>,
}

impl From<ListNotesFilters> for NoteFilters {
    fn from(filters: ListNotesFilters) -> Self {
        Self {
            title: filters.title,
        }
    }
}
