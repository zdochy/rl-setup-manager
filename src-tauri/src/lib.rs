mod api;
mod game;
mod pros;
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

// ---------------------------------------------------------------- pro players (read-only catalog)

#[tauri::command(async)]
fn pros_list(
    query: String,
    input: Option<String>,
    only_deadzone: bool,
    offset: usize,
    limit: usize,
) -> Result<pros::ProPage, String> {
    pros::list(&query, input.as_deref(), only_deadzone, offset, limit)
}

#[tauri::command]
fn pro_player(id: String) -> Result<pros::ProPlayer, String> {
    pros::player(&id)
}

#[tauri::command(async)]
fn pro_camera_compare(
    app: tauri::AppHandle,
    account: String,
    id: String,
) -> Result<Vec<api::CameraRow>, String> {
    api::pro_camera_compare(&env(&app)?, &account, &id, &game::status)
}

#[tauri::command(async)]
fn pro_to_preset(
    app: tauri::AppHandle,
    account: String,
    id: String,
    name: String,
) -> Result<api::SavedPreset, String> {
    api::pro_to_preset(&env(&app)?, &account, &id, &name, &game::status)
}

/// Where one of the player's links goes (domain, and whether it opens without asking).
#[tauri::command]
fn pro_link_info(id: String, which: String) -> Result<pros::LinkInfo, String> {
    pros::link_info(&id, &which)
}

/// Opens one of the player's own links in the default browser. The front names the player and
/// which link (page, camera, deadzone, controls); the https address always comes from the bundled
/// data. Only Liquipedia opens directly: the sources come from a wiki anyone can edit, so any
/// other site is refused unless `confirmed` (the screen shows the domain and asks first).
#[tauri::command]
fn open_pro_link(id: String, which: String, confirmed: bool) -> Result<(), String> {
    let url = pros::link(&id, &which, confirmed)?;
    #[cfg(windows)]
    let mut cmd = std::process::Command::new("explorer.exe");
    #[cfg(not(windows))]
    let mut cmd = std::process::Command::new("xdg-open");
    cmd.arg(url).spawn().map(|_| ()).map_err(|e| e.to_string())
}

#[tauri::command(async)]
fn bindings(app: tauri::AppHandle, account: String) -> Result<api::BindingsView, String> {
    api::bindings(&env(&app)?, &account, &game::status)
}

// ---------------------------------------------------------------- share codes

#[tauri::command(async)]
fn share_code(
    app: tauri::AppHandle,
    file: String,
    categories: Option<Vec<String>>,
) -> Result<api::ShareCode, String> {
    api::share_code(&env(&app)?, &file, categories.as_deref())
}

#[tauri::command]
fn import_check(code: String) -> Result<api::ImportReview, String> {
    api::import_check(&code)
}

#[tauri::command(async)]
fn import_save(
    app: tauri::AppHandle,
    code: String,
    name: String,
) -> Result<api::SavedPreset, String> {
    api::import_save(&env(&app)?, &code, &name)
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
fn preview_restore(app: tauri::AppHandle, id: String) -> Result<api::RestorePreview, String> {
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
            restore_backup,
            pros_list,
            pro_player,
            pro_camera_compare,
            pro_to_preset,
            pro_link_info,
            bindings,
            share_code,
            import_check,
            import_save,
            open_pro_link
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
