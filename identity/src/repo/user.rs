use crate::repo::{
    model::*,
    repo::{Repo, RepoImpl, TxRepoImpl},
};
use async_trait::async_trait;
use sqlx::{Postgres, QueryBuilder};
use std::error::Error;
use uuid::Uuid;

///
#[derive(Clone, Default)]
pub struct UserQueries {
    pub username: Option<String>,                   // 用户名
    pub email: Option<String>,                      // 邮箱
    pub mobile: Option<String>,                     // 手机号
    pub status: Option<i32>,                        // 用户状态
    pub pagination: Option<(i64, i64)>,             // 分页参数
    pub ordered_bys: Option<Vec<(String, String)>>, // 排序参数
}

///
pub struct AddUserParam {
    pub username: String, // 用户名
    pub email: String,    // 邮箱
    pub mobile: String,   // 手机号
}

///
pub struct UpdateUserParam {
    pub id: Uuid,         // 记录ID
    pub username: String, // 用户名
    pub email: String,    // 邮箱
    pub mobile: String,   // 手机号
}

///
pub struct DeleteUserParam {
    pub id: Uuid, // 记录ID
}

/// UserRepo is a trait that defines the interface for user repository operations.
#[async_trait]
pub trait UserRepo: Send + Sync {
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

#[async_trait::async_trait]
impl UserRepo for RepoImpl {
    /// Start a new transaction and return a boxed Repo that operates within that transaction.
    async fn count_user(&self, queries: UserQueries) -> Result<i64, Box<dyn Error>> {
        let tx = self.begin().await?;
        let count = tx.count_user(queries).await?;
        tx.commit().await?;
        Ok(count)
    }

    /// Get a list of users that match the given queries.
    async fn list_user(&self, queries: UserQueries) -> Result<Vec<User>, Box<dyn Error>> {
        let tx = self.begin().await?;
        let users = tx.list_user(queries).await?;
        tx.commit().await?;
        Ok(users)
    }

    /// Get a user by their unique ID.
    async fn get_user_by_id(&self, id: Uuid) -> Result<Option<User>, Box<dyn Error>> {
        let tx = self.begin().await?;
        let user = tx.get_user_by_id(id).await?;
        tx.commit().await?;
        Ok(user)
    }

    /// Add a user.
    async fn add_user(&self, param: AddUserParam) -> Result<User, Box<dyn Error>> {
        let tx = self.begin().await?;
        let res = tx.add_user(param).await?;
        tx.commit().await?;
        Ok(res)
    }

    /// Update a user.
    async fn update_user(&self, param: UpdateUserParam) -> Result<Option<User>, Box<dyn Error>> {
        let tx = self.begin().await?;
        let res = tx.update_user(param).await?;
        tx.commit().await?;
        Ok(res)
    }

    /// Delete a user.
    async fn delete_user(&self, param: DeleteUserParam) -> Result<Option<User>, Box<dyn Error>> {
        let tx = self.begin().await?;
        let res = tx.delete_user(param).await?;
        tx.commit().await?;
        Ok(res)
    }
}

impl TxRepoImpl {
    /// apply_user_filters
    fn apply_user_filters(&self, builder: &mut QueryBuilder<Postgres>, queries: &UserQueries) {
        // where clauses
        if let Some(username) = &queries.username {
            builder
                .push(" AND username ILIKE ")
                .push_bind(format!("%{}%", username));
        }
        if let Some(email) = &queries.email {
            builder
                .push(" AND email ILIKE ")
                .push_bind(format!("%{}%", email));
        }
        if let Some(mobile) = &queries.mobile {
            builder
                .push(" AND phone ILIKE ")
                .push_bind(format!("%{}%", mobile));
        }
        if let Some(status) = &queries.status {
            builder.push(" AND status = ").push_bind(status);
        }
        // orders
        if let Some(ordered_bys) = &queries.ordered_bys {
            let mut ordered_bys = ordered_bys.iter().peekable();
            builder.push(" ORDER BY ");
            while let Some((col, ord)) = ordered_bys.next() {
                builder.push(col).push(" ").push(ord);
                if !ordered_bys.peek().is_none() {
                    builder.push(", ");
                }
            }
        }
        // pagination
        if let Some(pagination) = &queries.pagination {
            let (page, page_size) = pagination;
            builder
                .push(" LIMIT ")
                .push_bind(page_size)
                .push(" OFFSET ")
                .push_bind(page * page_size);
        }
    }
}

#[async_trait::async_trait]
impl UserRepo for TxRepoImpl {
    /// Start a new transaction and return a boxed Repo that operates within that transaction.
    async fn count_user(&self, queries: UserQueries) -> Result<i64, Box<dyn Error>> {
        let mut builder = QueryBuilder::<Postgres>::new("SELECT COUNT(*) FROM t_user WHERE 1=1");
        self.apply_user_filters(&mut builder, &queries);
        let mut guard = self.tx.lock().await;
        let tx = guard.as_mut().ok_or(Box::new(std::io::Error::new(
            std::io::ErrorKind::Other,
            "No active transaction",
        )))?;
        builder
            .build_query_scalar::<i64>()
            .fetch_one(&mut **tx)
            .await
            .map_err(|e| Box::new(e) as Box<dyn Error>)
    }

