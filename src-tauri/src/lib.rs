//! Orbit's native application core.
//!
//! Keep the WebView thin: domain rules, integrations, persistence, and
//! orchestration belong in this crate.

pub mod application;
mod commands;
pub mod domain;
pub mod events;
pub mod infrastructure;

use application::AppState;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| -> Result<(), Box<dyn std::error::Error>> {
            let database_path = app.path().app_local_data_dir()?.join("orbit.sqlite3");
            app.manage(AppState::with_database(database_path)?);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::runtime::get_runtime_diagnostics,
            commands::runtime::probe_codex_app_server,
            commands::system::get_system_status,
            commands::workspace::create_project,
            commands::workspace::list_projects,
            commands::workspace::archive_project,
            commands::workspace::create_initiative,
            commands::workspace::list_initiatives,
            commands::workspace::transition_initiative,
            commands::workspace::create_task,
            commands::workspace::list_tasks,
            commands::workspace::transition_task,
            commands::workspace::list_timeline,
            commands::workspace::save_brief,
            commands::workspace::get_brief,
            commands::workspace::record_decision,
            commands::workspace::list_decisions,
            commands::workspace::record_artifact,
            commands::workspace::list_artifacts,
            commands::workspace::search_workspace,
            commands::workspace::export_local_backup,
            commands::code_environment::connect_code_repository,
            commands::code_environment::preview_repository_import,
            commands::code_environment::confirm_repository_import,
            commands::code_environment::list_code_repositories,
            commands::code_environment::list_code_work,
            commands::code_environment::create_code_work,
            commands::code_environment::open_work_conversation,
            commands::code_environment::list_work_conversation_messages,
            commands::code_environment::send_work_chat_message,
            commands::code_environment::interrupt_work_chat,
            commands::code_environment::list_project_worktrees,
            commands::code_environment::preview_project_worktree,
            commands::code_environment::confirm_project_worktree,
            commands::code_environment::open_repository_conversation,
            commands::code_environment::list_repository_conversation_messages,
            commands::code_environment::send_repository_chat_message,
            commands::code_environment::interrupt_repository_chat,
            commands::code_environment::open_worktree_conversation,
            commands::code_environment::list_worktree_conversation_messages,
            commands::code_environment::send_worktree_chat_message,
            commands::code_environment::interrupt_worktree_chat,
            commands::code_environment::get_code_repository,
            commands::code_environment::get_code_environment,
            commands::code_environment::preview_worktree_creation,
            commands::code_environment::preview_worktree_removal,
            commands::code_environment::confirm_worktree_preview,
            commands::codex_contextual::run_codex_analysis,
            commands::codex_session::start_codex_session,
            commands::codex_session::get_codex_session,
            commands::codex_session::cancel_codex_session,
            commands::conversation::create_free_conversation,
            commands::conversation::list_free_conversations,
            commands::conversation::get_free_conversation,
            commands::conversation::rename_free_conversation,
            commands::conversation::update_free_conversation_model,
            commands::conversation::preview_delete_free_conversation,
            commands::conversation::delete_free_conversation,
            commands::conversation::append_free_conversation_message,
            commands::conversation::list_free_conversation_messages,
            commands::conversation::start_free_chat,
            commands::conversation::send_free_chat_message,
            commands::conversation::interrupt_free_chat
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
