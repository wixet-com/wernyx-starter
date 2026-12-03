use deadpool_postgres::Pool;
use uuid::Uuid;

use super::super::domain::model::{NewProduct, Product};
use super::super::domain::repository::{
    ProductListQuery, ProductPosition, ProductRepository, ProductSort,
};
use wx_api::pagination::SortDirection;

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
// arguments, which may contain personal data.
impl ProductRepository for PostgresProductRepository {
    #[tracing::instrument(name = "products.create", skip_all, fields(db.system.name = "postgresql"))]
    async fn create(&self, user_id: Uuid, product: &NewProduct) -> anyhow::Result<Product> {
        let client = self.pool.get().await?;
        let row = database::queries::products::create_product()
            .bind(&client, &user_id, &product.name, &product.description)
            .one()
            .await?;
        Ok(Product {
            id: row.id,
            user_id: row.user_id,
            name: row.name,
            description: row.description,
        })
    }

    #[tracing::instrument(name = "products.list", skip_all, fields(db.system.name = "postgresql"))]
    async fn list(&self, query: &ProductListQuery) -> anyhow::Result<Vec<Product>> {
        let client = self.pool.get().await?;
        let filter_name = query.filters.name.as_deref().unwrap_or("");
        let user_id = query.filters.user_id;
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

    #[tracing::instrument(name = "products.delete", skip_all, fields(db.system.name = "postgresql"))]
    async fn delete(&self, user_id: Uuid, id: Uuid) -> anyhow::Result<bool> {
        let client = self.pool.get().await?;
        let affected = database::queries::products::delete_product_by_id()
            .bind(&client, &id, &user_id)
            .await?;
        Ok(affected > 0)
    }

    #[tracing::instrument(name = "products.count_by_owner", skip_all, fields(db.system.name = "postgresql"))]
    async fn count_by_owner(&self, user_id: Uuid) -> anyhow::Result<i64> {
        let client = self.pool.get().await?;
        Ok(database::queries::products::count_products_by_owner()
            .bind(&client, &user_id)
            .one()
            .await?)
    }

    #[tracing::instrument(name = "products.delete_by_owner", skip_all, fields(db.system.name = "postgresql"))]
    async fn delete_by_owner(&self, user_id: Uuid) -> anyhow::Result<u64> {
        let client = self.pool.get().await?;
        Ok(database::queries::products::delete_products_by_owner()
            .bind(&client, &user_id)
            .await?)
    }
}
