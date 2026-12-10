// This file was generated with `cornucopia`. Do not modify.

#[derive(Debug)]
pub struct GetUserByIdentityParams<T1: crate::StringSql, T2: crate::StringSql> {
    pub issuer: T1,
    pub subject: T2,
}
#[derive(Debug)]
pub struct ProvisionUserByIdentityParams<
    T1: crate::StringSql,
    T2: crate::StringSql,
    T3: crate::StringSql,
    T4: crate::StringSql,
> {
    pub name: T1,
    pub email: T2,
    pub issuer: T3,
    pub subject: T4,
}
#[derive(Debug, Clone, PartialEq)]
pub struct GetUserByIdentity {
    pub id: uuid::Uuid,
    pub email: String,
    pub first_name: String,
    pub last_name: String,
}
pub struct GetUserByIdentityBorrowed<'a> {
    pub id: uuid::Uuid,
    pub email: &'a str,
    pub first_name: &'a str,
    pub last_name: &'a str,
}
impl<'a> From<GetUserByIdentityBorrowed<'a>> for GetUserByIdentity {
    fn from(
        GetUserByIdentityBorrowed {
            id,
            email,
            first_name,
            last_name,
        }: GetUserByIdentityBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            email: email.into(),
            first_name: first_name.into(),
            last_name: last_name.into(),
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct ProvisionUserByIdentity {
    pub id: uuid::Uuid,
    pub email: String,
    pub first_name: String,
    pub last_name: String,
    pub inserted: bool,
}
pub struct ProvisionUserByIdentityBorrowed<'a> {
    pub id: uuid::Uuid,
    pub email: &'a str,
    pub first_name: &'a str,
    pub last_name: &'a str,
    pub inserted: bool,
}
impl<'a> From<ProvisionUserByIdentityBorrowed<'a>> for ProvisionUserByIdentity {
    fn from(
        ProvisionUserByIdentityBorrowed {
            id,
            email,
            first_name,
            last_name,
            inserted,
        }: ProvisionUserByIdentityBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            email: email.into(),
            first_name: first_name.into(),
            last_name: last_name.into(),
            inserted,
        }
    }
}
use crate::client::async_::GenericClient;
use futures::{self, StreamExt, TryStreamExt};
pub struct GetUserByIdentityQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<GetUserByIdentityBorrowed, tokio_postgres::Error>,
    mapper: fn(GetUserByIdentityBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> GetUserByIdentityQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(GetUserByIdentityBorrowed) -> R,
    ) -> GetUserByIdentityQuery<'c, 'a, 's, C, R, N> {
        GetUserByIdentityQuery {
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
pub struct ProvisionUserByIdentityQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor:
        fn(&tokio_postgres::Row) -> Result<ProvisionUserByIdentityBorrowed, tokio_postgres::Error>,
    mapper: fn(ProvisionUserByIdentityBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> ProvisionUserByIdentityQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(ProvisionUserByIdentityBorrowed) -> R,
    ) -> ProvisionUserByIdentityQuery<'c, 'a, 's, C, R, N> {
        ProvisionUserByIdentityQuery {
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
pub struct DeleteUserByIdStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn delete_user_by_id() -> DeleteUserByIdStmt {
    DeleteUserByIdStmt("DELETE FROM users WHERE id = $1", None)
}
impl DeleteUserByIdStmt {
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
    ) -> Result<u64, tokio_postgres::Error> {
        client.execute(self.0, &[id]).await
    }
}
pub struct GetUserByIdentityStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn get_user_by_identity() -> GetUserByIdentityStmt {
    GetUserByIdentityStmt(
        "SELECT id, email, first_name, last_name FROM users WHERE auth_issuer = $1 AND auth_subject = $2 AND email IS NOT NULL",
        None,
    )
}
impl GetUserByIdentityStmt {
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
        issuer: &'a T1,
        subject: &'a T2,
    ) -> GetUserByIdentityQuery<'c, 'a, 's, C, GetUserByIdentity, 2> {
        GetUserByIdentityQuery {
            client,
            params: [issuer, subject],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<GetUserByIdentityBorrowed, tokio_postgres::Error> {
                Ok(GetUserByIdentityBorrowed {
                    id: row.try_get(0)?,
                    email: row.try_get(1)?,
                    first_name: row.try_get(2)?,
                    last_name: row.try_get(3)?,
                })
            },
            mapper: |it| GetUserByIdentity::from(it),
        }
    }
}
impl<'c, 'a, 's, C: GenericClient, T1: crate::StringSql, T2: crate::StringSql>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        GetUserByIdentityParams<T1, T2>,
        GetUserByIdentityQuery<'c, 'a, 's, C, GetUserByIdentity, 2>,
        C,
    > for GetUserByIdentityStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a GetUserByIdentityParams<T1, T2>,
    ) -> GetUserByIdentityQuery<'c, 'a, 's, C, GetUserByIdentity, 2> {
        self.bind(client, &params.issuer, &params.subject)
    }
}
pub struct ProvisionUserByIdentityStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn provision_user_by_identity() -> ProvisionUserByIdentityStmt {
    ProvisionUserByIdentityStmt(
        "INSERT INTO users (first_name, last_name, email, auth_issuer, auth_subject) VALUES ($1, '', $2, $3, $4) ON CONFLICT (auth_issuer, auth_subject) DO UPDATE SET auth_subject = EXCLUDED.auth_subject RETURNING id, email, first_name, last_name, (xmax = 0) AS inserted",
        None,
    )
}
impl ProvisionUserByIdentityStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub fn bind<
        'c,
        'a,
        's,
        C: GenericClient,
        T1: crate::StringSql,
        T2: crate::StringSql,
        T3: crate::StringSql,
        T4: crate::StringSql,
    >(
        &'s self,
        client: &'c C,
        name: &'a T1,
        email: &'a T2,
        issuer: &'a T3,
        subject: &'a T4,
    ) -> ProvisionUserByIdentityQuery<'c, 'a, 's, C, ProvisionUserByIdentity, 4> {
        ProvisionUserByIdentityQuery {
            client,
            params: [name, email, issuer, subject],
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |
                row: &tokio_postgres::Row,
            | -> Result<ProvisionUserByIdentityBorrowed, tokio_postgres::Error> {
                Ok(ProvisionUserByIdentityBorrowed {
                    id: row.try_get(0)?,
                    email: row.try_get(1)?,
                    first_name: row.try_get(2)?,
                    last_name: row.try_get(3)?,
                    inserted: row.try_get(4)?,
                })
            },
            mapper: |it| ProvisionUserByIdentity::from(it),
        }
    }
}
impl<
    'c,
    'a,
    's,
    C: GenericClient,
    T1: crate::StringSql,
    T2: crate::StringSql,
    T3: crate::StringSql,
    T4: crate::StringSql,
>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        ProvisionUserByIdentityParams<T1, T2, T3, T4>,
        ProvisionUserByIdentityQuery<'c, 'a, 's, C, ProvisionUserByIdentity, 4>,
        C,
    > for ProvisionUserByIdentityStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a ProvisionUserByIdentityParams<T1, T2, T3, T4>,
    ) -> ProvisionUserByIdentityQuery<'c, 'a, 's, C, ProvisionUserByIdentity, 4> {
        self.bind(
            client,
            &params.name,
            &params.email,
            &params.issuer,
            &params.subject,
        )
    }
}
