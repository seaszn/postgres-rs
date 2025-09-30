use deadpool_postgres::{BuildError, PoolError};
use thiserror::Error;
#[doc(hidden)]
pub mod macros;

pub mod client;
pub mod config;
pub mod generic;
pub mod types;

pub use types::*;
pub use generic::*;

#[derive(Error, Debug)]
pub enum PostgresError {
    #[error(transparent)]
    Pool(#[from] PoolError),

    #[error(transparent)]
    Tokio(#[from] tokio_postgres::Error),

    #[error(transparent)]
    Build(#[from] BuildError),

    #[error(transparent)]
    SerdeJson(#[from] serde_json::Error),
}
