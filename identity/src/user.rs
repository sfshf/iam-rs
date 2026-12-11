pub mod user;

use crate::repo::repo::Repo;
use proto::identity::user_service_server::UserService;
use std::sync::Arc;
use tonic::{Request, Response, Status};

// The UserServiceImpl struct implements the Identity gRPC service defined in the proto file.
pub struct UserServiceImpl {
    pub repo: Arc<dyn Repo>, // repository
}

impl UserServiceImpl {
    // Create a new instance of UserServiceImpl
    pub fn new(repo: Arc<dyn Repo>) -> Self {
        UserServiceImpl { repo }
    }
}

#[tonic::async_trait]
impl UserService for UserServiceImpl {
    /// Handle get_user requests
    async fn get_user(
        &self,
        request: Request<proto::identity::GetUserRequest>, // Accept request of type GetUserRequest
    ) -> Result<Response<proto::identity::GetUserResponse>, Status> {
        user::get_user(self, request).await
    }

    /// Handle add_user requests
    async fn add_user(
        &self,
        request: Request<proto::identity::AddUserRequest>, // Accept request of type AddUserRequest
    ) -> Result<Response<proto::identity::AddUserResponse>, Status> {
        user::add_user(self, request).await
    }

    /// Handle update_user requests
    async fn update_user(
        &self,
        request: Request<proto::identity::UpdateUserRequest>, // Accept request of type UpdateUserRequest
    ) -> Result<Response<proto::identity::UpdateUserResponse>, Status> {
        user::update_user(self, request).await
    }

    /// Handle delete_user requests
    async fn delete_user(
        &self,
        request: Request<proto::identity::DeleteUserRequest>, // Accept request of type DeleteUserRequest
    ) -> Result<Response<proto::identity::DeleteUserResponse>, Status> {
        user::delete_user(self, request).await
    }

    /// Handle list_user requests
    async fn list_user(
        &self,
        request: Request<proto::identity::ListUserRequest>, // Accept request of type ListUserRequest
    ) -> Result<Response<proto::identity::ListUserResponse>, Status> {
        user::list_user(self, request).await
    }
}
