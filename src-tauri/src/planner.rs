use serde::{Deserialize, Serialize};
use sqlx::Row;
use tauri::State;
use tauri_plugin_sql::DbInstances;
use crate::tasks::pool;

#[derive(Serialize, Deserialize)]
#[serde(rename_all="camelCase")]
pub struct Project { id:String, name:String, description:String, archived:bool }
#[derive(Serialize, Deserialize)]
#[serde(rename_all="camelCase")]
pub struct Goal { id:String, title:String, project_id:Option<String>, target_at:Option<String> }
#[derive(Serialize, Deserialize)]
#[serde(rename_all="camelCase")]
pub struct Milestone { id:String, goal_id:String, title:String, completed:bool, due_at:Option<String> }
#[derive(Serialize, Deserialize)]
#[serde(rename_all="camelCase")]
pub struct Event { id:String, title:String, event_date:String, start_time:String, end_time:String, project_id:Option<String>, details:String }
#[derive(Serialize)]
#[serde(rename_all="camelCase")]
pub struct Planner { projects:Vec<Project>, goals:Vec<Goal>, milestones:Vec<Milestone>, events:Vec<Event> }

fn valid(id:&str, title:&str)->Result<(),String> {
    if id.is_empty() || title.trim().is_empty() || title.len()>1000 { Err("Enter a valid title".into()) } else { Ok(()) }
}
fn date_ok(s:&str)->bool {
    let b=s.as_bytes();
    if b.len()!=10 || b[4]!=b'-' || b[7]!=b'-' || !b.iter().enumerate().all(|(i,c)|i==4||i==7||c.is_ascii_digit()) { return false; }
    let y=s[0..4].parse::<u32>().unwrap_or(0);
    let m=s[5..7].parse::<u32>().unwrap_or(0);
    let d=s[8..10].parse::<u32>().unwrap_or(0);
    let max=match m { 1|3|5|7|8|10|12=>31,4|6|9|11=>30,2 if y%400==0||(y%4==0&&y%100!=0)=>29,2=>28,_=>0 };
    y>0&&d>0&&d<=max
}
fn time_ok(s:&str)->bool {
    let b=s.as_bytes();
    b.len()==5&&b[2]==b':'&&b.iter().enumerate().all(|(i,c)|i==2||c.is_ascii_digit())&& &s[0..2]<"24" && &s[3..5]<"60"
}
#[tauri::command]
pub async fn list_planner(state:State<'_,DbInstances>)->Result<Planner,String>{
    let db=pool(&state).await?;
    let projects=sqlx::query("SELECT id,name,description,archived FROM projects ORDER BY archived,name COLLATE NOCASE").fetch_all(&db).await.map_err(|e|e.to_string())?.into_iter().map(|r|Project{id:r.get("id"),name:r.get("name"),description:r.get("description"),archived:r.get("archived")}).collect();
    let goals=sqlx::query("SELECT id,title,project_id,target_at FROM goals ORDER BY target_at IS NULL,target_at,title").fetch_all(&db).await.map_err(|e|e.to_string())?.into_iter().map(|r|Goal{id:r.get("id"),title:r.get("title"),project_id:r.get("project_id"),target_at:r.get("target_at")}).collect();
    let milestones=sqlx::query("SELECT id,goal_id,title,completed,due_at FROM milestones ORDER BY due_at IS NULL,due_at,title").fetch_all(&db).await.map_err(|e|e.to_string())?.into_iter().map(|r|Milestone{id:r.get("id"),goal_id:r.get("goal_id"),title:r.get("title"),completed:r.get("completed"),due_at:r.get("due_at")}).collect();
    let events=sqlx::query("SELECT id,title,event_date,start_time,end_time,project_id,details FROM calendar_events ORDER BY event_date,start_time,title").fetch_all(&db).await.map_err(|e|e.to_string())?.into_iter().map(|r|Event{id:r.get("id"),title:r.get("title"),event_date:r.get("event_date"),start_time:r.get("start_time"),end_time:r.get("end_time"),project_id:r.get("project_id"),details:r.get("details")}).collect();
    Ok(Planner{projects,goals,milestones,events})
}
#[tauri::command]
pub async fn save_project(state:State<'_,DbInstances>,project:Project)->Result<(),String>{
    valid(&project.id,&project.name)?;
    sqlx::query("INSERT INTO projects(id,name,description,archived) VALUES(?,?,?,?) ON CONFLICT(id) DO UPDATE SET name=excluded.name,description=excluded.description,archived=excluded.archived,updated_at=CURRENT_TIMESTAMP")
        .bind(&project.id).bind(project.name.trim()).bind(&project.description).bind(project.archived).execute(&pool(&state).await?).await.map_err(|e|e.to_string())?; Ok(())
}
#[tauri::command]
pub async fn save_goal(state:State<'_,DbInstances>,goal:Goal)->Result<(),String>{
    valid(&goal.id,&goal.title)?;
    if goal.target_at.as_deref().is_some_and(|d|!date_ok(d)){return Err("Invalid target date".into());}
    sqlx::query("INSERT INTO goals(id,title,project_id,target_at) VALUES(?,?,?,?) ON CONFLICT(id) DO UPDATE SET title=excluded.title,project_id=excluded.project_id,target_at=excluded.target_at")
        .bind(&goal.id).bind(goal.title.trim()).bind(&goal.project_id).bind(&goal.target_at).execute(&pool(&state).await?).await.map_err(|e|e.to_string())?; Ok(())
}
#[tauri::command]
pub async fn save_milestone(state:State<'_,DbInstances>,milestone:Milestone)->Result<(),String>{
    valid(&milestone.id,&milestone.title)?;
    if milestone.due_at.as_deref().is_some_and(|d|!date_ok(d)){return Err("Invalid due date".into());}
    sqlx::query("INSERT INTO milestones(id,goal_id,title,completed,due_at) VALUES(?,?,?,?,?) ON CONFLICT(id) DO UPDATE SET title=excluded.title,completed=excluded.completed,due_at=excluded.due_at")
        .bind(&milestone.id).bind(&milestone.goal_id).bind(milestone.title.trim()).bind(milestone.completed).bind(&milestone.due_at).execute(&pool(&state).await?).await.map_err(|e|e.to_string())?; Ok(())
}
#[tauri::command]
pub async fn save_event(state:State<'_,DbInstances>,event:Event)->Result<(),String>{
    valid(&event.id,&event.title)?;
    if !date_ok(&event.event_date)||!time_ok(&event.start_time)||!time_ok(&event.end_time)||event.end_time<=event.start_time {return Err("Choose a valid date and end time after start time".into());}
    sqlx::query("INSERT INTO calendar_events(id,title,event_date,start_time,end_time,project_id,details) VALUES(?,?,?,?,?,?,?) ON CONFLICT(id) DO UPDATE SET title=excluded.title,event_date=excluded.event_date,start_time=excluded.start_time,end_time=excluded.end_time,project_id=excluded.project_id,details=excluded.details")
        .bind(&event.id).bind(event.title.trim()).bind(&event.event_date).bind(&event.start_time).bind(&event.end_time).bind(&event.project_id).bind(&event.details).execute(&pool(&state).await?).await.map_err(|e|e.to_string())?; Ok(())
}
#[tauri::command]
pub async fn delete_event(state:State<'_,DbInstances>,id:String)->Result<(),String>{
    sqlx::query("DELETE FROM calendar_events WHERE id=?").bind(id).execute(&pool(&state).await?).await.map_err(|e|e.to_string())?; Ok(())
}
#[tauri::command]
pub async fn delete_milestone(state:State<'_,DbInstances>,id:String)->Result<(),String>{
    sqlx::query("DELETE FROM milestones WHERE id=?").bind(id).execute(&pool(&state).await?).await.map_err(|e|e.to_string())?; Ok(())
}
#[tauri::command]
pub async fn delete_goal(state:State<'_,DbInstances>,id:String)->Result<(),String>{
    let db=pool(&state).await?;
    let mut tx=db.begin().await.map_err(|e|e.to_string())?;
    sqlx::query("DELETE FROM milestones WHERE goal_id=?").bind(&id).execute(&mut *tx).await.map_err(|e|e.to_string())?;
    sqlx::query("DELETE FROM goals WHERE id=?").bind(id).execute(&mut *tx).await.map_err(|e|e.to_string())?;
    tx.commit().await.map_err(|e|e.to_string())?; Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn validates_dates_and_times(){assert!(date_ok("2024-02-29"));assert!(!date_ok("2025-02-29"));assert!(!date_ok("2026-13-01"));assert!(time_ok("23:59"));assert!(!time_ok("24:00"));assert!(!time_ok("09:60"));}
}
