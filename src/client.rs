use async_trait::async_trait;
use deadpool_postgres::{Manager, ManagerConfig, Object, Pool, RecyclingMethod};
use postgres::{types::Type, NoTls, Statement};
use postgres_from_row::FromRow;
use tokio_postgres::ToStatement;

// use crate::dotenv::FromEnv;

use super::{config::PostgresConfig, Params, PostgresError, PostgresQuery};

#[derive(Clone)]
pub struct PostgresClient {
    pool: Pool,
}

impl PostgresClient {
    pub fn from_config(config: PostgresConfig) -> Result<Self, PostgresError> {
        let manager_config = ManagerConfig {
            recycling_method: RecyclingMethod::Fast,
        };

        let manager = Manager::from_config(config.inner, NoTls, manager_config);
        let pool = Pool::builder(manager).max_size(config.pool_size).build()?;

        Ok(PostgresClient { pool })
    }

    pub async fn client(&self) -> Result<Object, PostgresError> {
        match self.pool.get().await {
            Ok(res) => Ok(res),
            Err(err) => Err(PostgresError::Pool(err)),
        }
    }
}

// impl FromEnv for PostgresClient {
//     type Error = PostgresError;

//     fn from_env() -> Result<Self, Self::Error> {
//         Self::from_config(PostgresConfig::from_env()?)
//     }
// }

#[async_trait]
impl PostgresQuery for PostgresClient {
    async fn query<Q, T>(&self, statement: &Q, params: Params<'_>) -> Result<Vec<T>, PostgresError>
    where
        Q: ToStatement + ?Sized + Sync + Send,
        T: FromRow + Send,
    {
        self.client().await?.query(statement, params).await
    }

    async fn query_one<Q, T>(&self, statement: &Q, params: Params<'_>) -> Result<T, PostgresError>
    where
        Q: ToStatement + ?Sized + Sync + Send,
        T: FromRow + Send,
    {
        self.client().await?.query_one(statement, params).await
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
        self.client().await?.query_opt(statement, params).await
    }

    async fn execute<T>(&self, statement: &T, params: Params<'_>) -> Result<u64, PostgresError>
    where
        T: ToStatement + Send + Sync + ?Sized,
    {
        self.client().await?.execute(statement, params).await
    }

    async fn batch_execute(&self, statement: &str) -> Result<(), PostgresError> {
        self.client().await?.batch_execute(statement).await
    }

    async fn prepare(&self, statement: &str) -> Result<Statement, PostgresError> {
        self.client().await?.prepare(statement).await
    }

    async fn prepare_cached(&self, statement: &str) -> Result<Statement, PostgresError> {
        self.client().await?.prepare_cached(statement).await
    }

    async fn prepare_typed(
        &self,
        statement: &str,
        types: &[Type],
    ) -> Result<Statement, PostgresError> {
        self.client().await?.prepare_typed(statement, types).await
    }

    async fn prepare_typed_cached(
        &self,
        statement: &str,
        types: &[Type],
    ) -> Result<Statement, PostgresError> {
        self.client()
            .await?
            .prepare_typed_cached(statement, types)
            .await
    }
}
