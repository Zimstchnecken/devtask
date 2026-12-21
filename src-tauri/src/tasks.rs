use serde::{Deserialize, Serialize};
use sqlx::{Row, SqlitePool};
use tauri_plugin_sql::{DbInstances, DbPool};
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Task {
    id: String,
    title: String,
    details: String,
    status: String,
    priority: i64,
    due_at: Option<String>,
    project_id: Option<String>,
}
pub(crate) async fn pool(state: &DbInstances) -> Result<SqlitePool, String> {
    let instances = state.0.read().await;
    match instances.get("sqlite:devtask.db") {
        Some(DbPool::Sqlite(pool)) => Ok(pool.clone()),
        _ => Err("Local database unavailable".into()),
    }
}
#[tauri::command]
pub async fn list_tasks(state: tauri::State<'_, DbInstances>) -> Result<Vec<Task>, String> {
    let pool = pool(&state).await?;
    let rows = sqlx::query("SELECT id,title,details,status,priority,due_at,project_id FROM tasks ORDER BY status='done', due_at IS NULL, due_at, priority DESC, created_at DESC")
        .fetch_all(&pool).await.map_err(|e| e.to_string())?;
    Ok(rows.into_iter().map(|r| Task {
        id: r.get("id"), title: r.get("title"), details: r.get("details"),
        status: r.get("status"), priority: r.get("priority"), due_at: r.get("due_at"), project_id: r.get("project_id"),
    }).collect())
}
#[tauri::command]
pub async fn save_task(state: tauri::State<'_, DbInstances>, task: Task) -> Result<(), String> {
    let title = task.title.trim();
    if title.is_empty() || title.len() > 1000 || task.id.is_empty() || !(0..=3).contains(&task.priority) || !matches!(task.status.as_str(), "todo"|"doing"|"done") {
        return Err("Invalid task fields".into());
    }
    let pool = pool(&state).await?;
    sqlx::query("INSERT INTO tasks(id,title,details,status,priority,due_at,project_id,completed_at) VALUES(?,?,?,?,?,?,?,CASE WHEN ?='done' THEN CURRENT_TIMESTAMP ELSE NULL END) ON CONFLICT(id) DO UPDATE SET title=excluded.title,details=excluded.details,status=excluded.status,priority=excluded.priority,due_at=excluded.due_at,project_id=excluded.project_id,completed_at=CASE WHEN excluded.status='done' THEN COALESCE(tasks.completed_at,CURRENT_TIMESTAMP) ELSE NULL END,updated_at=CURRENT_TIMESTAMP")
      .bind(&task.id).bind(title).bind(&task.details).bind(&task.status).bind(task.priority).bind(&task.due_at).bind(&task.project_id).bind(&task.status)
      .execute(&pool).await.map_err(|e| e.to_string())?;
    Ok(())
}
#[tauri::command]
pub async fn delete_task(state: tauri::State<'_, DbInstances>, id: String) -> Result<(), String> {
    sqlx::query("DELETE FROM tasks WHERE id=?").bind(id).execute(&pool(&state).await?).await.map_err(|e| e.to_string())?;
    Ok(())
}
