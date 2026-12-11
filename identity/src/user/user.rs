use std::str::FromStr;

use crate::{
    repo::user::{AddUserParam, DeleteUserParam, UpdateUserParam, UserQueries},
    user::UserServiceImpl,
};
use proto::identity::{
    AddUserRequest, AddUserResponse, GetUserRequest, GetUserResponse, UpdateUserResponse, UserInfo,
};
use tonic::{Request, Response, Status};
use uuid::Uuid;

/// Handle get_user requests
pub async fn get_user(
    service: &UserServiceImpl,
    request: Request<GetUserRequest>, // Accept request of type GetUserRequest
) -> Result<Response<GetUserResponse>, Status> {
    let id = &request.into_inner().id;
    let user_id = Uuid::from_str(id).map_err(|e| Status::invalid_argument(e.to_string()))?;
    let user = service.repo.get_user_by_id(user_id).await.map_err(|e| {
        match e.downcast_ref::<sqlx::Error>() {
            Some(sqlx::Error::RowNotFound) => {
                Status::not_found(format!("target user [id={}] not found", id))
            }
            _ => Status::internal(format!("Database error: {}", e)),
        }
    })?;
    let Some(user) = user else {
        return Err(Status::not_found(format!(
            "target user [id={}] not found",
            id
        )));
    };
    // Send back our formatted reply
    Ok(Response::new(GetUserResponse {
        id: user.id.to_string(),
        username: user.username,
        email: user.email,
        mobile: user.mobile,
        status: user.status as i32,
        created_at: user.created_at.timestamp_millis(),
        updated_at: user.updated_at.timestamp_millis(),
    }))
}

/// Handle add_user requests
pub async fn add_user(
    service: &UserServiceImpl,
    request: Request<AddUserRequest>, // Accept request of type AddUserRequest
) -> Result<Response<AddUserResponse>, Status> {
    let req = request.into_inner();
    let user = service
        .repo
        .add_user(AddUserParam {
            username: req.username,
            email: req.email,
            mobile: req.mobile,
        })
        .await
        .map_err(|e| Status::internal(format!("Database error: {}", e)))?;
    Ok(Response::new(AddUserResponse {
        id: user.id.to_string(),
        username: user.username,
        email: user.email,
        mobile: user.mobile,
        status: user.status as i32,
        created_at: user.created_at.timestamp_millis(),
        updated_at: user.updated_at.timestamp_millis(),
    }))
}

/// Handle update_user requests
pub async fn update_user(
    service: &UserServiceImpl,
    request: Request<proto::identity::UpdateUserRequest>, // Accept request of type UpdateUserRequest
) -> Result<Response<proto::identity::UpdateUserResponse>, Status> {
    let req = request.into_inner();
    let id = Uuid::from_str(&req.id).map_err(|e| Status::invalid_argument(e.to_string()))?;
    let user = service
        .repo
        .update_user(UpdateUserParam {
            id,
            username: req.username,
            email: req.email,
            mobile: req.mobile,
        })
        .await
        .map_err(|e| Status::internal(format!("Database error: {}", e)))?;
    let Some(user) = user else {
        return Err(Status::invalid_argument(format!(
            "target user [id={}] not found",
            id
        )));
    };
    Ok(Response::new(UpdateUserResponse {
        id: user.id.to_string(),
        username: user.username,
        email: user.email,
        mobile: user.mobile,
        status: user.status as i32,
        created_at: user.created_at.timestamp_millis(),
        updated_at: user.updated_at.timestamp_millis(),
    }))
}

/// Handle delete_user requests
pub async fn delete_user(
    service: &UserServiceImpl,
    request: Request<proto::identity::DeleteUserRequest>, // Accept request of type DeleteUserRequest
) -> Result<Response<proto::identity::DeleteUserResponse>, Status> {
    let req = request.into_inner();
    let id = Uuid::from_str(&req.id).map_err(|e| Status::invalid_argument(e.to_string()))?;
    let user = service
        .repo
        .delete_user(DeleteUserParam { id })
        .await
        .map_err(|e| Status::internal(format!("Database error: {}", e)))?;
    let Some(user) = user else {
        return Err(Status::invalid_argument(format!(
            "target user [id={}] not found",
            id
        )));
    };
    Ok(Response::new(proto::identity::DeleteUserResponse {
        id: user.id.to_string(),
        username: user.username,
        email: user.email,
        mobile: user.mobile,
        status: user.status as i32,
        created_at: user.created_at.timestamp_millis(),
        updated_at: user.updated_at.timestamp_millis(),
    }))
}

/// Handle list_user requests
pub async fn list_user(
    service: &UserServiceImpl,
    request: Request<proto::identity::ListUserRequest>, // Accept request of type ListUserRequest
) -> Result<Response<proto::identity::ListUserResponse>, Status> {
    let req = &mut request.into_inner();
    let mut queries = UserQueries::default();
    if req.page < 0 {
        req.page = 0
    }
    if req.page_size < 0 {
        req.page_size = 5
    }
    queries.pagination = Some((req.page, req.page_size));
    if req.username != "" {
        queries.username = Some(req.username.clone());
    }
    if req.email != "" {
        queries.email = Some(req.email.clone());
    }
    if req.mobile != "" {
        queries.mobile = Some(req.mobile.clone())
    }
    let total = service
        .repo
        .count_user(queries.clone())
        .await
        .map_err(|e| Status::internal(format!("Database error: {}", e)))?;
    let users = service
        .repo
        .list_user(queries)
        .await
        .map_err(|e| Status::internal(format!("Database error: {}", e)))?;

    Ok(Response::new(proto::identity::ListUserResponse {
        total: total as i32,
        list: users
            .iter()
            .map(|u| UserInfo {
                id: u.id.to_string(),
                username: u.username.clone(),
                email: u.email.clone(),
                mobile: u.mobile.clone(),
                status: u.status as i32,
                created_at: u.created_at.timestamp_millis(),
                updated_at: u.updated_at.timestamp_millis(),
            })
            .collect(),
    }))
}
