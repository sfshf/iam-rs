use crate::repo::{
    model::User,
    repo::Repo,
    user::{AddUserParam, DeleteUserParam, UpdateUserParam, UserQueries, UserRepo},
};
use async_trait::async_trait;
use mockall::mock;
use std::error::Error;
use uuid::Uuid;

mock! {
    pub RepoImpl {}

    #[async_trait]
    impl UserRepo for RepoImpl {
    /// Count the number of users that match the given queries.
    async fn count_user(&self, queries: UserQueries) -> Result<i64, Box<dyn Error>>;
    /// Get a list of users that match the given queries.
    async fn list_user(&self, queries: UserQueries) -> Result<Vec<User>, Box<dyn Error>>;
    /// Get a user by their unique ID.
    async fn get_user_by_id(&self, id: Uuid) -> Result<Option<User>, Box<dyn Error>>;
    /// Add a user.
    async fn add_user(&self, param: AddUserParam) -> Result<User, Box<dyn Error>>;
    /// Update a user.
    async fn update_user(&self, param: UpdateUserParam) -> Result<Option<User>, Box<dyn Error>>;
    /// Delete a user.
    async fn delete_user(&self, param: DeleteUserParam) -> Result<Option<User>, Box<dyn Error>>;
    }

    #[async_trait]
    impl Repo for RepoImpl {
    /// Start a new transaction and return a boxed Repo that operates within that transaction.
    async fn begin(&self) -> Result<Box<dyn Repo>, Box<dyn Error>>;
    /// Commit the current transaction.
    async fn commit(&self) -> Result<(), Box<dyn Error>>;
    /// Rollback the current transaction.
    async fn rollback(&self) -> Result<(), Box<dyn Error>>;
    }
}
