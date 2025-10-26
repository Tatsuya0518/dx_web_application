use crate::models::*;
use crate::server::db::DB_POOL;
use dioxus::prelude::*;

// ==================== ユーザー関連 ====================

#[server(GetUsers)]
pub async fn get_users() -> Result<Vec<User>, ServerFnError> {
    let db = get_db();
    let users = sqlx::query_as::<_, User>("SELECT * FROM users ORDER BY name")
        .fetch_all(db)
        .await?;
    Ok(users)
}

#[server(CreateUser)]
pub async fn create_user(name: String, email: String, department: String) -> Result<User, ServerFnError> {
    let db = get_db();
    let user = User::new(name, email, department);

    sqlx::query(
        "INSERT INTO users (id, name, email, department, created_at) VALUES (?, ?, ?, ?, ?)"
    )
    .bind(&user.id)
    .bind(&user.name)
    .bind(&user.email)
    .bind(&user.department)
    .bind(&user.created_at)
    .execute(db)
    .await?;

    Ok(user)
}

// ==================== 担当調整表関連 ====================

#[server(GetAssignments)]
pub async fn get_assignments() -> Result<Vec<Assignment>, ServerFnError> {
    let db = get_db();
    let assignments = sqlx::query_as::<_, Assignment>(
        "SELECT * FROM assignments ORDER BY priority DESC, start_date DESC"
    )
    .fetch_all(db)
    .await?;
    Ok(assignments)
}

#[server(GetAssignmentsByUser)]
pub async fn get_assignments_by_user(user_id: String) -> Result<Vec<Assignment>, ServerFnError> {
    let db = get_db();
    let assignments = sqlx::query_as::<_, Assignment>(
        "SELECT * FROM assignments WHERE user_id = ? ORDER BY priority DESC, start_date DESC"
    )
    .bind(user_id)
    .fetch_all(db)
    .await?;
    Ok(assignments)
}

#[server(CreateAssignmentServer)]
pub async fn create_assignment(data: CreateAssignment) -> Result<Assignment, ServerFnError> {
    let db = get_db();
    let assignment = Assignment::new(
        data.user_id,
        data.task_name,
        data.description,
        data.start_date,
        data.priority,
    );

    sqlx::query(
        r#"INSERT INTO assignments
        (id, user_id, task_name, description, status, start_date, end_date, priority, created_at, updated_at)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#
    )
    .bind(&assignment.id)
    .bind(&assignment.user_id)
    .bind(&assignment.task_name)
    .bind(&assignment.description)
    .bind(&assignment.status)
    .bind(&assignment.start_date)
    .bind(&assignment.end_date)
    .bind(&assignment.priority)
    .bind(&assignment.created_at)
    .bind(&assignment.updated_at)
    .execute(db)
    .await?;

    Ok(assignment)
}

#[server(UpdateAssignmentStatus)]
pub async fn update_assignment_status(id: String, status: String) -> Result<(), ServerFnError> {
    let db = get_db();
    let now = chrono::Utc::now().naive_utc();

    sqlx::query("UPDATE assignments SET status = ?, updated_at = ? WHERE id = ?")
        .bind(status)
        .bind(now)
        .bind(id)
        .execute(db)
        .await?;

    Ok(())
}

// ==================== 出勤表関連 ====================

#[server(GetAttendance)]
pub async fn get_attendance(user_id: String, year: i32, month: u32) -> Result<Vec<Attendance>, ServerFnError> {
    let db = get_db();
    let start_date = chrono::NaiveDate::from_ymd_opt(year, month, 1)
        .ok_or_else(|| ServerFnError::ServerError("Invalid date".to_string()))?;
    let end_date = if month == 12 {
        chrono::NaiveDate::from_ymd_opt(year + 1, 1, 1)
    } else {
        chrono::NaiveDate::from_ymd_opt(year, month + 1, 1)
    }
    .ok_or_else(|| ServerFnError::ServerError("Invalid date".to_string()))?;

    let attendance = sqlx::query_as::<_, Attendance>(
        "SELECT * FROM attendance WHERE user_id = ? AND date >= ? AND date < ? ORDER BY date"
    )
    .bind(user_id)
    .bind(start_date)
    .bind(end_date)
    .fetch_all(db)
    .await?;

    Ok(attendance)
}

