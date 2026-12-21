mod tasks;
mod planner;
mod workspace;
mod backup;
use serde::Serialize;
use tauri_plugin_sql::{Migration, MigrationKind};
const CALENDAR: &str = include_str!("../migrations/002_calendar.sql");
const SCHEMA: &str = include_str!("../migrations/001_initial.sql");
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct FoundationStatus { version: &'static str, schema_version: u32 }
#[tauri::command]
fn foundation_status() -> FoundationStatus {
    FoundationStatus { version: env!("CARGO_PKG_VERSION"), schema_version: 2 }
}
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_sql::Builder::default().add_migrations(
            "sqlite:devtask.db",
            vec![Migration { version: 1, description: "initial_schema", sql: SCHEMA, kind: MigrationKind::Up }, Migration { version: 2, description: "calendar_events", sql: CALENDAR, kind: MigrationKind::Up }]
        ).build())
        .invoke_handler(tauri::generate_handler![foundation_status, tasks::list_tasks, tasks::save_task, tasks::delete_task, planner::list_planner, planner::save_project, planner::save_goal, planner::save_milestone, planner::save_event, planner::delete_event, planner::delete_milestone, planner::delete_goal, workspace::list_workspace, workspace::save_note, workspace::delete_note, workspace::save_focus_session, workspace::set_setting, workspace::database_integrity, backup::export_backup, backup::restore_backup, backup::list_local_backups, backup::read_local_backup])
        .run(tauri::generate_context!())
        .expect("failed to run DevTask");
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn status_version_is_current() {
        assert_eq!(foundation_status().schema_version, 2);
        assert!(!SCHEMA.is_empty());
    }
}
