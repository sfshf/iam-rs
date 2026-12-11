pub mod ping;

use proto::identity::default_service_server::DefaultService;
use proto::identity::{PingRequest, PingResponse};
use tonic::{Request, Response, Status};

// The DefaultServiceImpl struct implements the Identity gRPC service defined in the proto file.
pub struct DefaultServiceImpl {}

impl DefaultServiceImpl {
    // Create a new instance of DefaultServiceImpl
    pub fn new() -> Self {
        DefaultServiceImpl {}
    }
}

#[tonic::async_trait]
impl DefaultService for DefaultServiceImpl {
    /// Handle ping requests
    async fn ping(
        &self,
        request: Request<PingRequest>, // Accept request of type PingRequest
    ) -> Result<Response<PingResponse>, Status> {
        ping::ping(self, request).await
    }
}
