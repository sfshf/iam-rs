use crate::{
    bootstrap::{
        BootstrapServiceImpl,
        bootstrap::BootstrapStatus::{Initialized, Initializing, NotInitialized},
    },
    repo::{
        model::User,
        user::{AddUserParam, UserQueries},
    },
};
use prost_protovalidate::Validator;
use proto::identity::{
    InitializeRequest, InitializeResponse, StatusRequest, StatusResponse, VerifyRequest,
    VerifyResponse,
};
use tonic::{Request, Response, Status};

pub const ROOT_USER_NAME: &str = "root"; // 硬编码唯一的root账号的用户名；绝不允许有同名的其他账号

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i16)]
pub enum BootstrapStatus {
    NotInitialized = 0,
    Initializing = 1,
    Initialized = 2,
}

/// Handle status requests
pub async fn status(
    service: &BootstrapServiceImpl,
    _request: Request<StatusRequest>, // Accept request of type GetUserRequest
) -> Result<Response<StatusResponse>, Status> {
    let mut queries = UserQueries::default();
    queries.username = Some(ROOT_USER_NAME.to_string());
    let users = service
        .repo
        .list_user(queries)
        .await
        .map_err(|e| Status::internal(format!("Database error: {}", e)))?;
    if users.len() == 0 {
        return Ok(Response::new(StatusResponse {
            status: NotInitialized as i32,
        }));
    } else if users.len() > 1 {
        return Err(Status::internal(format!(
            "multiple root users found in the database, which is an invalid state."
        )));
    }
    let root = &users[0];
    if root.username.is_empty() {
        return Err(Status::internal(format!(
            "the root user has an empty username."
        )));
    }
    if root.email.is_empty() {
        return Ok(Response::new(StatusResponse {
            status: Initializing as i32,
        }));
    }
    Ok(Response::new(StatusResponse {
        status: Initialized as i32,
    }))
}

/// Handle initialize requests
pub async fn initialize(
    service: &BootstrapServiceImpl,
    request: Request<InitializeRequest>, // Accept request of type GetUserRequest
) -> Result<Response<InitializeResponse>, Status> {
    let mut queries = UserQueries::default();
    queries.username = Some(ROOT_USER_NAME.to_string());
    let users = service
        .repo
        .list_user(queries)
        .await
        .map_err(|e| Status::internal(format!("Database error: {}", e)))?;
    if users.len() == 0 {
        let req = request.into_inner();
        if req.email.is_empty() {
            return Err(Status::invalid_argument(format!("empty email argument")));
        }
        // Creating a Validator parses and caches rules under the hood
        let validator = Validator::new();
        validator.validate(&req)?;
        // 新建 root 账号
        let root = service
            .repo
            .add_user(AddUserParam {
                username: ROOT_USER_NAME.to_string(),
                email: req.email.clone(),
                mobile: req.mobile.clone(),
            })
            .await
            .map_err(|e| Status::internal(format!("Database error: {}", e)))?;
    } else if users.len() > 1 {
        return Err(Status::internal(format!(
            "multiple root users found in the database, which is an invalid state."
        )));
    }
    let root = &users[0];
    Ok(Response::new(InitializeResponse {}))
}

/// Handle verify requests
pub async fn verify(
    service: &BootstrapServiceImpl,
    request: Request<VerifyRequest>, // Accept request of type GetUserRequest
) -> Result<Response<VerifyResponse>, Status> {
    Ok(Response::new(VerifyResponse {}))
}
