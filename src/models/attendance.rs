use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::Timelike;

/// 出勤タイプ
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AttendanceType {
    Present,      // 出勤
    Absent,       // 欠勤
    Holiday,      // 休暇
    Remote,       // リモート
    HalfDay,      // 半休
}

/// 出勤表
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "server", derive(sqlx::FromRow))]
pub struct Attendance {
    pub id: String,
    pub user_id: String,
    pub date: chrono::NaiveDate,
    pub attendance_type: String,  // SQLiteではENUMがないため文字列で保存
    pub check_in: Option<chrono::NaiveTime>,
    pub check_out: Option<chrono::NaiveTime>,
    pub notes: Option<String>,
    pub created_at: chrono::NaiveDateTime,
    pub updated_at: chrono::NaiveDateTime,
}

impl Attendance {
    pub fn new(user_id: String, date: chrono::NaiveDate, attendance_type: AttendanceType) -> Self {
        let now = chrono::Utc::now().naive_utc();
        Self {
            id: Uuid::new_v4().to_string(),
            user_id,
            date,
            attendance_type: format!("{:?}", attendance_type),
            check_in: None,
            check_out: None,
            notes: None,
            created_at: now,
            updated_at: now,
        }
    }

    pub fn get_type(&self) -> AttendanceType {
        match self.attendance_type.as_str() {
            "Present" => AttendanceType::Present,
            "Absent" => AttendanceType::Absent,
            "Holiday" => AttendanceType::Holiday,
            "Remote" => AttendanceType::Remote,
            "HalfDay" => AttendanceType::HalfDay,
            _ => AttendanceType::Present,
        }
    }

    /// 勤務時間を計算（分単位）
    pub fn calculate_work_hours(&self) -> Option<i64> {
        if let (Some(check_in), Some(check_out)) = (self.check_in, self.check_out) {
            let check_in_seconds = (check_in.hour() * 3600 + check_in.minute() * 60 + check_in.second()) as i64;
            let check_out_seconds = (check_out.hour() * 3600 + check_out.minute() * 60 + check_out.second()) as i64;
            Some((check_out_seconds - check_in_seconds) / 60)
        } else {
            None
        }
    }
}

/// 出勤表の作成用DTO
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateAttendance {
    pub user_id: String,
    pub date: chrono::NaiveDate,
    pub attendance_type: AttendanceType,
    pub check_in: Option<chrono::NaiveTime>,
    pub check_out: Option<chrono::NaiveTime>,
    pub notes: Option<String>,
}
