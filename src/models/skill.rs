use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// スキル評価（1-5の5段階評価）
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "server", derive(sqlx::FromRow))]
pub struct SkillEvaluation {
    pub id: String,
    pub user_id: String,
    pub skill_name: String,
    pub skill_category: String,  // プログラミング、デザイン、マネジメント等
    pub level: i32,  // 1-5の評価
    pub self_evaluation: i32,  // 自己評価
    pub manager_evaluation: Option<i32>,  // 管理者評価
    pub last_updated: chrono::NaiveDate,
    pub created_at: chrono::NaiveDateTime,
}

impl SkillEvaluation {
    pub fn new(
        user_id: String,
        skill_name: String,
        skill_category: String,
        self_evaluation: i32,
    ) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            user_id,
            skill_name,
            skill_category,
            level: self_evaluation,
            self_evaluation,
            manager_evaluation: None,
            last_updated: chrono::Utc::now().naive_utc().date(),
            created_at: chrono::Utc::now().naive_utc(),
        }
    }

    /// 最終評価レベルを取得（管理者評価があればそれを、なければ自己評価を返す）
    pub fn get_final_level(&self) -> i32 {
        self.manager_evaluation.unwrap_or(self.self_evaluation)
    }
}

/// スキルマップ用の集計データ
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillMapData {
    pub skill_name: String,
    pub skill_category: String,
    pub average_level: f64,
    pub user_count: i32,
    pub users: Vec<UserSkillData>,
}

/// ユーザーごとのスキルデータ
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserSkillData {
    pub user_id: String,
    pub user_name: String,
    pub level: i32,
    pub achievement_rate: f64,  // 平均からの達成率（%）
}

impl SkillMapData {
    /// 平均からの達成率を計算
    pub fn calculate_achievement_rate(&self, user_level: i32) -> f64 {
        if self.average_level > 0.0 {
            (user_level as f64 / self.average_level) * 100.0
        } else {
            0.0
        }
    }
}

/// スキル評価作成用DTO
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateSkillEvaluation {
    pub user_id: String,
    pub skill_name: String,
    pub skill_category: String,
    pub self_evaluation: i32,
}
