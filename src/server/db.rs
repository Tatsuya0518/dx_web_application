use sqlx::sqlite::SqlitePool;
use std::sync::OnceLock;

pub static DB_POOL: OnceLock<SqlitePool> = OnceLock::new();

/// データベース接続プールを初期化
pub async fn init_db() -> Result<(), sqlx::Error> {
    let pool = SqlitePool::connect("sqlite:./app.db").await?;

    // マイグレーション実行
    create_tables(&pool).await?;

    DB_POOL.set(pool).map_err(|_| sqlx::Error::Configuration("DB pool already initialized".into()))?;

    Ok(())
}

/// データベース接続プールを取得
pub fn get_db() -> &'static SqlitePool {
    DB_POOL.get().expect("Database pool not initialized")
}

/// テーブル作成
async fn create_tables(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    // ユーザーテーブル
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS users (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            email TEXT NOT NULL UNIQUE,
            department TEXT NOT NULL,
            created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
        )
        "#,
    )
    .execute(pool)
    .await?;

    // 担当調整表テーブル
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS assignments (
            id TEXT PRIMARY KEY,
            user_id TEXT NOT NULL,
            task_name TEXT NOT NULL,
            description TEXT NOT NULL,
            status TEXT NOT NULL DEFAULT 'Assigned',
            start_date DATE NOT NULL,
            end_date DATE,
            priority INTEGER NOT NULL DEFAULT 1,
            created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
            updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
            FOREIGN KEY (user_id) REFERENCES users(id)
        )
        "#,
    )
    .execute(pool)
    .await?;

    // 出勤表テーブル
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS attendance (
            id TEXT PRIMARY KEY,
            user_id TEXT NOT NULL,
            date DATE NOT NULL,
            attendance_type TEXT NOT NULL,
            check_in TIME,
            check_out TIME,
            notes TEXT,
            created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
            updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
            FOREIGN KEY (user_id) REFERENCES users(id),
            UNIQUE(user_id, date)
        )
        "#,
    )
    .execute(pool)
    .await?;

    // 工数管理テーブル
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS work_logs (
            id TEXT PRIMARY KEY,
            user_id TEXT NOT NULL,
            task_name TEXT NOT NULL,
            description TEXT NOT NULL,
            start_time DATETIME NOT NULL,
            end_time DATETIME,
            estimated_hours REAL NOT NULL,
            actual_hours REAL,
            category TEXT NOT NULL,
            project TEXT NOT NULL,
            tags TEXT NOT NULL DEFAULT '[]',
            created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
            updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
            FOREIGN KEY (user_id) REFERENCES users(id)
        )
        "#,
    )
    .execute(pool)
    .await?;

    // スキル評価テーブル
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS skill_evaluations (
            id TEXT PRIMARY KEY,
            user_id TEXT NOT NULL,
            skill_name TEXT NOT NULL,
            skill_category TEXT NOT NULL,
            level INTEGER NOT NULL,
            self_evaluation INTEGER NOT NULL,
            manager_evaluation INTEGER,
            last_updated DATE NOT NULL,
            created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
            FOREIGN KEY (user_id) REFERENCES users(id),
            UNIQUE(user_id, skill_name)
        )
        "#,
    )
    .execute(pool)
    .await?;

    Ok(())
}