#[server(CreateAttendanceServer)]
pub async fn create_attendance(data: CreateAttendance) -> Result<Attendance, ServerFnError> {
    let db = get_db();
    let attendance = Attendance::new(data.user_id, data.date, data.attendance_type);

    sqlx::query(
        r#"INSERT INTO attendance
        (id, user_id, date, attendance_type, check_in, check_out, notes, created_at, updated_at)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)"#
    )
    .bind(&attendance.id)
    .bind(&attendance.user_id)
    .bind(&attendance.date)
    .bind(&attendance.attendance_type)
    .bind(data.check_in)
    .bind(data.check_out)
    .bind(data.notes)
    .bind(&attendance.created_at)
    .bind(&attendance.updated_at)
    .execute(db)
    .await?;

    Ok(attendance)
}

// ==================== 工数管理関連 ====================

#[server(GetWorkLogs)]
pub async fn get_work_logs(user_id: String) -> Result<Vec<WorkLog>, ServerFnError> {
    let db = get_db();
    let logs = sqlx::query_as::<_, WorkLog>(
        "SELECT * FROM work_logs WHERE user_id = ? ORDER BY start_time DESC"
    )
    .bind(user_id)
    .fetch_all(db)
    .await?;
    Ok(logs)
}

#[server(GetAllWorkLogs)]
pub async fn get_all_work_logs() -> Result<Vec<WorkLog>, ServerFnError> {
    let db = get_db();
    let logs = sqlx::query_as::<_, WorkLog>(
        "SELECT * FROM work_logs ORDER BY start_time DESC"
    )
    .fetch_all(db)
    .await?;
    Ok(logs)
}

#[server(CreateWorkLogServer)]
pub async fn create_work_log(data: CreateWorkLog) -> Result<WorkLog, ServerFnError> {
    let db = get_db();
    let mut work_log = WorkLog::new(
        data.user_id,
        data.task_name,
        data.description,
        data.start_time,
        data.estimated_hours,
        data.category,
        data.project,
    );
    work_log.set_tags(data.tags);

    sqlx::query(
        r#"INSERT INTO work_logs
        (id, user_id, task_name, description, start_time, end_time, estimated_hours, actual_hours, category, project, tags, created_at, updated_at)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#
    )
    .bind(&work_log.id)
    .bind(&work_log.user_id)
    .bind(&work_log.task_name)
    .bind(&work_log.description)
    .bind(&work_log.start_time)
    .bind(&work_log.end_time)
    .bind(&work_log.estimated_hours)
    .bind(&work_log.actual_hours)
    .bind(&work_log.category)
    .bind(&work_log.project)
    .bind(&work_log.tags)
    .bind(&work_log.created_at)
    .bind(&work_log.updated_at)
    .execute(db)
    .await?;

    Ok(work_log)
}

#[server(CompleteWorkLog)]
pub async fn complete_work_log(id: String, end_time: chrono::NaiveDateTime) -> Result<(), ServerFnError> {
    let db = get_db();

    // 既存のwork_logを取得
    let work_log = sqlx::query_as::<_, WorkLog>("SELECT * FROM work_logs WHERE id = ?")
        .bind(&id)
        .fetch_one(db)
        .await?;

    // 実績時間を計算
    let duration = end_time.signed_duration_since(work_log.start_time);
    let actual_hours = duration.num_minutes() as f64 / 60.0;
    let now = chrono::Utc::now().naive_utc();

    sqlx::query("UPDATE work_logs SET end_time = ?, actual_hours = ?, updated_at = ? WHERE id = ?")
        .bind(end_time)
        .bind(actual_hours)
        .bind(now)
        .bind(id)
        .execute(db)
        .await?;

    Ok(())
}

