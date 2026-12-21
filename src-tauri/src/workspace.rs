use crate::tasks::pool;
use serde::{Deserialize,Serialize};
use sqlx::Row;
use tauri::State;
use tauri_plugin_sql::DbInstances;

#[derive(Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub struct Note{ id:String, title:String, body:String, project_id:Option<String>, updated_at:String }
#[derive(Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub struct FocusSession{ id:String, task_id:Option<String>, started_at:String, ended_at:String, duration_seconds:i64 }
#[derive(Serialize)]
#[serde(rename_all="camelCase")]
pub struct Workspace{ notes:Vec<Note>, sessions:Vec<FocusSession>, settings:std::collections::HashMap<String,String> }

#[tauri::command]
pub async fn list_workspace(state:State<'_,DbInstances>)->Result<Workspace,String>{
    let db=pool(&state).await?;
    let notes=sqlx::query("SELECT id,title,body,project_id,updated_at FROM notes ORDER BY updated_at DESC,id").fetch_all(&db).await.map_err(|e|e.to_string())?.into_iter().map(|r|Note{id:r.get("id"),title:r.get("title"),body:r.get("body"),project_id:r.get("project_id"),updated_at:r.get("updated_at")}).collect();
    let sessions=sqlx::query("SELECT id,task_id,started_at,ended_at,duration_seconds FROM focus_sessions WHERE ended_at IS NOT NULL ORDER BY ended_at DESC").fetch_all(&db).await.map_err(|e|e.to_string())?.into_iter().map(|r|FocusSession{id:r.get("id"),task_id:r.get("task_id"),started_at:r.get("started_at"),ended_at:r.get("ended_at"),duration_seconds:r.get("duration_seconds")}).collect();
    let settings=sqlx::query("SELECT key,value FROM app_settings").fetch_all(&db).await.map_err(|e|e.to_string())?.into_iter().map(|r|(r.get("key"),r.get("value"))).collect();
    Ok(Workspace{notes,sessions,settings})
}
#[tauri::command]
pub async fn save_note(state:State<'_,DbInstances>,note:Note)->Result<(),String>{
    if note.id.is_empty()||note.title.trim().is_empty()||note.title.len()>1000||note.body.len()>2_000_000{return Err("Invalid note title or body".into())}
    sqlx::query("INSERT INTO notes(id,title,body,project_id) VALUES(?,?,?,?) ON CONFLICT(id) DO UPDATE SET title=excluded.title,body=excluded.body,project_id=excluded.project_id,updated_at=CURRENT_TIMESTAMP").bind(&note.id).bind(note.title.trim()).bind(&note.body).bind(&note.project_id).execute(&pool(&state).await?).await.map_err(|e|e.to_string())?;
    Ok(())
}
#[tauri::command]
pub async fn delete_note(state:State<'_,DbInstances>,id:String)->Result<(),String>{
    sqlx::query("DELETE FROM notes WHERE id=?").bind(id).execute(&pool(&state).await?).await.map_err(|e|e.to_string())?;Ok(())
}
#[tauri::command]
pub async fn save_focus_session(state:State<'_,DbInstances>,session:FocusSession)->Result<(),String>{
    if session.id.is_empty()||session.started_at.is_empty()||session.ended_at<=session.started_at||!(1..=86400).contains(&session.duration_seconds){return Err("Invalid focus session".into())}
    sqlx::query("INSERT INTO focus_sessions(id,task_id,started_at,ended_at,duration_seconds) VALUES(?,(SELECT id FROM tasks WHERE id=?),?,?,?) ON CONFLICT(id) DO NOTHING").bind(&session.id).bind(&session.task_id).bind(&session.started_at).bind(&session.ended_at).bind(session.duration_seconds).execute(&pool(&state).await?).await.map_err(|e|e.to_string())?;Ok(())
}
#[tauri::command]
pub async fn set_setting(state:State<'_,DbInstances>,key:String,value:String)->Result<(),String>{
    let allowed=match key.as_str(){
        "theme"=>matches!(value.as_str(),"light"|"dark"),
        "deadlineReminders"=>matches!(value.as_str(),"true"|"false"),
        "reducedMotion"=>matches!(value.as_str(),"true"|"false"),
        "focusMinutes"=>matches!(value.as_str(),"15"|"25"|"45"|"60"),
        _=>false
    };
    if !allowed{return Err("Unsupported preference".into())}
    sqlx::query("INSERT INTO app_settings(key,value) VALUES(?,?) ON CONFLICT(key) DO UPDATE SET value=excluded.value").bind(key).bind(value).execute(&pool(&state).await?).await.map_err(|e|e.to_string())?;Ok(())
}
#[tauri::command]
pub async fn database_integrity(state:State<'_,DbInstances>)->Result<String,String>{
    let db=pool(&state).await?;
    let result:String=sqlx::query_scalar("PRAGMA integrity_check").fetch_one(&db).await.map_err(|e|e.to_string())?;
    let foreign=sqlx::query("PRAGMA foreign_key_check").fetch_all(&db).await.map_err(|e|e.to_string())?;
    if result=="ok"&&foreign.is_empty(){Ok("Database integrity verified".into())}else{Err("Database integrity check reported a problem".into())}
}
