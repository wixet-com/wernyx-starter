use deadpool_postgres::Pool;
use uuid::Uuid;
use wernyx_resource::{
    Owner,
    crud::{CreateIn, Delete, Get, ListIn, Resource, Update},
};

use super::super::domain::model::{NewVariant, Variant, VariantChanges};
use super::super::domain::repository::{
    VariantFilters, VariantListQuery, VariantPagination, VariantPosition, VariantSort,
};
use wernyx::pagination::SortDirection;

/// A product's variants in PostgreSQL. Every statement takes the owner from `Owner`; listing
/// and creating also take the product, which must be the owner's.
#[derive(Clone)]
pub struct PostgresVariantRepository {
    pool: Pool,
}

impl PostgresVariantRepository {
    pub fn new(pool: Pool) -> Self {
        Self { pool }
    }
}

macro_rules! variant {
    ($row:expr) => {{
        let row = $row;
        Variant {
            id: row.id,
            product_id: row.product_id,
            user_id: row.user_id,
            name: row.name.to_owned(),
            price_cents: row.price_cents,
        }
    }};
}

impl Resource for PostgresVariantRepository {
    type Item = Variant;
}

impl CreateIn for PostgresVariantRepository {
    type New = NewVariant;

    /// One statement: it inserts only when the product is the owner's, so there is no window
    /// between the check and the insert.
    #[tracing::instrument(name = "product_variants.create", skip_all, fields(db.system.name = "postgresql"))]
    async fn create_in(
        &self,
        owner: Owner,
        product_id: Uuid,
        variant: &NewVariant,
    ) -> anyhow::Result<Option<Variant>> {
        let client = self.pool.get().await?;
        Ok(database::queries::products::create_variant()
            .bind(
                &client,
                &product_id,
                &owner.id(),
                &variant.name,
                &variant.price_cents,
            )
            .opt()
            .await?
            .map(|row| variant!(row)))
    }
}

impl ListIn for PostgresVariantRepository {
    type Pagination = VariantPagination;
    type Filters = VariantFilters;

    #[tracing::instrument(name = "product_variants.list", skip_all, fields(db.system.name = "postgresql"))]
    async fn list_in(&self, query: &VariantListQuery) -> anyhow::Result<Option<Vec<Variant>>> {
        let client = self.pool.get().await?;
        let user_id = query.filters.owner().id();
        let product_id = query.filters.parent();
        let owned = database::queries::products::owns_product()
            .bind(&client, &product_id, &user_id)
            .one()
            .await?;
        if !owned {
            return Ok(None);
        }
        let has_after = query.after.is_some();
        let after_id = match &query.after {
            None => Uuid::nil(),
            Some(VariantPosition::Id { id }) => *id,
        };
        let page_limit = query.fetch_limit();

        macro_rules! page {
            ($statement:ident) => {
                database::queries::products::$statement()
                    .bind(
                        &client,
                        &product_id,
                        &user_id,
                        &has_after,
                        &after_id,
                        &page_limit,
                    )
                    .map(|row| variant!(row))
                    .all()
                    .await?
            };
        }
        Ok(Some(match (query.sort, query.direction) {
            (VariantSort::Id, SortDirection::Asc) => page!(list_variants_by_id_asc),
            (VariantSort::Id, SortDirection::Desc) => page!(list_variants_by_id_desc),
        }))
    }
}

impl Get for PostgresVariantRepository {
    #[tracing::instrument(name = "product_variants.get", skip_all, fields(db.system.name = "postgresql"))]
    async fn get(&self, owner: Owner, id: Uuid) -> anyhow::Result<Option<Variant>> {
        let client = self.pool.get().await?;
        Ok(database::queries::products::get_variant()
            .bind(&client, &id, &owner.id())
            .opt()
            .await?
            .map(|row| variant!(row)))
    }
}

impl Update for PostgresVariantRepository {
    type Changes = VariantChanges;

    #[tracing::instrument(name = "product_variants.update", skip_all, fields(db.system.name = "postgresql"))]
    async fn update(
        &self,
        owner: Owner,
        id: Uuid,
        changes: &VariantChanges,
    ) -> anyhow::Result<Option<Variant>> {
        let client = self.pool.get().await?;
        Ok(database::queries::products::update_variant()
            .bind(
                &client,
                &changes.name.as_deref(),
                &changes.price_cents,
                &id,
                &owner.id(),
            )
            .opt()
            .await?
            .map(|row| variant!(row)))
    }
}

impl Delete for PostgresVariantRepository {
    #[tracing::instrument(name = "product_variants.delete", skip_all, fields(db.system.name = "postgresql"))]
    async fn delete(&self, owner: Owner, id: Uuid) -> anyhow::Result<bool> {
        let client = self.pool.get().await?;
        let affected = database::queries::products::delete_variant()
            .bind(&client, &id, &owner.id())
            .await?;
        Ok(affected > 0)
    }
}
