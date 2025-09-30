use super::PostgresError;
use async_trait::async_trait;
use postgres::{
    types::{ToSql, Type},
    Statement, ToStatement,
};
use postgres_from_row::FromRow;
use rayon::iter::{IntoParallelIterator, ParallelIterator};

pub type Params<'l> = &'l [&'l (dyn ToSql + Sync)];

#[async_trait]
pub trait PostgresQuery {
    async fn query<Q, T>(&self, statement: &Q, params: Params<'_>) -> Result<Vec<T>, PostgresError>
    where
        Q: ToStatement + ?Sized + Sync + Send,
        T: FromRow + Send;

    async fn query_one<Q, T>(&self, statement: &Q, params: Params<'_>) -> Result<T, PostgresError>
    where
        Q: ToStatement + ?Sized + Sync + Send,
        T: FromRow + Send;

    async fn query_opt<Q, T>(
        &self,
        statement: &Q,
        params: Params<'_>,
    ) -> Result<Option<T>, PostgresError>
    where
        Q: ToStatement + ?Sized + Sync + Send,
        T: FromRow + Send;

    async fn execute<T>(&self, statement: &T, params: Params<'_>) -> Result<u64, PostgresError>
    where
        T: ToStatement + Send + Sync + ?Sized;

    async fn batch_execute(&self, statement: &str) -> Result<(), PostgresError>;

    async fn prepare(&self, statement: &str) -> Result<Statement, PostgresError>;

    async fn prepare_cached(&self, statement: &str) -> Result<Statement, PostgresError>;

    async fn prepare_typed(
        &self,
        statement: &str,
        types: &[Type],
    ) -> Result<Statement, PostgresError>;

    async fn prepare_typed_cached(
        &self,
        statement: &str,
        types: &[Type],
    ) -> Result<Statement, PostgresError>;
}

#[async_trait]
impl<Client> PostgresQuery for Client
where
    Client: deadpool_postgres::GenericClient,
{
    async fn query<Q, T>(&self, statement: &Q, params: Params<'_>) -> Result<Vec<T>, PostgresError>
    where
        Q: ToStatement + ?Sized + Sync + Send,
        T: FromRow + Send,
    {
        Self::query(self, statement, params)
            .await?
            .into_par_iter()
            .map(|x| T::try_from_row(&x).map_err(PostgresError::from))
            .collect()
    }

    async fn query_one<Q, T>(&self, statement: &Q, params: Params<'_>) -> Result<T, PostgresError>
    where
        Q: ToStatement + ?Sized + Sync + Send,
        T: FromRow + Send,
    {
        let row = Self::query_one(self, statement, params).await?;

        T::try_from_row(&row).map_err(PostgresError::from)
    }

    async fn query_opt<Q, T>(
        &self,
        statement: &Q,
        params: Params<'_>,
    ) -> Result<Option<T>, PostgresError>
    where
        Q: ToStatement + ?Sized + Sync + Send,
        T: FromRow + Send,
    {
        let value = match Self::query_opt(self, statement, params).await? {
            Some(row) => Some(T::try_from_row(&row).map_err(PostgresError::from)?),
            None => None,
        };

        Ok(value)
    }

    async fn execute<T>(&self, statement: &T, params: Params<'_>) -> Result<u64, PostgresError>
    where
        T: ToStatement + Send + Sync + ?Sized,
    {
        Ok(Self::execute(self, statement, params).await?)
    }

    async fn batch_execute(&self, statement: &str) -> Result<(), PostgresError> {
        Ok(Self::batch_execute(self, statement).await?)
    }

    async fn prepare(&self, statement: &str) -> Result<Statement, PostgresError> {
        Ok(Self::prepare(self, statement).await?)
    }

    async fn prepare_cached(&self, statement: &str) -> Result<Statement, PostgresError> {
        Ok(Self::prepare_cached(self, statement).await?)
    }

    async fn prepare_typed(
        &self,
        statement: &str,
        types: &[Type],
    ) -> Result<Statement, PostgresError> {
        Ok(Self::prepare_typed(self, statement, types).await?)
    }

    async fn prepare_typed_cached(
        &self,
        statement: &str,
        types: &[Type],
    ) -> Result<Statement, PostgresError> {
        Ok(Self::prepare_typed_cached(self, statement, types).await?)
    }
}
