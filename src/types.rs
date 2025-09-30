use std::ops::{Deref, Not};

pub use postgres_from_row::FromRow;
use postgres_types::ToSql;

#[derive(Debug, ToSql)]
#[postgres(transparent)]
pub struct PGExists(bool);

impl FromRow for PGExists {
    fn from_row(row: &tokio_postgres::Row) -> Self {
        PGExists(row.get("exists"))
    }

    fn try_from_row(row: &tokio_postgres::Row) -> Result<Self, tokio_postgres::Error> {
        Ok(PGExists(row.try_get("exists")?))
    }
}

impl Deref for PGExists {
    type Target = bool;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Not for PGExists {
    type Output = bool;

    fn not(self) -> Self::Output {
        !self.0
    }
}
