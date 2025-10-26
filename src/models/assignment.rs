use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// 担当調整表のステータス
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AssignmentStatus {
    Assigned,    // 担当中
    Pending,     // 保留
    Completed,   // 完了
    Cancelled,   // キャンセル
}

/// 担当調整表
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "server", derive(sqlx::FromRow))]
pub struct Assignment {
    pub id: String,
    pub user_id: String,
    pub task_name: String,
    pub description: String,
    pub status: String,  // SQLiteではENUMがないため文字列で保存
    pub start_date: chrono::NaiveDate,
    pub end_date: Option<chrono::NaiveDate>,
    pub priority: i32,
    pub created_at: chrono::NaiveDateTime,
    pub updated_at: chrono::NaiveDateTime,
}

impl Assignment {
    pub fn new(
        user_id: String,
        task_name: String,
        description: String,
        start_date: chrono::NaiveDate,
        priority: i32,
    ) -> Self {
        let now = chrono::Utc::now().naive_utc();
        Self {
            id: Uuid::new_v4().to_string(),
            user_id,
            task_name,
            description,
            status: "Assigned".to_string(),
            start_date,
            end_date: None,
            priority,
            created_at: now,
            updated_at: now,
        }
    }

    pub fn get_status(&self) -> AssignmentStatus {
        match self.status.as_str() {
            "Assigned" => AssignmentStatus::Assigned,
            "Pending" => AssignmentStatus::Pending,
            "Completed" => AssignmentStatus::Completed,
            "Cancelled" => AssignmentStatus::Cancelled,
            _ => AssignmentStatus::Pending,
        }
    }
}

/// 担当調整表の作成用DTO
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateAssignment {
    pub user_id: String,
    pub task_name: String,
    pub description: String,
    pub start_date: chrono::NaiveDate,
    pub priority: i32,
}
