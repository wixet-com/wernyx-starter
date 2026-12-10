// This file was generated with `cornucopia`. Do not modify.

#[derive(Debug)]
pub struct CreateNoteParams<T1: crate::StringSql, T2: crate::StringSql> {
    pub user_id: uuid::Uuid,
    pub title: T1,
    pub body: T2,
}
#[derive(Clone, Copy, Debug)]
pub struct GetNoteParams {
    pub id: uuid::Uuid,
    pub user_id: uuid::Uuid,
}
#[derive(Debug)]
pub struct UpdateNoteParams<T1: crate::StringSql, T2: crate::StringSql> {
    pub title: Option<T1>,
    pub body: Option<T2>,
    pub id: uuid::Uuid,
    pub user_id: uuid::Uuid,
}
#[derive(Clone, Copy, Debug)]
pub struct DeleteNoteByIdParams {
    pub id: uuid::Uuid,
    pub user_id: uuid::Uuid,
}
#[derive(Debug)]
pub struct ListNotesByIdAscParams<T1: crate::StringSql> {
    pub user_id: uuid::Uuid,
    pub filter_title: T1,
    pub has_after: bool,
    pub after_id: uuid::Uuid,
    pub page_limit: i64,
}
#[derive(Debug)]
pub struct ListNotesByIdDescParams<T1: crate::StringSql> {
    pub user_id: uuid::Uuid,
    pub filter_title: T1,
    pub has_after: bool,
    pub after_id: uuid::Uuid,
    pub page_limit: i64,
}
#[derive(Debug)]
pub struct ListNotesByTitleAscParams<T1: crate::StringSql, T2: crate::StringSql> {
    pub user_id: uuid::Uuid,
    pub filter_title: T1,
    pub has_after: bool,
    pub after_title: T2,
    pub after_id: uuid::Uuid,
    pub page_limit: i64,
}
#[derive(Debug)]
pub struct ListNotesByTitleDescParams<T1: crate::StringSql, T2: crate::StringSql> {
    pub user_id: uuid::Uuid,
    pub filter_title: T1,
    pub has_after: bool,
    pub after_title: T2,
    pub after_id: uuid::Uuid,
    pub page_limit: i64,
}
#[derive(Debug, Clone, PartialEq)]
pub struct CreateNote {
    pub id: uuid::Uuid,
    pub user_id: uuid::Uuid,
    pub title: String,
    pub body: String,
}
pub struct CreateNoteBorrowed<'a> {
    pub id: uuid::Uuid,
    pub user_id: uuid::Uuid,
    pub title: &'a str,
    pub body: &'a str,
}
impl<'a> From<CreateNoteBorrowed<'a>> for CreateNote {
    fn from(
        CreateNoteBorrowed {
            id,
            user_id,
            title,
            body,
        }: CreateNoteBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            user_id,
            title: title.into(),
            body: body.into(),
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct GetNote {
    pub id: uuid::Uuid,
    pub user_id: uuid::Uuid,
    pub title: String,
    pub body: String,
}
pub struct GetNoteBorrowed<'a> {
    pub id: uuid::Uuid,
    pub user_id: uuid::Uuid,
    pub title: &'a str,
    pub body: &'a str,
}
impl<'a> From<GetNoteBorrowed<'a>> for GetNote {
    fn from(
        GetNoteBorrowed {
            id,
            user_id,
            title,
            body,
        }: GetNoteBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            user_id,
            title: title.into(),
            body: body.into(),
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateNote {
    pub id: uuid::Uuid,
    pub user_id: uuid::Uuid,
    pub title: String,
    pub body: String,
}
pub struct UpdateNoteBorrowed<'a> {
    pub id: uuid::Uuid,
    pub user_id: uuid::Uuid,
    pub title: &'a str,
    pub body: &'a str,
}
impl<'a> From<UpdateNoteBorrowed<'a>> for UpdateNote {
    fn from(
        UpdateNoteBorrowed {
            id,
            user_id,
            title,
            body,
        }: UpdateNoteBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            user_id,
            title: title.into(),
            body: body.into(),
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct ListNotesByIdAsc {
    pub id: uuid::Uuid,
    pub user_id: uuid::Uuid,
    pub title: String,
    pub body: String,
}
pub struct ListNotesByIdAscBorrowed<'a> {
    pub id: uuid::Uuid,
    pub user_id: uuid::Uuid,
    pub title: &'a str,
    pub body: &'a str,
}
impl<'a> From<ListNotesByIdAscBorrowed<'a>> for ListNotesByIdAsc {
    fn from(
        ListNotesByIdAscBorrowed {
            id,
            user_id,
            title,
            body,
        }: ListNotesByIdAscBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            user_id,
            title: title.into(),
            body: body.into(),
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct ListNotesByIdDesc {
    pub id: uuid::Uuid,
    pub user_id: uuid::Uuid,
    pub title: String,
    pub body: String,
}
pub struct ListNotesByIdDescBorrowed<'a> {
    pub id: uuid::Uuid,
    pub user_id: uuid::Uuid,
    pub title: &'a str,
    pub body: &'a str,
}
impl<'a> From<ListNotesByIdDescBorrowed<'a>> for ListNotesByIdDesc {
    fn from(
        ListNotesByIdDescBorrowed {
            id,
            user_id,
            title,
            body,
        }: ListNotesByIdDescBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            user_id,
            title: title.into(),
            body: body.into(),
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct ListNotesByTitleAsc {
    pub id: uuid::Uuid,
    pub user_id: uuid::Uuid,
    pub title: String,
    pub body: String,
}
pub struct ListNotesByTitleAscBorrowed<'a> {
    pub id: uuid::Uuid,
    pub user_id: uuid::Uuid,
    pub title: &'a str,
    pub body: &'a str,
}
impl<'a> From<ListNotesByTitleAscBorrowed<'a>> for ListNotesByTitleAsc {
    fn from(
        ListNotesByTitleAscBorrowed {
            id,
            user_id,
            title,
            body,
        }: ListNotesByTitleAscBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            user_id,
            title: title.into(),
            body: body.into(),
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct ListNotesByTitleDesc {
    pub id: uuid::Uuid,
    pub user_id: uuid::Uuid,
    pub title: String,
    pub body: String,
}
pub struct ListNotesByTitleDescBorrowed<'a> {
    pub id: uuid::Uuid,
    pub user_id: uuid::Uuid,
    pub title: &'a str,
    pub body: &'a str,
}
impl<'a> From<ListNotesByTitleDescBorrowed<'a>> for ListNotesByTitleDesc {
    fn from(
        ListNotesByTitleDescBorrowed {
            id,
            user_id,
            title,
            body,
        }: ListNotesByTitleDescBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            user_id,
            title: title.into(),
            body: body.into(),
        }
    }
}
use crate::client::async_::GenericClient;
use futures::{self, StreamExt, TryStreamExt};
pub struct CreateNoteQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<CreateNoteBorrowed, tokio_postgres::Error>,
    mapper: fn(CreateNoteBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> CreateNoteQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(CreateNoteBorrowed) -> R,
    ) -> CreateNoteQuery<'c, 'a, 's, C, R, N> {
        CreateNoteQuery {
            client: self.client,
            params: self.params,
            query: self.query,
            cached: self.cached,
            extractor: self.extractor,
            mapper,
        }
    }
    pub async fn one(self) -> Result<T, tokio_postgres::Error> {
        let row =
            crate::client::async_::one(self.client, self.query, &self.params, self.cached).await?;
        Ok((self.mapper)((self.extractor)(&row)?))
    }
    pub async fn all(self) -> Result<Vec<T>, tokio_postgres::Error> {
        self.iter().await?.try_collect().await
    }
    pub async fn opt(self) -> Result<Option<T>, tokio_postgres::Error> {
        let opt_row =
            crate::client::async_::opt(self.client, self.query, &self.params, self.cached).await?;
        Ok(opt_row
            .map(|row| {
                let extracted = (self.extractor)(&row)?;
                Ok((self.mapper)(extracted))
            })
            .transpose()?)
    }
    pub async fn iter(
        self,
    ) -> Result<
        impl futures::Stream<Item = Result<T, tokio_postgres::Error>> + 'c,
        tokio_postgres::Error,
    > {
        let stream = crate::client::async_::raw(
            self.client,
            self.query,
            crate::slice_iter(&self.params),
            self.cached,
        )
        .await?;
        let mapped = stream
            .map(move |res| {
                res.and_then(|row| {
                    let extracted = (self.extractor)(&row)?;
                    Ok((self.mapper)(extracted))
                })
            })
            .into_stream();
        Ok(mapped)
    }
}
pub struct GetNoteQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<GetNoteBorrowed, tokio_postgres::Error>,
    mapper: fn(GetNoteBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> GetNoteQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(self, mapper: fn(GetNoteBorrowed) -> R) -> GetNoteQuery<'c, 'a, 's, C, R, N> {
        GetNoteQuery {
            client: self.client,
            params: self.params,
            query: self.query,
            cached: self.cached,
            extractor: self.extractor,
            mapper,
        }
    }
    pub async fn one(self) -> Result<T, tokio_postgres::Error> {
        let row =
            crate::client::async_::one(self.client, self.query, &self.params, self.cached).await?;
        Ok((self.mapper)((self.extractor)(&row)?))
    }
    pub async fn all(self) -> Result<Vec<T>, tokio_postgres::Error> {
        self.iter().await?.try_collect().await
    }
    pub async fn opt(self) -> Result<Option<T>, tokio_postgres::Error> {
        let opt_row =
            crate::client::async_::opt(self.client, self.query, &self.params, self.cached).await?;
        Ok(opt_row
            .map(|row| {
                let extracted = (self.extractor)(&row)?;
                Ok((self.mapper)(extracted))
            })
            .transpose()?)
    }
    pub async fn iter(
        self,
    ) -> Result<
        impl futures::Stream<Item = Result<T, tokio_postgres::Error>> + 'c,
        tokio_postgres::Error,
    > {
        let stream = crate::client::async_::raw(
            self.client,
            self.query,
            crate::slice_iter(&self.params),
            self.cached,
        )
        .await?;
        let mapped = stream
            .map(move |res| {
                res.and_then(|row| {
                    let extracted = (self.extractor)(&row)?;
                    Ok((self.mapper)(extracted))
                })
            })
            .into_stream();
        Ok(mapped)
    }
}
pub struct UpdateNoteQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<UpdateNoteBorrowed, tokio_postgres::Error>,
    mapper: fn(UpdateNoteBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> UpdateNoteQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(UpdateNoteBorrowed) -> R,
    ) -> UpdateNoteQuery<'c, 'a, 's, C, R, N> {
        UpdateNoteQuery {
            client: self.client,
            params: self.params,
            query: self.query,
            cached: self.cached,
            extractor: self.extractor,
            mapper,
        }
    }
    pub async fn one(self) -> Result<T, tokio_postgres::Error> {
        let row =
            crate::client::async_::one(self.client, self.query, &self.params, self.cached).await?;
        Ok((self.mapper)((self.extractor)(&row)?))
    }
    pub async fn all(self) -> Result<Vec<T>, tokio_postgres::Error> {
        self.iter().await?.try_collect().await
    }
    pub async fn opt(self) -> Result<Option<T>, tokio_postgres::Error> {
        let opt_row =
            crate::client::async_::opt(self.client, self.query, &self.params, self.cached).await?;
        Ok(opt_row
            .map(|row| {
                let extracted = (self.extractor)(&row)?;
                Ok((self.mapper)(extracted))
            })
            .transpose()?)
    }
    pub async fn iter(
        self,
    ) -> Result<
        impl futures::Stream<Item = Result<T, tokio_postgres::Error>> + 'c,
        tokio_postgres::Error,
    > {
        let stream = crate::client::async_::raw(
            self.client,
            self.query,
            crate::slice_iter(&self.params),
            self.cached,
        )
        .await?;
        let mapped = stream
            .map(move |res| {
                res.and_then(|row| {
                    let extracted = (self.extractor)(&row)?;
                    Ok((self.mapper)(extracted))
                })
            })
            .into_stream();
        Ok(mapped)
    }
}
pub struct ListNotesByIdAscQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<ListNotesByIdAscBorrowed, tokio_postgres::Error>,
    mapper: fn(ListNotesByIdAscBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> ListNotesByIdAscQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(ListNotesByIdAscBorrowed) -> R,
    ) -> ListNotesByIdAscQuery<'c, 'a, 's, C, R, N> {
        ListNotesByIdAscQuery {
            client: self.client,
            params: self.params,
            query: self.query,
            cached: self.cached,
            extractor: self.extractor,
            mapper,
        }
    }
    pub async fn one(self) -> Result<T, tokio_postgres::Error> {
        let row =
            crate::client::async_::one(self.client, self.query, &self.params, self.cached).await?;
        Ok((self.mapper)((self.extractor)(&row)?))
    }
    pub async fn all(self) -> Result<Vec<T>, tokio_postgres::Error> {
        self.iter().await?.try_collect().await
    }
    pub async fn opt(self) -> Result<Option<T>, tokio_postgres::Error> {
        let opt_row =
            crate::client::async_::opt(self.client, self.query, &self.params, self.cached).await?;
        Ok(opt_row
            .map(|row| {
                let extracted = (self.extractor)(&row)?;
                Ok((self.mapper)(extracted))
            })
            .transpose()?)
    }
    pub async fn iter(
        self,
    ) -> Result<
        impl futures::Stream<Item = Result<T, tokio_postgres::Error>> + 'c,
        tokio_postgres::Error,
    > {
        let stream = crate::client::async_::raw(
            self.client,
            self.query,
            crate::slice_iter(&self.params),
            self.cached,
        )
        .await?;
        let mapped = stream
            .map(move |res| {
                res.and_then(|row| {
                    let extracted = (self.extractor)(&row)?;
                    Ok((self.mapper)(extracted))
                })
            })
            .into_stream();
        Ok(mapped)
    }
}
pub struct ListNotesByIdDescQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<ListNotesByIdDescBorrowed, tokio_postgres::Error>,
    mapper: fn(ListNotesByIdDescBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> ListNotesByIdDescQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(ListNotesByIdDescBorrowed) -> R,
    ) -> ListNotesByIdDescQuery<'c, 'a, 's, C, R, N> {
        ListNotesByIdDescQuery {
            client: self.client,
            params: self.params,
            query: self.query,
            cached: self.cached,
            extractor: self.extractor,
            mapper,
        }
    }
    pub async fn one(self) -> Result<T, tokio_postgres::Error> {
        let row =
            crate::client::async_::one(self.client, self.query, &self.params, self.cached).await?;
        Ok((self.mapper)((self.extractor)(&row)?))
    }
    pub async fn all(self) -> Result<Vec<T>, tokio_postgres::Error> {
        self.iter().await?.try_collect().await
    }
    pub async fn opt(self) -> Result<Option<T>, tokio_postgres::Error> {
        let opt_row =
            crate::client::async_::opt(self.client, self.query, &self.params, self.cached).await?;
        Ok(opt_row
            .map(|row| {
                let extracted = (self.extractor)(&row)?;
                Ok((self.mapper)(extracted))
            })
            .transpose()?)
    }
    pub async fn iter(
        self,
    ) -> Result<
        impl futures::Stream<Item = Result<T, tokio_postgres::Error>> + 'c,
        tokio_postgres::Error,
    > {
        let stream = crate::client::async_::raw(
            self.client,
            self.query,
            crate::slice_iter(&self.params),
            self.cached,
        )
        .await?;
        let mapped = stream
            .map(move |res| {
                res.and_then(|row| {
                    let extracted = (self.extractor)(&row)?;
                    Ok((self.mapper)(extracted))
                })
            })
            .into_stream();
        Ok(mapped)
    }
}
pub struct ListNotesByTitleAscQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor:
        fn(&tokio_postgres::Row) -> Result<ListNotesByTitleAscBorrowed, tokio_postgres::Error>,
    mapper: fn(ListNotesByTitleAscBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> ListNotesByTitleAscQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(ListNotesByTitleAscBorrowed) -> R,
    ) -> ListNotesByTitleAscQuery<'c, 'a, 's, C, R, N> {
        ListNotesByTitleAscQuery {
            client: self.client,
            params: self.params,
            query: self.query,
            cached: self.cached,
            extractor: self.extractor,
            mapper,
        }
    }
    pub async fn one(self) -> Result<T, tokio_postgres::Error> {
        let row =
            crate::client::async_::one(self.client, self.query, &self.params, self.cached).await?;
        Ok((self.mapper)((self.extractor)(&row)?))
    }
    pub async fn all(self) -> Result<Vec<T>, tokio_postgres::Error> {
        self.iter().await?.try_collect().await
    }
    pub async fn opt(self) -> Result<Option<T>, tokio_postgres::Error> {
        let opt_row =
            crate::client::async_::opt(self.client, self.query, &self.params, self.cached).await?;
        Ok(opt_row
            .map(|row| {
                let extracted = (self.extractor)(&row)?;
                Ok((self.mapper)(extracted))
            })
            .transpose()?)
    }
    pub async fn iter(
        self,
    ) -> Result<
        impl futures::Stream<Item = Result<T, tokio_postgres::Error>> + 'c,
        tokio_postgres::Error,
    > {
        let stream = crate::client::async_::raw(
            self.client,
            self.query,
            crate::slice_iter(&self.params),
            self.cached,
        )
        .await?;
        let mapped = stream
            .map(move |res| {
                res.and_then(|row| {
                    let extracted = (self.extractor)(&row)?;
                    Ok((self.mapper)(extracted))
                })
            })
            .into_stream();
        Ok(mapped)
    }
}
pub struct ListNotesByTitleDescQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor:
        fn(&tokio_postgres::Row) -> Result<ListNotesByTitleDescBorrowed, tokio_postgres::Error>,
    mapper: fn(ListNotesByTitleDescBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> ListNotesByTitleDescQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(ListNotesByTitleDescBorrowed) -> R,
    ) -> ListNotesByTitleDescQuery<'c, 'a, 's, C, R, N> {
        ListNotesByTitleDescQuery {
            client: self.client,
            params: self.params,
            query: self.query,
            cached: self.cached,
            extractor: self.extractor,
            mapper,
        }
    }
    pub async fn one(self) -> Result<T, tokio_postgres::Error> {
        let row =
            crate::client::async_::one(self.client, self.query, &self.params, self.cached).await?;
        Ok((self.mapper)((self.extractor)(&row)?))
    }
    pub async fn all(self) -> Result<Vec<T>, tokio_postgres::Error> {
        self.iter().await?.try_collect().await
    }
    pub async fn opt(self) -> Result<Option<T>, tokio_postgres::Error> {
        let opt_row =
            crate::client::async_::opt(self.client, self.query, &self.params, self.cached).await?;
        Ok(opt_row
            .map(|row| {
                let extracted = (self.extractor)(&row)?;
                Ok((self.mapper)(extracted))
            })
            .transpose()?)
    }
    pub async fn iter(
        self,
    ) -> Result<
        impl futures::Stream<Item = Result<T, tokio_postgres::Error>> + 'c,
        tokio_postgres::Error,
    > {
        let stream = crate::client::async_::raw(
            self.client,
            self.query,
            crate::slice_iter(&self.params),
            self.cached,
        )
        .await?;
        let mapped = stream
            .map(move |res| {
                res.and_then(|row| {
                    let extracted = (self.extractor)(&row)?;
                    Ok((self.mapper)(extracted))
                })
            })
            .into_stream();
        Ok(mapped)
    }
}
pub struct CreateNoteStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn create_note() -> CreateNoteStmt {
    CreateNoteStmt(
        "INSERT INTO notes (user_id, title, body) VALUES ($1, $2, $3) RETURNING id, user_id, title, body",
        None,
    )
}
impl CreateNoteStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub fn bind<'c, 'a, 's, C: GenericClient, T1: crate::StringSql, T2: crate::StringSql>(
        &'s self,
        client: &'c C,
        user_id: &'a uuid::Uuid,
        title: &'a T1,
        body: &'a T2,
    ) -> CreateNoteQuery<'c, 'a, 's, C, CreateNote, 3> {
        CreateNoteQuery {
            client,
            params: [user_id, title, body],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<CreateNoteBorrowed, tokio_postgres::Error> {
                    Ok(CreateNoteBorrowed {
                        id: row.try_get(0)?,
                        user_id: row.try_get(1)?,
                        title: row.try_get(2)?,
                        body: row.try_get(3)?,
                    })
                },
            mapper: |it| CreateNote::from(it),
        }
    }
}
impl<'c, 'a, 's, C: GenericClient, T1: crate::StringSql, T2: crate::StringSql>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        CreateNoteParams<T1, T2>,
        CreateNoteQuery<'c, 'a, 's, C, CreateNote, 3>,
        C,
    > for CreateNoteStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a CreateNoteParams<T1, T2>,
    ) -> CreateNoteQuery<'c, 'a, 's, C, CreateNote, 3> {
        self.bind(client, &params.user_id, &params.title, &params.body)
    }
}
pub struct GetNoteStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn get_note() -> GetNoteStmt {
    GetNoteStmt(
        "SELECT id, user_id, title, body FROM notes WHERE id = $1 AND user_id = $2",
        None,
    )
}
impl GetNoteStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub fn bind<'c, 'a, 's, C: GenericClient>(
        &'s self,
        client: &'c C,
        id: &'a uuid::Uuid,
        user_id: &'a uuid::Uuid,
    ) -> GetNoteQuery<'c, 'a, 's, C, GetNote, 2> {
        GetNoteQuery {
            client,
            params: [id, user_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<GetNoteBorrowed, tokio_postgres::Error> {
                    Ok(GetNoteBorrowed {
                        id: row.try_get(0)?,
                        user_id: row.try_get(1)?,
                        title: row.try_get(2)?,
                        body: row.try_get(3)?,
                    })
                },
            mapper: |it| GetNote::from(it),
        }
    }
}
impl<'c, 'a, 's, C: GenericClient>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        GetNoteParams,
        GetNoteQuery<'c, 'a, 's, C, GetNote, 2>,
        C,
    > for GetNoteStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a GetNoteParams,
    ) -> GetNoteQuery<'c, 'a, 's, C, GetNote, 2> {
        self.bind(client, &params.id, &params.user_id)
    }
}
pub struct UpdateNoteStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn update_note() -> UpdateNoteStmt {
    UpdateNoteStmt(
        "UPDATE notes SET title = COALESCE($1, title), body = COALESCE($2, body) WHERE id = $3 AND user_id = $4 RETURNING id, user_id, title, body",
        None,
    )
}
impl UpdateNoteStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub fn bind<'c, 'a, 's, C: GenericClient, T1: crate::StringSql, T2: crate::StringSql>(
        &'s self,
        client: &'c C,
        title: &'a Option<T1>,
        body: &'a Option<T2>,
        id: &'a uuid::Uuid,
        user_id: &'a uuid::Uuid,
    ) -> UpdateNoteQuery<'c, 'a, 's, C, UpdateNote, 4> {
        UpdateNoteQuery {
            client,
            params: [title, body, id, user_id],
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<UpdateNoteBorrowed, tokio_postgres::Error> {
                    Ok(UpdateNoteBorrowed {
                        id: row.try_get(0)?,
                        user_id: row.try_get(1)?,
                        title: row.try_get(2)?,
                        body: row.try_get(3)?,
                    })
                },
            mapper: |it| UpdateNote::from(it),
        }
    }
}
impl<'c, 'a, 's, C: GenericClient, T1: crate::StringSql, T2: crate::StringSql>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        UpdateNoteParams<T1, T2>,
        UpdateNoteQuery<'c, 'a, 's, C, UpdateNote, 4>,
        C,
    > for UpdateNoteStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a UpdateNoteParams<T1, T2>,
    ) -> UpdateNoteQuery<'c, 'a, 's, C, UpdateNote, 4> {
        self.bind(
            client,
            &params.title,
            &params.body,
            &params.id,
            &params.user_id,
        )
    }
}
pub struct DeleteNoteByIdStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn delete_note_by_id() -> DeleteNoteByIdStmt {
    DeleteNoteByIdStmt("DELETE FROM notes WHERE id = $1 AND user_id = $2", None)
}
impl DeleteNoteByIdStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub async fn bind<'c, 'a, 's, C: GenericClient>(
        &'s self,
        client: &'c C,
        id: &'a uuid::Uuid,
        user_id: &'a uuid::Uuid,
    ) -> Result<u64, tokio_postgres::Error> {
        client.execute(self.0, &[id, user_id]).await
    }
}
impl<'a, C: GenericClient + Send + Sync>
    crate::client::async_::Params<
        'a,
        'a,
        'a,
        DeleteNoteByIdParams,
        std::pin::Pin<
            Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
        >,
        C,
    > for DeleteNoteByIdStmt
{
    fn params(
        &'a self,
        client: &'a C,
        params: &'a DeleteNoteByIdParams,
    ) -> std::pin::Pin<
        Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
    > {
        Box::pin(self.bind(client, &params.id, &params.user_id))
    }
}
pub struct DeleteNotesByOwnerStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn delete_notes_by_owner() -> DeleteNotesByOwnerStmt {
    DeleteNotesByOwnerStmt("DELETE FROM notes WHERE user_id = $1", None)
}
impl DeleteNotesByOwnerStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub async fn bind<'c, 'a, 's, C: GenericClient>(
        &'s self,
        client: &'c C,
        user_id: &'a uuid::Uuid,
    ) -> Result<u64, tokio_postgres::Error> {
        client.execute(self.0, &[user_id]).await
    }
}
pub struct ListNotesByIdAscStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn list_notes_by_id_asc() -> ListNotesByIdAscStmt {
    ListNotesByIdAscStmt(
        "WITH filtered AS NOT MATERIALIZED ( SELECT id, user_id, title, body FROM notes WHERE user_id = $1 AND strpos(lower(title), lower($2::text)) > 0 ) SELECT id, user_id, title, body FROM ( (SELECT * FROM filtered WHERE $3::boolean AND id > $4::uuid ORDER BY id ASC LIMIT $5::bigint) UNION ALL (SELECT * FROM filtered WHERE NOT $3::boolean ORDER BY id ASC LIMIT $5::bigint) ) page ORDER BY id ASC",
        None,
    )
}
impl ListNotesByIdAscStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub fn bind<'c, 'a, 's, C: GenericClient, T1: crate::StringSql>(
        &'s self,
        client: &'c C,
        user_id: &'a uuid::Uuid,
        filter_title: &'a T1,
        has_after: &'a bool,
        after_id: &'a uuid::Uuid,
        page_limit: &'a i64,
    ) -> ListNotesByIdAscQuery<'c, 'a, 's, C, ListNotesByIdAsc, 5> {
        ListNotesByIdAscQuery {
            client,
            params: [user_id, filter_title, has_after, after_id, page_limit],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<ListNotesByIdAscBorrowed, tokio_postgres::Error> {
                Ok(ListNotesByIdAscBorrowed {
                    id: row.try_get(0)?,
                    user_id: row.try_get(1)?,
                    title: row.try_get(2)?,
                    body: row.try_get(3)?,
                })
            },
            mapper: |it| ListNotesByIdAsc::from(it),
        }
    }
}
impl<'c, 'a, 's, C: GenericClient, T1: crate::StringSql>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        ListNotesByIdAscParams<T1>,
        ListNotesByIdAscQuery<'c, 'a, 's, C, ListNotesByIdAsc, 5>,
        C,
    > for ListNotesByIdAscStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a ListNotesByIdAscParams<T1>,
    ) -> ListNotesByIdAscQuery<'c, 'a, 's, C, ListNotesByIdAsc, 5> {
        self.bind(
            client,
            &params.user_id,
            &params.filter_title,
            &params.has_after,
            &params.after_id,
            &params.page_limit,
        )
    }
}
pub struct ListNotesByIdDescStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn list_notes_by_id_desc() -> ListNotesByIdDescStmt {
    ListNotesByIdDescStmt(
        "WITH filtered AS NOT MATERIALIZED ( SELECT id, user_id, title, body FROM notes WHERE user_id = $1 AND strpos(lower(title), lower($2::text)) > 0 ) SELECT id, user_id, title, body FROM ( (SELECT * FROM filtered WHERE $3::boolean AND id < $4::uuid ORDER BY id DESC LIMIT $5::bigint) UNION ALL (SELECT * FROM filtered WHERE NOT $3::boolean ORDER BY id DESC LIMIT $5::bigint) ) page ORDER BY id DESC",
        None,
    )
}
impl ListNotesByIdDescStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub fn bind<'c, 'a, 's, C: GenericClient, T1: crate::StringSql>(
        &'s self,
        client: &'c C,
        user_id: &'a uuid::Uuid,
        filter_title: &'a T1,
        has_after: &'a bool,
        after_id: &'a uuid::Uuid,
        page_limit: &'a i64,
    ) -> ListNotesByIdDescQuery<'c, 'a, 's, C, ListNotesByIdDesc, 5> {
        ListNotesByIdDescQuery {
            client,
            params: [user_id, filter_title, has_after, after_id, page_limit],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<ListNotesByIdDescBorrowed, tokio_postgres::Error> {
                Ok(ListNotesByIdDescBorrowed {
                    id: row.try_get(0)?,
                    user_id: row.try_get(1)?,
                    title: row.try_get(2)?,
                    body: row.try_get(3)?,
                })
            },
            mapper: |it| ListNotesByIdDesc::from(it),
        }
    }
}
impl<'c, 'a, 's, C: GenericClient, T1: crate::StringSql>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        ListNotesByIdDescParams<T1>,
        ListNotesByIdDescQuery<'c, 'a, 's, C, ListNotesByIdDesc, 5>,
        C,
    > for ListNotesByIdDescStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a ListNotesByIdDescParams<T1>,
    ) -> ListNotesByIdDescQuery<'c, 'a, 's, C, ListNotesByIdDesc, 5> {
        self.bind(
            client,
            &params.user_id,
            &params.filter_title,
            &params.has_after,
            &params.after_id,
            &params.page_limit,
        )
    }
}
pub struct ListNotesByTitleAscStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn list_notes_by_title_asc() -> ListNotesByTitleAscStmt {
    ListNotesByTitleAscStmt(
        "WITH filtered AS NOT MATERIALIZED ( SELECT id, user_id, title, body FROM notes WHERE user_id = $1 AND strpos(lower(title), lower($2::text)) > 0 ) SELECT id, user_id, title, body FROM ( (SELECT * FROM filtered WHERE $3::boolean AND (title, id) > ($4::text, $5::uuid) ORDER BY title ASC, id ASC LIMIT $6::bigint) UNION ALL (SELECT * FROM filtered WHERE NOT $3::boolean ORDER BY title ASC, id ASC LIMIT $6::bigint) ) page ORDER BY title ASC, id ASC",
        None,
    )
}
impl ListNotesByTitleAscStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub fn bind<'c, 'a, 's, C: GenericClient, T1: crate::StringSql, T2: crate::StringSql>(
        &'s self,
        client: &'c C,
        user_id: &'a uuid::Uuid,
        filter_title: &'a T1,
        has_after: &'a bool,
        after_title: &'a T2,
        after_id: &'a uuid::Uuid,
        page_limit: &'a i64,
    ) -> ListNotesByTitleAscQuery<'c, 'a, 's, C, ListNotesByTitleAsc, 6> {
        ListNotesByTitleAscQuery {
            client,
            params: [
                user_id,
                filter_title,
                has_after,
                after_title,
                after_id,
                page_limit,
            ],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<ListNotesByTitleAscBorrowed, tokio_postgres::Error> {
                Ok(ListNotesByTitleAscBorrowed {
                    id: row.try_get(0)?,
                    user_id: row.try_get(1)?,
                    title: row.try_get(2)?,
                    body: row.try_get(3)?,
                })
            },
            mapper: |it| ListNotesByTitleAsc::from(it),
        }
    }
}
impl<'c, 'a, 's, C: GenericClient, T1: crate::StringSql, T2: crate::StringSql>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        ListNotesByTitleAscParams<T1, T2>,
        ListNotesByTitleAscQuery<'c, 'a, 's, C, ListNotesByTitleAsc, 6>,
        C,
    > for ListNotesByTitleAscStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a ListNotesByTitleAscParams<T1, T2>,
    ) -> ListNotesByTitleAscQuery<'c, 'a, 's, C, ListNotesByTitleAsc, 6> {
        self.bind(
            client,
            &params.user_id,
            &params.filter_title,
            &params.has_after,
            &params.after_title,
            &params.after_id,
            &params.page_limit,
        )
    }
}
pub struct ListNotesByTitleDescStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn list_notes_by_title_desc() -> ListNotesByTitleDescStmt {
    ListNotesByTitleDescStmt(
        "WITH filtered AS NOT MATERIALIZED ( SELECT id, user_id, title, body FROM notes WHERE user_id = $1 AND strpos(lower(title), lower($2::text)) > 0 ) SELECT id, user_id, title, body FROM ( (SELECT * FROM filtered WHERE $3::boolean AND (title, id) < ($4::text, $5::uuid) ORDER BY title DESC, id DESC LIMIT $6::bigint) UNION ALL (SELECT * FROM filtered WHERE NOT $3::boolean ORDER BY title DESC, id DESC LIMIT $6::bigint) ) page ORDER BY title DESC, id DESC",
        None,
    )
}
impl ListNotesByTitleDescStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub fn bind<'c, 'a, 's, C: GenericClient, T1: crate::StringSql, T2: crate::StringSql>(
        &'s self,
        client: &'c C,
        user_id: &'a uuid::Uuid,
        filter_title: &'a T1,
        has_after: &'a bool,
        after_title: &'a T2,
        after_id: &'a uuid::Uuid,
        page_limit: &'a i64,
    ) -> ListNotesByTitleDescQuery<'c, 'a, 's, C, ListNotesByTitleDesc, 6> {
        ListNotesByTitleDescQuery {
            client,
            params: [
                user_id,
                filter_title,
                has_after,
                after_title,
                after_id,
                page_limit,
            ],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<ListNotesByTitleDescBorrowed, tokio_postgres::Error> {
                Ok(ListNotesByTitleDescBorrowed {
                    id: row.try_get(0)?,
                    user_id: row.try_get(1)?,
                    title: row.try_get(2)?,
                    body: row.try_get(3)?,
                })
            },
            mapper: |it| ListNotesByTitleDesc::from(it),
        }
    }
}
impl<'c, 'a, 's, C: GenericClient, T1: crate::StringSql, T2: crate::StringSql>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        ListNotesByTitleDescParams<T1, T2>,
        ListNotesByTitleDescQuery<'c, 'a, 's, C, ListNotesByTitleDesc, 6>,
        C,
    > for ListNotesByTitleDescStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a ListNotesByTitleDescParams<T1, T2>,
    ) -> ListNotesByTitleDescQuery<'c, 'a, 's, C, ListNotesByTitleDesc, 6> {
        self.bind(
            client,
            &params.user_id,
            &params.filter_title,
            &params.has_after,
            &params.after_title,
            &params.after_id,
            &params.page_limit,
        )
    }
}
