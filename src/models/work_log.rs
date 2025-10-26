use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// 工数管理（タスクログ）
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "server", derive(sqlx::FromRow))]
pub struct WorkLog {
    pub id: String,
    pub user_id: String,
    pub task_name: String,
    pub description: String,
    pub start_time: chrono::NaiveDateTime,
    pub end_time: Option<chrono::NaiveDateTime>,
    pub estimated_hours: f64,  // 見積もり時間（時間単位）
    pub actual_hours: Option<f64>,  // 実績時間（時間単位）
    pub category: String,  // カテゴリ（開発、会議、レビュー等）
    pub project: String,   // プロジェクト名
    pub tags: String,      // タグ（JSON形式で保存）
    pub created_at: chrono::NaiveDateTime,
    pub updated_at: chrono::NaiveDateTime,
}

impl WorkLog {
    pub fn new(
        user_id: String,
        task_name: String,
        description: String,
        start_time: chrono::NaiveDateTime,
        estimated_hours: f64,
        category: String,
        project: String,
    ) -> Self {
        let now = chrono::Utc::now().naive_utc();
        Self {
            id: Uuid::new_v4().to_string(),
            user_id,
            task_name,
            description,
            start_time,
            end_time: None,
            estimated_hours,
            actual_hours: None,
            category,
            project,
            tags: "[]".to_string(),
            created_at: now,
            updated_at: now,
        }
    }

    /// タスクを完了させる
    pub fn complete(&mut self, end_time: chrono::NaiveDateTime) {
        self.end_time = Some(end_time);
        let duration = end_time.signed_duration_since(self.start_time);
        self.actual_hours = Some(duration.num_minutes() as f64 / 60.0);
        self.updated_at = chrono::Utc::now().naive_utc();
    }

    /// 進捗率を計算（実績/見積もり）
    pub fn calculate_progress(&self) -> Option<f64> {
        self.actual_hours.map(|actual| {
            if self.estimated_hours > 0.0 {
                (actual / self.estimated_hours) * 100.0
            } else {
                0.0
            }
        })
    }

    /// タグを取得
    pub fn get_tags(&self) -> Vec<String> {
        serde_json::from_str(&self.tags).unwrap_or_default()
    }

    /// タグを設定
    pub fn set_tags(&mut self, tags: Vec<String>) {
        self.tags = serde_json::to_string(&tags).unwrap_or_else(|_| "[]".to_string());
    }
}

/// 工数管理の作成用DTO
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateWorkLog {
    pub user_id: String,
    pub task_name: String,
    pub description: String,
    pub start_time: chrono::NaiveDateTime,
    pub estimated_hours: f64,
    pub category: String,
    pub project: String,
    pub tags: Vec<String>,
}
