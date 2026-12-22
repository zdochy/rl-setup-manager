mod game;
pub mod save;

#[tauri::command]
fn game_status() -> game::GameStatus {
    game::status()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![game_status])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
