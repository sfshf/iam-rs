use crate::repo::user::UserRepo;
use async_trait::async_trait;
use sqlx::{Pool, Postgres, Transaction};
use std::error::Error;

/// Repo is a trait that defines the interface for repository operations.
#[async_trait]
pub trait Repo: Send + Sync + UserRepo {
    /// Start a new transaction and return a boxed Repo that operates within that transaction.
    async fn begin(&self) -> Result<Box<dyn Repo>, Box<dyn Error>>;
    /// Commit the current transaction.
    async fn commit(&self) -> Result<(), Box<dyn Error>>;
    /// Rollback the current transaction.
    async fn rollback(&self) -> Result<(), Box<dyn Error>>;
}

/// RepoImpl is a concrete implementation of the Repo trait that interacts with a PostgreSQL database.
#[derive(Clone)]
pub struct RepoImpl {
    pool: Pool<Postgres>,
}

impl RepoImpl {
    pub fn new(pool: Pool<Postgres>) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl Repo for RepoImpl {
    /// Start a new transaction and return a boxed Repo that operates within that transaction.
    async fn begin(&self) -> Result<Box<dyn Repo>, Box<dyn Error>> {
        Ok(Box::new(TxRepoImpl::new(
            self.pool.clone(),
            Some(self.pool.begin().await?),
        )))
    }

    /// Commit the current transaction.
    async fn commit(&self) -> Result<(), Box<dyn Error>> {
        Ok(())
    }

    /// Rollback the current transaction.
    async fn rollback(&self) -> Result<(), Box<dyn Error>> {
        Ok(())
    }
}

/// TxRepoImpl is a concrete implementation of the Repo trait that operates within a transaction.
pub struct TxRepoImpl {
    pub(super) pool: Pool<Postgres>,
    pub(super) tx: tokio::sync::Mutex<Option<Transaction<'static, Postgres>>>,
}

impl TxRepoImpl {
    ///
    pub fn new(pool: Pool<Postgres>, tx: Option<Transaction<'static, Postgres>>) -> Self {
        Self {
            pool,
            tx: tokio::sync::Mutex::new(tx),
        }
    }
}

#[async_trait::async_trait]
impl Repo for TxRepoImpl {
    /// Start a new transaction and return a boxed Repo that operates within that transaction.
    async fn begin(&self) -> Result<Box<dyn Repo>, Box<dyn Error>> {
        let Some(tx) = self.tx.lock().await.take() else {
            return Ok(Box::new(Self::new(
                self.pool.clone(),
                Some(self.pool.begin().await?),
            )));
        };
        Ok(Box::new(Self::new(self.pool.clone(), Some(tx))))
    }

    /// Commit the current transaction.
    async fn commit(&self) -> Result<(), Box<dyn Error>> {
        let Some(tx) = self.tx.lock().await.take() else {
            return Err(Box::new(std::io::Error::new(
                std::io::ErrorKind::Other,
                "No active transaction",
            )));
        };
        tx.commit().await.map_err(|e| Box::new(e) as Box<dyn Error>)
    }

    /// Rollback the current transaction.
    async fn rollback(&self) -> Result<(), Box<dyn Error>> {
        let Some(tx) = self.tx.lock().await.take() else {
            return Err(Box::new(std::io::Error::new(
                std::io::ErrorKind::Other,
                "No active transaction",
            )));
        };
        tx.rollback()
            .await
            .map_err(|e| Box::new(e) as Box<dyn Error>)
    }
}
