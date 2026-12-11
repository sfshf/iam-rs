#[cfg(test)]
mod tests {
    use chrono::Local;
    use identity::repo::mock::MockRepoImpl;
    use identity::repo::model::User;
    use identity::user::UserServiceImpl;
    use proto::identity::user_service_server::UserService;
    use proto::identity::{
        AddUserRequest, DeleteUserRequest, GetUserRequest, ListUserRequest, UpdateUserRequest,
    };
    use std::sync::Arc;
    use tonic::Request;
    use uuid::Uuid;

    #[tokio::test]
    async fn test_get_user_success() {
        // Arrange：准备测试数据
        let id = Uuid::new_v4();
        let now = Local::now();
        let username = "test_user";
        let email = "test_user@example.com";
        let mobile = "13800000000";
        let mut repo = MockRepoImpl::new();
        repo.expect_get_user_by_id()
            .with(mockall::predicate::eq(id))
            .times(1)
            .returning(move |_| {
                Ok(Some(User {
                    id: id,
                    username: username.to_string(),
                    email: email.to_string(),
                    mobile: mobile.to_string(),
                    status: 1,
                    created_at: now,
                    updated_at: now,
                }))
            });
        let service = UserServiceImpl::new(Arc::new(repo));
        // Act：执行被测试的方法
        let request = Request::new(GetUserRequest { id: id.to_string() });
        let response = service.get_user(request).await.unwrap();
        // Assert：验证结果
        let reply = response.into_inner();
        assert_eq!(reply.id, id.to_string());
    }

    #[tokio::test]
    async fn test_add_user_success() {
        // Arrange：准备测试数据
        let id = Uuid::new_v4();
        let now = Local::now();
        let username = "test_user";
        let email = "test_user@example.com";
        let mobile = "13800000000";
        let mut repo = MockRepoImpl::new();
        repo.expect_add_user().times(1).returning(move |_| {
            Ok(User {
                id: id,
                username: username.to_string(),
                email: email.to_string(),
                mobile: mobile.to_string(),
                status: 1,
                created_at: now,
                updated_at: now,
            })
        });
        let service = UserServiceImpl::new(Arc::new(repo));
        // Act：执行被测试的方法
        let request = Request::new(AddUserRequest {
            email: email.to_string(),
            username: username.to_string(),
            mobile: mobile.to_string(),
        });
        let response = service.add_user(request).await;
        // Assert：验证结果
        let reply = response.unwrap().into_inner();
        assert_eq!(reply.id, id.to_string());
    }

    #[tokio::test]
    async fn test_update_user_success() {
        // Arrange：准备测试数据
        let id = Uuid::new_v4();
        let now = Local::now();
        let username = "test_user";
        let email = "test_user@example.com";
        let mobile = "13800000000";
        let mut repo = MockRepoImpl::new();
        repo.expect_update_user().times(1).returning(move |_| {
            Ok(Some(User {
                id: id,
                username: username.to_string(),
                email: email.to_string(),
                mobile: mobile.to_string(),
                status: 1,
                created_at: now,
                updated_at: now,
            }))
        });
        let service = UserServiceImpl::new(Arc::new(repo));
        // Act：执行被测试的方法
        let request = Request::new(UpdateUserRequest {
            id: id.to_string(),
            email: email.to_string(),
            username: username.to_string(),
            mobile: mobile.to_string(),
        });
        let response = service.update_user(request).await;
        // Assert：验证结果
        let reply = response.unwrap().into_inner();
        assert_eq!(reply.id, id.to_string());
        assert_eq!(reply.username, username.to_string());
    }

    #[tokio::test]
    async fn test_delete_user_success() {
        // Arrange：准备测试数据
        let id = Uuid::new_v4();
        let now = Local::now();
        let username = "test_user";
        let email = "test_user@example.com";
        let mobile = "13800000000";
        let mut repo = MockRepoImpl::new();
        repo.expect_delete_user().times(1).returning(move |_| {
            Ok(Some(User {
                id: id,
                username: username.to_string(),
                email: email.to_string(),
                mobile: mobile.to_string(),
                status: 1,
                created_at: now,
                updated_at: now,
            }))
        });
        let service = UserServiceImpl::new(Arc::new(repo));
        // Act：执行被测试的方法
        let request = Request::new(DeleteUserRequest { id: id.to_string() });
        let response = service.delete_user(request).await;
        // Assert：验证结果
        let reply = response.unwrap().into_inner();
        assert_eq!(reply.id, id.to_string());
        assert_eq!(reply.username, username.to_string());
    }

    #[tokio::test]
    async fn test_list_user_success() {
        // Arrange：准备测试数据
        let id = Uuid::new_v4();
        let now = Local::now();
        let username = "test_user";
        let email = "test_user@example.com";
        let mobile = "13800000000";
        let mut repo = MockRepoImpl::new();
        let list = vec![User {
            id: id,
            username: username.to_string(),
            email: email.to_string(),
            mobile: mobile.to_string(),
            status: 1,
            created_at: now,
            updated_at: now,
        }];
        let cloned_list = list.clone();
        repo.expect_count_user().times(1).returning(move |_| Ok(1));
        repo.expect_list_user()
            .times(1)
            .returning(move |_| Ok(cloned_list.clone()));
        let service = UserServiceImpl::new(Arc::new(repo));
        // Act：执行被测试的方法
        let request = Request::new(ListUserRequest {
            page: 0,
            page_size: 3,
            username: String::new(),
            email: String::new(),
            mobile: String::new(),
        });
        let response = service.list_user(request).await;
        // Assert：验证结果
        let reply = response.unwrap().into_inner();
        assert_eq!(reply.total, 1);
        assert_eq!(reply.list.len(), list.len());
        assert_eq!(reply.list[0].username, list[0].username);
    }
}
