use crate::tasks::pool;
use serde::{Deserialize,Serialize};
use serde_json::{Map,Value};
use sqlx::{Sqlite,Transaction};
use tauri::{AppHandle,Manager,State};
use tauri_plugin_sql::DbInstances;
use std::{fs::{self,OpenOptions},io::Write,time::{SystemTime,UNIX_EPOCH}};

// Dependency order: parents precede children. Only these fixed SQL identifiers are used.
const TABLES:&[(&str,&[&str])]=&[
    ("projects",&["id","name","description","archived","created_at","updated_at"]),
    ("tasks",&["id","project_id","title","details","status","priority","due_at","completed_at","created_at","updated_at"]),
    ("tags",&["id","name"]),
    ("task_tags",&["task_id","tag_id"]),
    ("goals",&["id","project_id","title","target_at","created_at"]),
    ("milestones",&["id","goal_id","title","completed","due_at"]),
    ("notes",&["id","project_id","title","body","created_at","updated_at"]),
    ("focus_sessions",&["id","task_id","started_at","ended_at","duration_seconds"]),
    ("app_settings",&["key","value"]),
    ("calendar_events",&["id","title","event_date","start_time","end_time","project_id","details","created_at"]),
];
const MAX_BYTES:usize=32*1024*1024;
#[derive(Serialize,Deserialize)]
struct Snapshot{format:String,schema:u32,tables:Map<String,Value>}
#[derive(Serialize)]
#[serde(rename_all="camelCase")]
pub struct BackupResult{json:String,path:String}
async fn snapshot(tx:&mut Transaction<'_,Sqlite>)->Result<String,String>{
    let mut tables=Map::new();
    for (table,cols) in TABLES {
        let fields=cols.iter().map(|c|format!("'{}',{}",c,c)).collect::<Vec<_>>().join(",");
        let sql=format!("SELECT json_object({}) FROM {}",fields,table);
        let rows:Vec<String>=sqlx::query_scalar(&sql).fetch_all(&mut **tx).await.map_err(|e|e.to_string())?;
        let values=rows.iter().map(|s|serde_json::from_str(s)).collect::<Result<Vec<Value>,_>>().map_err(|e|e.to_string())?;
        tables.insert(table.to_string(),Value::Array(values));
    }
    let json=serde_json::to_string_pretty(&Snapshot{format:"devtask-backup".into(),schema:2,tables}).map_err(|e|e.to_string())?;
    if json.len()>MAX_BYTES{return Err("Backup exceeds the 32 MiB limit".into())} Ok(json)
}
fn validate(json:&str)->Result<Snapshot,String>{
    if json.len()>MAX_BYTES{return Err("Backup exceeds the 32 MiB limit".into())}
    let snap:Snapshot=serde_json::from_str(json).map_err(|_|"Invalid backup JSON".to_string())?;
    if snap.format!="devtask-backup"||snap.schema!=2||snap.tables.len()!=TABLES.len(){return Err("Unsupported or incomplete backup".into())}
    for (table,cols) in TABLES {
        let rows=snap.tables.get(*table).and_then(Value::as_array).ok_or("Missing table")?;
        for row in rows {
            let obj=row.as_object().ok_or("Invalid backup row")?;
            if obj.len()!=cols.len(){return Err("Incorrect backup columns".into())}
            for col in *cols {
                let value=obj.get(*col).ok_or("Missing backup column")?;
                let integer=matches!(*col,"archived"|"priority"|"completed"|"duration_seconds");
                let nullable=matches!(*col,"project_id"|"due_at"|"completed_at"|"target_at"|"ended_at")||(*table=="focus_sessions"&&*col=="task_id");
                if !(if integer{value.as_i64().is_some()}else{value.is_string()||nullable&&value.is_null()}){return Err(format!("Invalid {}.{}",table,col))}
            }
        }
    }
    Ok(snap)
}
fn write_local(app:&AppHandle,json:&str,prefix:&str)->Result<String,String>{
    let dir=app.path().app_data_dir().map_err(|e|e.to_string())?.join("backups");
    fs::create_dir_all(&dir).map_err(|e|e.to_string())?;
    let stamp=SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e|e.to_string())?.as_nanos();
    let path=dir.join(format!("{}-{}.json",prefix,stamp));
    let mut file=OpenOptions::new().write(true).create_new(true).open(&path).map_err(|e|e.to_string())?;
    file.write_all(json.as_bytes()).and_then(|_|file.sync_all()).map_err(|e|e.to_string())?;
    Ok(path.to_string_lossy().into_owned())
}
fn backup_name(name:&str)->bool {
    let stem=name.strip_suffix(".json").unwrap_or("");
    let stamp=stem.strip_prefix("devtask-").or_else(||stem.strip_prefix("before-restore-")).unwrap_or("");
    !stamp.is_empty()&&stamp.len()<=40&&stamp.bytes().all(|b|b.is_ascii_digit())
}
#[tauri::command]
pub async fn list_local_backups(app:AppHandle)->Result<Vec<String>,String>{
    let dir=app.path().app_data_dir().map_err(|e|e.to_string())?.join("backups");
    if !dir.exists(){return Ok(vec![])}
    let mut names=vec![];
    for entry in fs::read_dir(dir).map_err(|e|e.to_string())? {
        let entry=entry.map_err(|e|e.to_string())?;
        let name=entry.file_name().to_string_lossy().into_owned();
        if entry.file_type().map_err(|e|e.to_string())?.is_file()&&backup_name(&name){names.push(name)}
    }
    names.sort_by(|a,b|b.cmp(a));Ok(names)
}
#[tauri::command]
pub async fn read_local_backup(app:AppHandle,name:String)->Result<String,String>{
    if !backup_name(&name){return Err("Invalid backup filename".into())}
    let path=app.path().app_data_dir().map_err(|e|e.to_string())?.join("backups").join(name);
    let metadata=fs::symlink_metadata(&path).map_err(|e|e.to_string())?;
    if !metadata.is_file()||metadata.len()>MAX_BYTES as u64{return Err("Invalid backup file".into())}
    let json=fs::read_to_string(path).map_err(|e|e.to_string())?;
    validate(&json)?;Ok(json)
}
async fn restore_rows(tx:&mut Transaction<'_,Sqlite>,snap:&Snapshot)->Result<(),String>{
    for (table,_) in TABLES.iter().rev(){sqlx::query(&format!("DELETE FROM {}",table)).execute(&mut **tx).await.map_err(|e|e.to_string())?;}
    for (table,cols) in TABLES{
        let fields=cols.iter().map(|c|format!("json_extract(value,'$.{}')",c)).collect::<Vec<_>>().join(",");
        let sql=format!("INSERT INTO {}({}) SELECT {} FROM json_each(?)",table,cols.join(","),fields);
        let rows=serde_json::to_string(&snap.tables[*table]).map_err(|e|e.to_string())?;
        sqlx::query(&sql).bind(rows).execute(&mut **tx).await.map_err(|e|e.to_string())?;
    }
    if !sqlx::query("PRAGMA foreign_key_check").fetch_all(&mut **tx).await.map_err(|e|e.to_string())?.is_empty(){return Err("Backup contains invalid relationships".into())}
    Ok(())
}
#[tauri::command]
pub async fn export_backup(app:AppHandle,state:State<'_,DbInstances>)->Result<BackupResult,String>{
    let db=pool(&state).await?;
    let mut tx=db.begin().await.map_err(|e|e.to_string())?;
    let json=snapshot(&mut tx).await?;
    tx.commit().await.map_err(|e|e.to_string())?;
    let path=write_local(&app,&json,"devtask")?;
    Ok(BackupResult{json,path})
}
#[tauri::command]
pub async fn restore_backup(app:AppHandle,state:State<'_,DbInstances>,json:String)->Result<String,String>{
    let snap=validate(&json)?;
    let db=pool(&state).await?;
    let mut tx=db.begin().await.map_err(|e|e.to_string())?;
    let previous=snapshot(&mut tx).await?;
    let path=write_local(&app,&previous,"before-restore")?;
    restore_rows(&mut tx,&snap).await?;
    tx.commit().await.map_err(|e|e.to_string())?;
    Ok(path)
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn backup_round_trip_and_validation(){tauri::async_runtime::block_on(async{
        let db=sqlx::sqlite::SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await.unwrap();
        sqlx::raw_sql(crate::SCHEMA).execute(&db).await.unwrap();
        sqlx::raw_sql(crate::CALENDAR).execute(&db).await.unwrap();
        sqlx::query("INSERT INTO projects(id,name) VALUES('project','Plan')").execute(&db).await.unwrap();
        sqlx::query("INSERT INTO notes(id,title,body,project_id) VALUES('note','Idea','Text','project')").execute(&db).await.unwrap();
        let mut tx=db.begin().await.unwrap();let json=snapshot(&mut tx).await.unwrap();tx.commit().await.unwrap();
        let snap=validate(&json).unwrap();assert!(validate("{}").is_err());
        sqlx::query("DELETE FROM notes").execute(&db).await.unwrap();
        let mut tx=db.begin().await.unwrap();restore_rows(&mut tx,&snap).await.unwrap();tx.commit().await.unwrap();
        let text:String=sqlx::query_scalar("SELECT body FROM notes WHERE id='note'").fetch_one(&db).await.unwrap();assert_eq!(text,"Text");
        let mut invalid=validate(&json).unwrap();
        invalid.tables.get_mut("notes").unwrap()[0]["project_id"]=Value::String("missing".into());
        let mut tx=db.begin().await.unwrap();assert!(restore_rows(&mut tx,&invalid).await.is_err());tx.rollback().await.unwrap();
        let count:i64=sqlx::query_scalar("SELECT count(*) FROM notes").fetch_one(&db).await.unwrap();assert_eq!(count,1);
        assert!(backup_name("before-restore-123.json"));assert!(!backup_name("../devtask-123.json"));
    })}
}
