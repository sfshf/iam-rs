use chrono::{DateTime, Local, NaiveDate};
use sqlx::FromRow;
use uuid::Uuid;

/// Conversions between Rust and Postgres types.
/// Refer to https://docs.rs/sqlx/latest/sqlx/postgres/types/index.html

/// t_user
#[derive(Debug, FromRow, Clone)]
pub struct User {
    pub id: Uuid,                    // 记录ID
    pub username: String,            // 用户名
    pub email: String,               // 邮箱
    pub mobile: String,              // 手机号
    pub status: i16,                 // 用户状态，1:启用，2:禁用，3:冻结
    pub created_at: DateTime<Local>, // 创建时间
    pub updated_at: DateTime<Local>, // 更新时间
}

/// 用户状态
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i16)]
pub enum UserStatus {
    Enabled = 1,  // 启用
    Disabled = 2, // 禁用
    Frozen = 3,   // 冻结
}

impl UserStatus {
    pub fn value(self) -> i16 {
        self as i16
    }
}

impl TryFrom<i16> for UserStatus {
    type Error = String;

    fn try_from(value: i16) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(UserStatus::Enabled),
            2 => Ok(UserStatus::Disabled),
            3 => Ok(UserStatus::Frozen),
            _ => Err(format!("invalid user status: {}", value)),
        }
    }
}

// t_profile
#[derive(Debug, FromRow)]
pub struct Profile {
    pub id: Uuid,                    // 记录ID
    pub user_id: Uuid,               // 用户ID，关联t_user表
    pub nickname: Option<String>,    // 昵称
    pub avatar: Option<String>,      // 头像url
    pub real_name: Option<String>,   // 真实姓名
    pub gender: Option<i16>,         // 性别，1:男，2:女
    pub birthday: Option<NaiveDate>, // 生日
    pub address: Option<String>,     // 地址
    pub created_at: DateTime<Local>, // 创建时间
    pub updated_at: DateTime<Local>, // 更新时间
}

/// t_session
#[derive(Debug, FromRow)]
pub struct Session {
    pub id: Uuid,                    // 记录ID
    pub user_id: Uuid,               // 用户ID，关联t_user表
    pub trace_id: String,            // 追踪ID，关联请求链路
    pub ip: String,                  // 登录IP
    pub ua: i32,                     // 登录UA
    pub token: i32,                  // 令牌，比如JWT
    pub created_at: DateTime<Local>, // 创建时间
    pub updated_at: DateTime<Local>, // 更新时间
}

/// t_passphrase
#[derive(Debug, FromRow)]
pub struct Passphrase {
    pub id: Uuid,                    // 记录ID
    pub user_id: Uuid,               // 用户ID，关联t_user表
    pub phrase_salt: String,         // 密码盐
    pub phrase_hash: String,         // 密码摘要
    pub use_mfa: i32,                // 是否启用MFA，1:启用，~1:禁用
    pub created_at: DateTime<Local>, // 创建时间
    pub updated_at: DateTime<Local>, // 更新时间
}
