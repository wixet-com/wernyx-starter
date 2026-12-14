use deadpool_postgres::Pool;
use uuid::Uuid;
use wernyx_resource::{
    Owner,
    crud::{Create, Delete, Get, InUse, List, Resource, Update},
};

use super::super::domain::model::{NewProduct, Product, ProductChanges};
use super::super::domain::repository::{
    ProductFilters, ProductListQuery, ProductPagination, ProductPosition, ProductRepository,
    ProductSort,
};
use wernyx::{database::is_referenced, pagination::SortDirection};

#[derive(Clone)]
pub struct PostgresProductRepository {
    pool: Pool,
}

impl PostgresProductRepository {
    pub fn new(pool: Pool) -> Self {
        Self { pool }
    }
}

// One span per database operation: separates PostgreSQL time in the trace (including waiting
// for a pool connection) from the rest of the request. `skip_all` does not record the
// arguments, which may contain personal data. Every statement takes the owner from `Owner`,
// which only the authenticated user produces.
impl Resource for PostgresProductRepository {
    type Item = Product;
}

impl Create for PostgresProductRepository {
    type New = NewProduct;

    #[tracing::instrument(name = "products.create", skip_all, fields(db.system.name = "postgresql"))]
    async fn create(&self, owner: Owner, product: &NewProduct) -> anyhow::Result<Product> {
        let client = self.pool.get().await?;
        let row = database::queries::products::create_product()
            .bind(&client, &owner.id(), &product.name, &product.description)
            .one()
            .await?;
        Ok(Product {
            id: row.id,
            user_id: row.user_id,
            name: row.name,
            description: row.description,
        })
    }
}

impl Get for PostgresProductRepository {
    #[tracing::instrument(name = "products.get", skip_all, fields(db.system.name = "postgresql"))]
    async fn get(&self, owner: Owner, id: Uuid) -> anyhow::Result<Option<Product>> {
        let client = self.pool.get().await?;
        Ok(database::queries::products::get_product()
            .bind(&client, &id, &owner.id())
            .opt()
            .await?
            .map(|row| Product {
                id: row.id,
                user_id: row.user_id,
                name: row.name,
                description: row.description,
            }))
    }
}

impl Update for PostgresProductRepository {
    type Changes = ProductChanges;

    #[tracing::instrument(name = "products.update", skip_all, fields(db.system.name = "postgresql"))]
    async fn update(
        &self,
        owner: Owner,
        id: Uuid,
        changes: &ProductChanges,
    ) -> anyhow::Result<Option<Product>> {
        let client = self.pool.get().await?;
        Ok(database::queries::products::update_product()
            .bind(
                &client,
                &changes.name.as_deref(),
                &changes.description.as_deref(),
                &id,
                &owner.id(),
            )
            .opt()
            .await?
            .map(|row| Product {
                id: row.id,
                user_id: row.user_id,
                name: row.name,
                description: row.description,
            }))
    }
}

impl Delete for PostgresProductRepository {
    /// A product with variants is in use: its foreign key refuses the delete.
    #[tracing::instrument(name = "products.delete", skip_all, fields(db.system.name = "postgresql"))]
    async fn delete(&self, owner: Owner, id: Uuid) -> anyhow::Result<bool> {
        let client = self.pool.get().await?;
        match database::queries::products::delete_product_by_id()
            .bind(&client, &id, &owner.id())
            .await
        {
            Ok(affected) => Ok(affected > 0),
            Err(error) if is_referenced(&error) => Err(InUse.into()),
            Err(error) => Err(error.into()),
        }
    }
}

impl List for PostgresProductRepository {
    type Pagination = ProductPagination;
    type Filters = ProductFilters;

    #[tracing::instrument(name = "products.list", skip_all, fields(db.system.name = "postgresql"))]
    async fn list(&self, query: &ProductListQuery) -> anyhow::Result<Vec<Product>> {
        let client = self.pool.get().await?;
        let filter_name = query.filters.filters().name.as_deref().unwrap_or("");
        let user_id = query.filters.owner().id();
        let has_after = query.after.is_some();
        let (after_id, after_name) = match &query.after {
            None => (Uuid::nil(), ""),
            Some(ProductPosition::Id { id }) => (*id, ""),
            Some(ProductPosition::Name { value, id }) => (*id, value.as_str()),
        };
        let page_limit = query.fetch_limit();

        macro_rules! page {
            ($statement:ident $(, $value:expr)?) => {
                database::queries::products::$statement()
                    .bind(&client, &user_id, &filter_name, &has_after, $( &$value, )? &after_id, &page_limit)
                    .map(|row| Product {
                        id: row.id,
                        user_id: row.user_id,
                        name: row.name.to_owned(),
                        description: row.description.to_owned(),
                    })
                    .all().await?
            };
        }
        Ok(match (query.sort, query.direction) {
            (ProductSort::Id, SortDirection::Asc) => page!(list_products_by_id_asc),
            (ProductSort::Id, SortDirection::Desc) => page!(list_products_by_id_desc),
            (ProductSort::Name, SortDirection::Asc) => {
                page!(list_products_by_name_asc, after_name)
            }
            (ProductSort::Name, SortDirection::Desc) => {
                page!(list_products_by_name_desc, after_name)
            }
        })
    }
}

impl ProductRepository for PostgresProductRepository {
    #[tracing::instrument(name = "products.count_by_owner", skip_all, fields(db.system.name = "postgresql"))]
    async fn count_by_owner(&self, owner: Owner) -> anyhow::Result<i64> {
        let client = self.pool.get().await?;
        Ok(database::queries::products::count_products_by_owner()
            .bind(&client, &owner.id())
            .one()
            .await?)
    }

    #[tracing::instrument(name = "products.delete_by_owner", skip_all, fields(db.system.name = "postgresql"))]
    async fn delete_by_owner(&self, owner: Owner) -> anyhow::Result<u64> {
        let client = self.pool.get().await?;
        Ok(database::queries::products::delete_products_by_owner()
            .bind(&client, &owner.id())
            .await?)
    }
}
