// Desktop companion windows share the existing offline database.
use tauri::{AppHandle, State};
use tauri_plugin_sql::DbInstances;
#[cfg(desktop)]
use crate::tasks::pool;
#[cfg(desktop)]
use tauri::{Emitter, Manager, WebviewUrl, WebviewWindowBuilder};
#[cfg(desktop)]
use sqlx::{Row, SqlitePool};

#[tauri::command]
pub fn sticky_supported() -> bool { cfg!(desktop) }

fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 128 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

#[cfg(desktop)]
fn open_note(app: &AppHandle, id: &str, manual: bool) -> Result<(), String> {
    if !valid_id(id) { return Err("Invalid task identifier".into()); }
    let label = format!("sticky-{id}");
    if let Some(window) = app.get_webview_window(&label) {
        window.show().map_err(|e| e.to_string())?;
        if manual { let _ = window.set_focus(); }
        return Ok(());
    }
    let count = app.webview_windows().keys().filter(|k| k.starts_with("sticky-")).count();
    let offset = ((count % 8) * 28) as f64;
    let mut builder = WebviewWindowBuilder::new(app, label, WebviewUrl::App("index.html".into()))
        .title("DevTask · Sticky task").inner_size(332.0, 290.0).min_inner_size(260.0, 220.0)
        .always_on_top(true).skip_taskbar(true).focused(manual).position(80.0 + offset, 80.0 + offset);
    // Keep window inside the primary monitor's normal bounds via native decorations.
    builder = builder.resizable(true);
    builder.build().map_err(|e| e.to_string())?;
    Ok(())
}
#[cfg(desktop)]
async fn put(db: &SqlitePool, key: &str, value: &str) -> Result<(), String> {
    sqlx::query("INSERT INTO app_settings(key,value) VALUES(?,?) ON CONFLICT(key) DO UPDATE SET value=excluded.value")
        .bind(key).bind(value).execute(db).await.map_err(|e| e.to_string())?;
    Ok(())
}
#[cfg(desktop)]
async fn remove(db: &SqlitePool, key: &str) -> Result<(), String> {
    sqlx::query("DELETE FROM app_settings WHERE key=?").bind(key).execute(db).await.map_err(|e| e.to_string())?;
    Ok(())
}
#[cfg(desktop)]
fn close_note(app: &AppHandle, id: &str) {
    if let Some(window) = app.get_webview_window(&format!("sticky-{id}")) { let _ = window.close(); }
}

#[tauri::command]
pub async fn sticky_action(app: AppHandle, state: State<'_, DbInstances>, id: String, action: String) -> Result<(), String> {
    #[cfg(not(desktop))]
    { let _ = (app,state,id,action); return Err("Desktop sticky notes are not available on mobile".into()); }
    #[cfg(desktop)]
    {
        if !valid_id(&id) { return Err("Invalid task identifier".into()); }
        let db = pool(&state).await?;
        let pin = format!("sticky_task:{id}");
        let snooze = format!("sticky_snooze:{id}");
        if matches!(action.as_str(), "pin" | "snooze" | "complete" | "show") {
            let exists: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM tasks WHERE id=? AND status!='done'").bind(&id).fetch_one(&db).await.map_err(|e| e.to_string())?;
            if exists == 0 { return Err("Task is no longer open".into()); }
        }
        match action.as_str() {
            "pin" => { open_note(&app,&id,true)?; put(&db,&pin,"true").await?; remove(&db,&snooze).await?; }
            "show" => { open_note(&app,&id,true)?; remove(&db,&snooze).await?; }
            "unpin" => { remove(&db,&pin).await?; remove(&db,&snooze).await?; close_note(&app,&id); }
            "dismiss" => { remove(&db,&pin).await?; remove(&db,&snooze).await?; close_note(&app,&id); }
            "snooze" => {
                let due: String = sqlx::query_scalar("SELECT CAST(unixepoch('now')+900 AS TEXT)").fetch_one(&db).await.map_err(|e| e.to_string())?;
                put(&db,&snooze,&due).await?; close_note(&app,&id);
            }
            "complete" => {
                sqlx::query("UPDATE tasks SET status='done',completed_at=CURRENT_TIMESTAMP,updated_at=CURRENT_TIMESTAMP WHERE id=? AND status!='done'").bind(&id).execute(&db).await.map_err(|e| e.to_string())?;
                remove(&db,&pin).await?; remove(&db,&snooze).await?; close_note(&app,&id);
            }
            _ => return Err("Unknown sticky action".into())
        }
        let _ = app.emit("sticky-changed", ());
        Ok(())
    }
}

