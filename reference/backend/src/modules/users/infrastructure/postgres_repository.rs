use database::queries::users::{self, delete_user_by_id, get_user_by_id, insert_user};
use deadpool_postgres::Pool;
use tracing::Instrument as _;
use uuid::Uuid;

use super::super::domain::model::{AppUser, NewUser, UserRecord};
use super::super::domain::repository::{
    UserDeletion, UserListQuery, UserPosition, UserRepository, UserSort,
};
use super::UserMetrics;
use wernyx::auth::{AuthIdentity, UserResolver};
use wernyx::database::{contains_pattern, is_referenced};
use wernyx::pagination::{SEARCH_SCAN_BUDGET, SortDirection};

#[derive(Clone)]
pub struct PostgresUserRepository {
    pool: Pool,
    metrics: UserMetrics,
}

impl PostgresUserRepository {
    pub fn new(pool: Pool, metrics: UserMetrics) -> Self {
        Self { pool, metrics }
    }
}

impl UserResolver for PostgresUserRepository {
    type User = AppUser;

    /// Example of manual instrumentation. The usual approach is the one in `UserRepository`:
    /// `#[tracing::instrument(skip_all)]` and nothing else. Added here, only to illustrate:
    ///
    /// - A field declared empty (`user.resolution`) that is filled in once the result is
    ///   known, with a value from a closed list. It lets you search the tracing backend for,
    ///   for example, the requests that provisioned a user.
    /// - A child span (`users.provision`) for a specific step, created with `info_span!` and
    ///   attached to the future with `.instrument(...)`. In `async` code, do not use
    ///   `span.enter()`: the guard would stay active in other tasks when yielding at an
    ///   `.await`.
    ///
    /// The issuer, subject, email, and name are never recorded: they are personal data or
    /// external identifiers. It runs on every authenticated request, so its duration also
    /// shows how much user hydration adds to each request.
    #[tracing::instrument(
        name = "users.resolve",
        skip_all,
        fields(db.system.name = "postgresql", user.resolution = tracing::field::Empty)
    )]
    async fn resolve(&self, identity: &AuthIdentity) -> anyhow::Result<Option<AppUser>> {
        let span = tracing::Span::current();
        let client = self.pool.get().await?;
        let user = users::get_user_by_identity()
            .bind(&client, &identity.issuer, &identity.subject)
            .map(|user| AppUser {
                id: user.id,
                email: user.email.into(),
                first_name: user.first_name.into(),
                last_name: user.last_name.into(),
            })
            .opt()
            .await?;
        if user.is_some() {
            span.record("user.resolution", "existing");
            return Ok(user);
        }
        let Some(profile) = &identity.profile else {
            span.record("user.resolution", "unlinked");
            return Ok(None);
        };
        // The profile was already normalized and validated by the input adapter.
        // PostgreSQL generates the UUIDv7; email is not used to link accounts.
        let (user, inserted) = users::provision_user_by_identity()
            .bind(
                &client,
                &profile.name,
                &profile.email,
                &identity.issuer,
                &identity.subject,
            )
            .map(|user| {
                let account = AppUser {
                    id: user.id,
                    email: user.email.into(),
                    first_name: user.first_name.into(),
                    last_name: user.last_name.into(),
                };
                (account, user.inserted)
            })
            .one()
            .instrument(tracing::info_span!("users.provision"))
            .await?;
        // Only the statement that created the row counts: in a concurrent provisioning, the
        // others receive the winning account with `inserted = false`.
        if inserted {
            self.metrics.provisioned();
        }
        span.record(
            "user.resolution",
            if inserted {
                "provisioned"
            } else {
                "concurrent"
            },
        );
        Ok(Some(user))
    }
}

// One span per database operation, as in the products repository.
impl UserRepository for PostgresUserRepository {
    #[tracing::instrument(name = "users.delete", skip_all, fields(db.system.name = "postgresql"))]
    async fn delete(&self, id: Uuid) -> anyhow::Result<UserDeletion> {
        let client = self.pool.get().await?;
        // Other modules' FKs decide in the same statement: with no prior check, there is no
        // race with a row created between the check and the delete. `users` does not know
        // those tables or their constraint names, only that the row is still referenced.
        match delete_user_by_id().bind(&client, &id).await {
            Ok(0) => Ok(UserDeletion::NotFound),
            Ok(_) => Ok(UserDeletion::Deleted),
            Err(error) if is_referenced(&error) => Ok(UserDeletion::InUse),
            Err(error) => Err(error.into()),
        }
    }

    #[tracing::instrument(name = "users.find_by_id", skip_all, fields(db.system.name = "postgresql"))]
    async fn find_by_id(&self, id: Uuid) -> anyhow::Result<Option<UserRecord>> {
        let client = self.pool.get().await?;
        let user = get_user_by_id()
            .bind(&client, &id)
            .map(|row| UserRecord {
                id: row.id,
                first_name: row.first_name.into(),
                last_name: row.last_name.into(),
            })
            .opt()
            .await?;
        Ok(user)
    }

    #[tracing::instrument(name = "users.list", skip_all, fields(db.system.name = "postgresql"))]
    async fn list(&self, query: &UserListQuery) -> anyhow::Result<Vec<UserRecord>> {
        let client = self.pool.get().await?;
        // Literal ILIKE patterns; '%' when the filter is absent.
        let first_name = contains_pattern(query.filters.first_name.as_deref());
        let last_name = contains_pattern(query.filters.last_name.as_deref());
        let has_after = query.after.is_some();
        let (after_id, after_value) = match &query.after {
            None => (Uuid::nil(), ""),
            Some(UserPosition::Id { id }) => (*id, ""),
            Some(UserPosition::FirstName { value, id } | UserPosition::LastName { value, id }) => {
                (*id, value.as_str())
            }
        };
        let page_limit = query.fetch_limit();

        // Closed selection of generated SQL: no fields or orderings are interpolated.
        // The queries have different row types but the same output model.
        macro_rules! page {
            ($statement:ident $(, $value:expr)?) => {
                users::$statement()
                    .bind(&client, &has_after, $( &$value, )? &after_id, &SEARCH_SCAN_BUDGET, &first_name, &last_name, &page_limit)
                    .map(|row| UserRecord { id: row.id, first_name: row.first_name.into(), last_name: row.last_name.into() })
                    .all().await?
            };
        }
        Ok(match (query.sort, query.direction) {
            (UserSort::Id, SortDirection::Asc) => page!(list_users_by_id_asc),
            (UserSort::Id, SortDirection::Desc) => page!(list_users_by_id_desc),
            (UserSort::FirstName, SortDirection::Asc) => {
                page!(list_users_by_first_name_asc, after_value)
            }
            (UserSort::FirstName, SortDirection::Desc) => {
                page!(list_users_by_first_name_desc, after_value)
            }
            (UserSort::LastName, SortDirection::Asc) => {
                page!(list_users_by_last_name_asc, after_value)
            }
            (UserSort::LastName, SortDirection::Desc) => {
                page!(list_users_by_last_name_desc, after_value)
            }
        })
    }

    #[tracing::instrument(name = "users.create", skip_all, fields(db.system.name = "postgresql"))]
    async fn create(&self, user: &NewUser) -> anyhow::Result<UserRecord> {
        let client = self.pool.get().await?;
        let user = insert_user()
            .bind(&client, &user.first_name, &user.last_name)
            .map(|row| UserRecord {
                id: row.id,
                first_name: row.first_name.into(),
                last_name: row.last_name.into(),
            })
            .one()
            .await?;
        Ok(user)
    }
}

#[cfg(test)]
#[path = "postgres_repository_tests.rs"]
mod tests;
