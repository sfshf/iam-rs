use crate::default::DefaultServiceImpl;
use proto::identity::{PingRequest, PingResponse};
use tonic::{Request, Response, Status};

// ping Handle ping requests
pub async fn ping(
    _service: &DefaultServiceImpl,
    request: Request<PingRequest>, // Accept request of type PingRequest
) -> Result<Response<PingResponse>, Status> {
    // Return an instance of type PingResponse
    println!("Got a request: {:?}", request);

    let reply = PingResponse {
        ts: request.into_inner().ts, // We must use .into_inner() as the fields of gRPC requests and responses are private
    };

    Ok(Response::new(reply)) // Send back our formatted greeting
    // Err(Status::not_found("test fail response"))
}
