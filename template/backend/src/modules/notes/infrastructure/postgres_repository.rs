use deadpool_postgres::Pool;
use uuid::Uuid;
use wernyx_resource::{
    Owner,
    crud::{Create, Delete, Get, List, Resource, Update},
};

use super::super::domain::model::{NewNote, Note, NoteChanges};
use super::super::domain::repository::{
    NoteFilters, NoteListQuery, NotePagination, NotePosition, NoteRepository, NoteSort,
};
use wernyx::pagination::SortDirection;

#[derive(Clone)]
pub struct PostgresNoteRepository {
    pool: Pool,
}

impl PostgresNoteRepository {
    pub fn new(pool: Pool) -> Self {
        Self { pool }
    }
}

// One span per database operation: separates PostgreSQL time in the trace (including waiting
// for a pool connection) from the rest of the request. `skip_all` does not record the
// arguments, which may contain personal data. Every statement takes the owner from `Owner`,
// which only the authenticated user produces.
impl Resource for PostgresNoteRepository {
    type Item = Note;
}

impl Create for PostgresNoteRepository {
    type New = NewNote;

    #[tracing::instrument(name = "notes.create", skip_all, fields(db.system.name = "postgresql"))]
    async fn create(&self, owner: Owner, note: &NewNote) -> anyhow::Result<Note> {
        let client = self.pool.get().await?;
        let row = database::queries::notes::create_note()
            .bind(&client, &owner.id(), &note.title, &note.body)
            .one()
            .await?;
        Ok(Note {
            id: row.id,
            user_id: row.user_id,
            title: row.title,
            body: row.body,
        })
    }
}

impl Get for PostgresNoteRepository {
    #[tracing::instrument(name = "notes.get", skip_all, fields(db.system.name = "postgresql"))]
    async fn get(&self, owner: Owner, id: Uuid) -> anyhow::Result<Option<Note>> {
        let client = self.pool.get().await?;
        Ok(database::queries::notes::get_note()
            .bind(&client, &id, &owner.id())
            .opt()
            .await?
            .map(|row| Note {
                id: row.id,
                user_id: row.user_id,
                title: row.title,
                body: row.body,
            }))
    }
}

impl Update for PostgresNoteRepository {
    type Changes = NoteChanges;

    #[tracing::instrument(name = "notes.update", skip_all, fields(db.system.name = "postgresql"))]
    async fn update(
        &self,
        owner: Owner,
        id: Uuid,
        changes: &NoteChanges,
    ) -> anyhow::Result<Option<Note>> {
        let client = self.pool.get().await?;
        Ok(database::queries::notes::update_note()
            .bind(
                &client,
                &changes.title.as_deref(),
                &changes.body.as_deref(),
                &id,
                &owner.id(),
            )
            .opt()
            .await?
            .map(|row| Note {
                id: row.id,
                user_id: row.user_id,
                title: row.title,
                body: row.body,
            }))
    }
}

impl Delete for PostgresNoteRepository {
    #[tracing::instrument(name = "notes.delete", skip_all, fields(db.system.name = "postgresql"))]
    async fn delete(&self, owner: Owner, id: Uuid) -> anyhow::Result<bool> {
        let client = self.pool.get().await?;
        let affected = database::queries::notes::delete_note_by_id()
            .bind(&client, &id, &owner.id())
            .await?;
        Ok(affected > 0)
    }
}

impl List for PostgresNoteRepository {
    type Pagination = NotePagination;
    type Filters = NoteFilters;

    #[tracing::instrument(name = "notes.list", skip_all, fields(db.system.name = "postgresql"))]
    async fn list(&self, query: &NoteListQuery) -> anyhow::Result<Vec<Note>> {
        let client = self.pool.get().await?;
        let filter_title = query.filters.filters().title.as_deref().unwrap_or("");
        let user_id = query.filters.owner().id();
        let has_after = query.after.is_some();
        let (after_id, after_title) = match &query.after {
            None => (Uuid::nil(), ""),
            Some(NotePosition::Id { id }) => (*id, ""),
            Some(NotePosition::Title { value, id }) => (*id, value.as_str()),
        };
        let page_limit = query.fetch_limit();

        macro_rules! page {
            ($statement:ident $(, $value:expr)?) => {
                database::queries::notes::$statement()
                    .bind(&client, &user_id, &filter_title, &has_after, $( &$value, )? &after_id, &page_limit)
                    .map(|row| Note {
                        id: row.id,
                        user_id: row.user_id,
                        title: row.title.to_owned(),
                        body: row.body.to_owned(),
                    })
                    .all().await?
            };
        }
        Ok(match (query.sort, query.direction) {
            (NoteSort::Id, SortDirection::Asc) => page!(list_notes_by_id_asc),
            (NoteSort::Id, SortDirection::Desc) => page!(list_notes_by_id_desc),
            (NoteSort::Title, SortDirection::Asc) => {
                page!(list_notes_by_title_asc, after_title)
            }
            (NoteSort::Title, SortDirection::Desc) => {
                page!(list_notes_by_title_desc, after_title)
            }
        })
    }
}

impl NoteRepository for PostgresNoteRepository {
    #[tracing::instrument(name = "notes.delete_by_owner", skip_all, fields(db.system.name = "postgresql"))]
    async fn delete_by_owner(&self, owner: Owner) -> anyhow::Result<u64> {
        let client = self.pool.get().await?;
        Ok(database::queries::notes::delete_notes_by_owner()
            .bind(&client, &owner.id())
            .await?)
    }
}
