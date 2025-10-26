use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// ユーザー情報
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "server", derive(sqlx::FromRow))]
pub struct User {
    pub id: String,
    pub name: String,
    pub email: String,
    pub department: String,
    pub created_at: chrono::NaiveDateTime,
}

impl User {
    pub fn new(name: String, email: String, department: String) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            name,
            email,
            department,
            created_at: chrono::Utc::now().naive_utc(),
        }
    }
}
