use postgres::{types::Type, Statement, ToStatement};
use crate::{
    FromRow,
    PostgresError,
    Params, PostgresQuery,
};

#[macro_export]
macro_rules! pg_execute {
    ($client:expr, $query:expr, $($param:expr), *) => {
        $crate::macros::postgres::execute($client, $query, &[$(&$param), *])
    };

    ($client:expr, $query:expr) => {
        $crate::macros::postgres::execute($client, $query, &[])
    };
}

#[macro_export]
macro_rules! pg_batch_execute {
    ($client:expr, $query:expr) => {
        $crate::macros::postgres::batch_execute($client, $query)
    };
}

#[macro_export]
macro_rules! pg_query {
    ($client:expr, $query:expr, $($param:expr), *) => {
        $crate::macros::postgres::query($client, $query, &[$(&$param), *])
    };

    ($client:expr, $query:expr) => {
        $crate::macros::postgres::query($client, $query, &[])
    };
}

#[macro_export]
macro_rules! pg_query_one {
    ($client:expr, $query:expr, $($param:expr), *) => {
        $crate::macros::postgres::query_one($client, $query, &[$(&$param), *])
    };

    ($client:expr, $query:expr) => {
        $crate::macros::postgres::query_one($client, $query, &[])
    };
}

#[macro_export]
macro_rules! pg_query_opt {
    ($client:expr, $query:expr, $($param:expr), *) => {
        $crate::macros::postgres::query_opt($client, $query, &[$(&$param), *])
    };

    ($client:expr, $query:expr) => {
        $crate::macros::postgres::query_opt($client, $query, &[])
    };
}

#[macro_export]
macro_rules! pg_prepare {
    ($client:expr, $query:expr) => {
        $crate::macros::postgres::prepare($client, $query, &[])
    };
}

#[macro_export]
macro_rules! pg_prepare_cached {
    ($client:expr, $query:expr) => {
        $crate::macros::postgres::prepare_cached($client, $query)
    };
}

#[macro_export]
macro_rules! pg_prepare_typed {
    ($client:expr, $query:expr) => {
        $crate::macros::postgres::prepare_typed($client, $query, &[])
    };
}

#[macro_export]
macro_rules! pg_prepare_typed_cached {
    ($client:expr, $query:expr) => {
        $crate::macros::postgres::prepare_typed_cached($client, $query, &[])
    };
}

#[allow(unused)]
pub async fn query<Q, S, T>(
    client: &Q,
    statement: &S,
    params: Params<'_>,
) -> Result<Vec<T>, PostgresError>
where
    Q: PostgresQuery,
    S: ToStatement + ?Sized + Sync + Send,
    T: FromRow + Send,
{
    client.query(statement, params).await
}

#[allow(unused)]
pub async fn query_one<Q, S, T>(
    client: &Q,
    statement: &S,
    params: Params<'_>,
) -> Result<T, PostgresError>
where
    Q: PostgresQuery,
    S: ToStatement + ?Sized + Sync + Send,
    T: FromRow + Send,
{
    client.query_one(statement, params).await
}

#[allow(unused)]
pub async fn query_opt<'a, Q, S, T>(
    client: &Q,
    statement: &S,
    params: Params<'_>,
) -> Result<Option<T>, PostgresError>
where
    Q: PostgresQuery,
    S: ToStatement + ?Sized + Sync + Send,
    T: FromRow + Send,
{
    client.query_opt(statement, params).await
}

#[allow(unused)]
pub async fn execute<Q, T>(
    client: &Q,
    statement: &T,
    params: Params<'_>,
) -> Result<u64, PostgresError>
where
    Q: PostgresQuery,
    T: ToStatement + Send + Sync + ?Sized,
{
    client.execute(statement, params).await
}

#[allow(unused)]
pub async fn batch_execute<Q>(client: &Q, statement: &str) -> Result<(), PostgresError>
where
    Q: PostgresQuery,
{
    client.batch_execute(statement).await
}

#[allow(unused)]
pub async fn prepare<Q>(client: &Q, statement: &str) -> Result<Statement, PostgresError>
where
    Q: PostgresQuery,
{
    client.prepare(statement).await
}

#[allow(unused)]
pub async fn prepare_cached<Q>(client: &Q, statement: &str) -> Result<Statement, PostgresError>
where
    Q: PostgresQuery,
{
    client.prepare_cached(statement).await
}

#[allow(unused)]
pub async fn prepare_typed<Q>(
    client: &Q,
    statement: &str,
    types: &[Type],
) -> Result<Statement, PostgresError>
where
    Q: PostgresQuery,
{
    client.prepare_typed(statement, types).await
}

#[allow(unused)]
pub async fn prepare_typed_cached<Q>(
    client: &Q,
    statement: &str,
    types: &[Type],
) -> Result<Statement, PostgresError>
where
    Q: PostgresQuery,
{
    client.prepare_typed_cached(statement, types).await
}
