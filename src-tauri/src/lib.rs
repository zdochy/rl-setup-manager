mod api;
mod game;
pub mod save;

use tauri::Manager;

#[tauri::command]
fn game_status() -> game::GameStatus {
    game::status()
}

fn env(app: &tauri::AppHandle) -> Result<api::Env, String> {
    let documents = app.path().document_dir().map_err(|e| e.to_string())?;
    Ok(api::Env::from_documents(&documents))
}

// Blocking file work: `async` makes Tauri run these off the window thread.
// Every one of them refuses unless the game is closed (see `save::guard`).

#[tauri::command(async)]
fn accounts(app: tauri::AppHandle) -> Result<Vec<api::AccountInfo>, String> {
    api::accounts(&env(&app)?, &game::status)
}

#[tauri::command(async)]
fn current_settings(app: tauri::AppHandle, account: String) -> Result<Vec<api::FieldView>, String> {
    api::current(&env(&app)?, &account, &game::status)
}

#[tauri::command(async)]
fn presets(app: tauri::AppHandle) -> Result<Vec<api::PresetInfo>, String> {
    api::presets(&env(&app)?)
}

#[tauri::command(async)]
fn save_current_as_preset(
    app: tauri::AppHandle,
    account: String,
    name: String,
    categories: Option<Vec<String>>,
) -> Result<api::SavedPreset, String> {
    api::save_current_as_preset(
        &env(&app)?,
        &account,
        &name,
        categories.as_deref(),
        &game::status,
    )
}

#[tauri::command(async)]
fn preview_preset(
    app: tauri::AppHandle,
    account: String,
    file: String,
) -> Result<Vec<api::DiffRow>, String> {
    api::preview(&env(&app)?, &account, &file, &game::status)
}

#[tauri::command(async)]
fn apply_preset(
    app: tauri::AppHandle,
    account: String,
    file: String,
) -> Result<api::ApplyReport, String> {
    api::apply(&env(&app)?, &account, &file, &game::status)
}

#[tauri::command]
fn categories() -> Vec<save::category::CategoryInfo> {
    api::categories()
}

#[tauri::command(async)]
fn preview_mix(
    app: tauri::AppHandle,
    account: String,
    choices: Vec<api::MixChoice>,
) -> Result<Vec<api::MixGroup>, String> {
    api::preview_mix(&env(&app)?, &account, &choices, &game::status)
}

#[tauri::command(async)]
fn apply_mix(
    app: tauri::AppHandle,
    account: String,
    choices: Vec<api::MixChoice>,
) -> Result<api::ApplyReport, String> {
    api::apply_mix(&env(&app)?, &account, &choices, &game::status)
}

#[tauri::command(async)]
fn backups(app: tauri::AppHandle) -> Result<Vec<api::BackupInfo>, String> {
    api::backups(&env(&app)?)
}

#[tauri::command(async)]
fn preview_restore(app: tauri::AppHandle, id: String) -> Result<Vec<api::DiffRow>, String> {
    api::preview_restore(&env(&app)?, &id, &game::status)
}

#[tauri::command(async)]
fn restore_backup(app: tauri::AppHandle, id: String) -> Result<usize, String> {
    api::restore(&env(&app)?, &id, &game::status)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            game_status,
            accounts,
            current_settings,
            presets,
            save_current_as_preset,
            preview_preset,
            apply_preset,
            categories,
            preview_mix,
            apply_mix,
            backups,
            preview_restore,
            restore_backup
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
