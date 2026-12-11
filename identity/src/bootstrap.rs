pub mod bootstrap;

use proto::identity::{
    InitializeRequest, InitializeResponse, StatusRequest, StatusResponse, VerifyRequest,
    VerifyResponse, bootstrap_service_server::BootstrapService,
};
use std::sync::Arc;
use tonic::{Request, Response, Status};

use crate::repo::repo::Repo;

// The BootstrapServiceImpl struct implements the Identity gRPC service defined in the proto file.
pub struct BootstrapServiceImpl {
    pub repo: Arc<dyn Repo>, // repository
}

impl BootstrapServiceImpl {
    // Create a new instance of BootstrapServiceImpl
    pub fn new(repo: Arc<dyn Repo>) -> Self {
        BootstrapServiceImpl { repo }
    }
}

#[tonic::async_trait]
impl BootstrapService for BootstrapServiceImpl {
    /// Handle status requests
    async fn status(
        &self,
        request: Request<StatusRequest>, // Accept request of type PingRequest
    ) -> Result<Response<StatusResponse>, Status> {
        bootstrap::status(self, request).await
    }
    /// Handle initialize requests
    async fn initialize(
        &self,
        request: Request<InitializeRequest>, // Accept request of type PingRequest
    ) -> Result<Response<InitializeResponse>, Status> {
        bootstrap::initialize(self, request).await
    }
    /// Handle verify requests
    async fn verify(
        &self,
        request: Request<VerifyRequest>, // Accept request of type PingRequest
    ) -> Result<Response<VerifyResponse>, Status> {
        bootstrap::verify(self, request).await
    }
}