// ==================== スキル評価関連 ====================

#[server(GetSkillEvaluations)]
pub async fn get_skill_evaluations(user_id: String) -> Result<Vec<SkillEvaluation>, ServerFnError> {
    let db = get_db();
    let skills = sqlx::query_as::<_, SkillEvaluation>(
        "SELECT * FROM skill_evaluations WHERE user_id = ? ORDER BY skill_category, skill_name"
    )
    .bind(user_id)
    .fetch_all(db)
    .await?;
    Ok(skills)
}

#[server(GetAllSkillEvaluations)]
pub async fn get_all_skill_evaluations() -> Result<Vec<SkillEvaluation>, ServerFnError> {
    let db = get_db();
    let skills = sqlx::query_as::<_, SkillEvaluation>(
        "SELECT * FROM skill_evaluations ORDER BY skill_category, skill_name"
    )
    .fetch_all(db)
    .await?;
    Ok(skills)
}

#[server(CreateSkillEvaluationServer)]
pub async fn create_skill_evaluation(data: CreateSkillEvaluation) -> Result<SkillEvaluation, ServerFnError> {
    let db = get_db();
    let skill = SkillEvaluation::new(
        data.user_id,
        data.skill_name,
        data.skill_category,
        data.self_evaluation,
    );

    sqlx::query(
        r#"INSERT INTO skill_evaluations
        (id, user_id, skill_name, skill_category, level, self_evaluation, manager_evaluation, last_updated, created_at)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)"#
    )
    .bind(&skill.id)
    .bind(&skill.user_id)
    .bind(&skill.skill_name)
    .bind(&skill.skill_category)
    .bind(&skill.level)
    .bind(&skill.self_evaluation)
    .bind(&skill.manager_evaluation)
    .bind(&skill.last_updated)
    .bind(&skill.created_at)
    .execute(db)
    .await?;

    Ok(skill)
}

#[server(GetSkillMap)]
pub async fn get_skill_map() -> Result<Vec<SkillMapData>, ServerFnError> {
    let db = get_db();

    // 全スキル評価を取得
    let all_skills = sqlx::query_as::<_, SkillEvaluation>(
        "SELECT * FROM skill_evaluations ORDER BY skill_name"
    )
    .fetch_all(db)
    .await?;

    // 全ユーザー情報を取得
    let users = sqlx::query_as::<_, User>("SELECT * FROM users")
        .fetch_all(db)
        .await?;

    // スキル名でグループ化
    let mut skill_map: std::collections::HashMap<String, Vec<SkillEvaluation>> = std::collections::HashMap::new();
    for skill in all_skills {
        skill_map.entry(skill.skill_name.clone()).or_insert_with(Vec::new).push(skill);
    }

    // スキルマップデータを作成
    let mut result = Vec::new();
    for (skill_name, skills) in skill_map {
        let total_level: i32 = skills.iter().map(|s| s.get_final_level()).sum();
        let user_count = skills.len() as i32;
        let average_level = if user_count > 0 {
            total_level as f64 / user_count as f64
        } else {
            0.0
        };

        let skill_category = skills.first().map(|s| s.skill_category.clone()).unwrap_or_default();

        let mut user_skills = Vec::new();
        for skill in &skills {
            let user = users.iter().find(|u| u.id == skill.user_id);
            let user_name = user.map(|u| u.name.clone()).unwrap_or_else(|| "Unknown".to_string());
            let level = skill.get_final_level();
            let achievement_rate = if average_level > 0.0 {
                (level as f64 / average_level) * 100.0
            } else {
                0.0
            };

            user_skills.push(UserSkillData {
                user_id: skill.user_id.clone(),
                user_name,
                level,
                achievement_rate,
            });
        }

        result.push(SkillMapData {
            skill_name,
            skill_category,
            average_level,
            user_count,
            users: user_skills,
        });
    }

    Ok(result)
}
