use database::queries::users::{get_profile, update_profile};
use deadpool_postgres::Pool;
use wernyx_resource::{
    Owner,
    crud::Resource,
    singular::{Get, Update},
};

use super::super::domain::model::{Profile, ProfileChanges};

/// The profiles of `users`: the owner is the row's key, so no query can reach another user's.
#[derive(Clone)]
pub struct PostgresProfileRepository {
    pool: Pool,
}

impl PostgresProfileRepository {
    pub fn new(pool: Pool) -> Self {
        Self { pool }
    }
}

fn profile(bio: String, language: &str) -> anyhow::Result<Profile> {
    Ok(Profile {
        bio,
        language: language.parse()?,
    })
}

impl Resource for PostgresProfileRepository {
    type Item = Profile;
}

impl Get for PostgresProfileRepository {
    #[tracing::instrument(name = "profiles.get", skip_all, fields(db.system.name = "postgresql"))]
    async fn get(&self, owner: Owner) -> anyhow::Result<Option<Profile>> {
        let client = self.pool.get().await?;
        get_profile()
            .bind(&client, &owner.id())
            .opt()
            .await?
            .map(|row| profile(row.bio, &row.language))
            .transpose()
    }
}

impl Update for PostgresProfileRepository {
    type Changes = ProfileChanges;

    #[tracing::instrument(name = "profiles.update", skip_all, fields(db.system.name = "postgresql"))]
    async fn update(
        &self,
        owner: Owner,
        changes: &ProfileChanges,
    ) -> anyhow::Result<Option<Profile>> {
        let client = self.pool.get().await?;
        update_profile()
            .bind(
                &client,
                &changes.bio.as_deref(),
                &changes.language.map(|language| language.as_str()),
                &owner.id(),
            )
            .opt()
            .await?
            .map(|row| profile(row.bio, &row.language))
            .transpose()
    }
}