    /// Get a list of users that match the given queries.
    async fn list_user(&self, queries: UserQueries) -> Result<Vec<User>, Box<dyn Error>> {
        let mut builder = QueryBuilder::<Postgres>::new("SELECT * FROM t_user WHERE 1=1");
        self.apply_user_filters(&mut builder, &queries);
        let mut guard = self.tx.lock().await;
        let tx = guard.as_mut().ok_or(Box::new(std::io::Error::new(
            std::io::ErrorKind::Other,
            "No active transaction",
        )))?;
        builder
            .build_query_as::<User>()
            .fetch_all(&mut **tx)
            .await
            .map_err(|e| Box::new(e) as Box<dyn Error>)
    }

    /// Get a user by their unique ID.
    async fn get_user_by_id(&self, id: Uuid) -> Result<Option<User>, Box<dyn Error>> {
        let mut guard = self.tx.lock().await;
        let tx = guard.as_mut().ok_or(Box::new(std::io::Error::new(
            std::io::ErrorKind::Other,
            "No active transaction",
        )))?;
        sqlx::query_as::<_, User>("SELECT * FROM t_user WHERE id = $1::uuid")
            .bind(id)
            .fetch_optional(&mut **tx)
            .await
            .map_err(|e| Box::new(e) as Box<dyn Error>)
    }

    /// Add a user.
    async fn add_user(&self, param: AddUserParam) -> Result<User, Box<dyn Error>> {
        let mut guard = self.tx.lock().await;
        let tx = guard.as_mut().ok_or(Box::new(std::io::Error::new(
            std::io::ErrorKind::Other,
            "No active transaction",
        )))?;
        let user = sqlx::query_as::<_, User>(
            r#"
    INSERT INTO t_user (username, email, mobile, status)
    VALUES ($1, $2, $3, $4)
    RETURNING id, username, email, mobile, status, created_at, updated_at
    "#,
        )
        .bind(param.username)
        .bind(param.email)
        .bind(param.mobile)
        .bind(UserStatus::Enabled.value())
        .fetch_one(&mut **tx)
        .await?;
        Ok(user)
    }

    /// Update a user.
    async fn update_user(&self, param: UpdateUserParam) -> Result<Option<User>, Box<dyn Error>> {
        let mut guard = self.tx.lock().await;
        let tx = guard.as_mut().ok_or(Box::new(std::io::Error::new(
            std::io::ErrorKind::Other,
            "No active transaction",
        )))?;
        sqlx::query_as::<_, User>(
            r#"
    UPDATE t_user 
    SET username = $1, 
        email = $2, 
        mobile = $3, 
        updated_at = NOW() 
    WHERE id = $4
    RETURNING id, username, email, mobile, status, created_at, updated_at
    "#,
        )
        .bind(param.username)
        .bind(param.email)
        .bind(param.mobile)
        .bind(param.id)
        .fetch_optional(&mut **tx)
        .await
        .map_err(|e| Box::new(e) as Box<dyn Error>)
    }

    /// Delete a user.
    async fn delete_user(&self, param: DeleteUserParam) -> Result<Option<User>, Box<dyn Error>> {
        let mut guard = self.tx.lock().await;
        let tx = guard.as_mut().ok_or(Box::new(std::io::Error::new(
            std::io::ErrorKind::Other,
            "No active transaction",
        )))?;
        sqlx::query_as::<_, User>(
            r#"
    DELETE FROM t_user 
    WHERE id = $1
    RETURNING id, username, email, mobile, status, created_at, updated_at
    "#,
        )
        .bind(param.id)
        .fetch_optional(&mut **tx)
        .await
        .map_err(|e| Box::new(e) as Box<dyn Error>)
    }
}