#[cfg(desktop)]
async fn tick(app: &AppHandle, restore: bool) -> Result<(), String> {
    let state = app.state::<DbInstances>();
    let db = pool(&state).await?;
    // Remove companion state when a task is deleted or completed elsewhere.
    let stale = sqlx::query("SELECT key FROM app_settings WHERE (key LIKE 'sticky_task:%' OR key LIKE 'sticky_snooze:%' OR key LIKE 'sticky_reminded:%') AND NOT EXISTS (SELECT 1 FROM tasks WHERE id=substr(key,instr(key,':')+1) AND status!='done')")
        .fetch_all(&db).await.map_err(|e| e.to_string())?;
    for row in stale {
        let key: String = row.get("key");
        if let Some((_, id)) = key.split_once(':') { close_note(app,id); }
        remove(&db,&key).await?;
    }
    let rows = sqlx::query("SELECT t.id FROM tasks t JOIN app_settings s ON s.key='sticky_snooze:'||t.id WHERE t.status!='done' AND CAST(s.value AS INTEGER)<=unixepoch('now')")
        .fetch_all(&db).await.map_err(|e| e.to_string())?;
    for row in rows {
        let id: String = row.get("id");
        if open_note(app,&id,false).is_ok() { remove(&db,&format!("sticky_snooze:{id}")).await?; }
    }
    if restore {
        let rows = sqlx::query("SELECT t.id FROM tasks t JOIN app_settings s ON s.key='sticky_task:'||t.id WHERE t.status!='done' AND s.value='true' AND NOT EXISTS (SELECT 1 FROM app_settings WHERE key='sticky_snooze:'||t.id)")
            .fetch_all(&db).await.map_err(|e| e.to_string())?;
        for row in rows { let id: String = row.get("id"); let _ = open_note(app,&id,false); }
    }
    let enabled: Option<String> = sqlx::query_scalar("SELECT value FROM app_settings WHERE key='deadlineReminders'").fetch_optional(&db).await.map_err(|e| e.to_string())?;
    if enabled.as_deref() == Some("false") { return Ok(()); }
    let rows = sqlx::query("SELECT id,due_at FROM tasks WHERE priority=3 AND status!='done' AND date(due_at)<=date('now','localtime','+1 day') AND NOT EXISTS (SELECT 1 FROM app_settings WHERE key='sticky_snooze:'||tasks.id) AND NOT EXISTS (SELECT 1 FROM app_settings WHERE key='sticky_reminded:'||tasks.id AND value=tasks.due_at)")
        .fetch_all(&db).await.map_err(|e| e.to_string())?;
    for row in rows {
        let id: String = row.get("id");
        let due: String = row.get("due_at");
        if open_note(app,&id,false).is_ok() { put(&db,&format!("sticky_reminded:{id}"),&due).await?; }
    }
    Ok(())
}
#[cfg(desktop)]
pub fn setup(app: &mut tauri::App) {
    use tauri::menu::{Menu, MenuItem};
    use tauri::tray::{TrayIconBuilder, TrayIconEvent, MouseButton, MouseButtonState};
    let handle = app.handle().clone();
    let tray = (|| -> tauri::Result<()> {
        let open = MenuItem::with_id(app,"open","Open DevTask",true,None::<&str>)?;
        let quit = MenuItem::with_id(app,"quit","Quit DevTask",true,None::<&str>)?;
        let menu = Menu::with_items(app,&[&open,&quit])?;
        let mut builder = TrayIconBuilder::with_id("devtask-tray").menu(&menu).tooltip("DevTask — open tasks and reminders");
        if let Some(icon) = app.default_window_icon() { builder = builder.icon(icon.clone()); }
        builder.on_menu_event(|app,event| match event.id.as_ref() {
            "open" => show_main(app), "quit" => app.exit(0), _ => {}
        }).show_menu_on_left_click(false).on_tray_icon_event(|tray,event| {
            if let TrayIconEvent::Click {button:MouseButton::Left,button_state:MouseButtonState::Up,..}=event { show_main(tray.app_handle()); }
        }).build(app)?;
        Ok(())
    })();
    if tray.is_ok() {
        if let Some(window) = app.get_webview_window("main") {
            if std::env::args().any(|arg| arg == "--background") { let _ = window.hide(); }
            let main = window.clone();
            window.on_window_event(move |event| if let tauri::WindowEvent::CloseRequested{api,..}=event {api.prevent_close(); let _=main.hide();});
        }
    }
    tauri::async_runtime::spawn(async move {
        let mut restore = true;
        loop {
            if tick(&handle,restore).await.is_ok() { restore=false; }
            tokio::time::sleep(std::time::Duration::from_secs(15)).await;
        }
    });
}
#[cfg(desktop)]
pub fn show_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") { let _=window.show(); let _=window.unminimize(); let _=window.set_focus(); }
}
#[cfg(test)]
mod tests {
    use super::valid_id;
    #[test] fn safe_labels() { assert!(valid_id("a-b_123")); assert!(!valid_id("a/b")); assert!(!valid_id("")); }
}

#[tauri::command]
pub fn sticky_autostart(app: AppHandle, enabled: Option<bool>) -> Result<bool, String> {
    #[cfg(desktop)]
    {
        use tauri_plugin_autostart::ManagerExt;
        let manager = app.autolaunch();
        if let Some(value) = enabled {
            if value { manager.enable().map_err(|e| e.to_string())?; }
            else { manager.disable().map_err(|e| e.to_string())?; }
        }
        manager.is_enabled().map_err(|e| e.to_string())
    }
    #[cfg(not(desktop))]
    { let _ = (app,enabled); Ok(false) }
}
