mod gold;

#[tauri::command]
async fn refresh_gold_snapshot() -> Result<gold::GoldTick, String> {
    gold::refresh_gold_snapshot().await
}

#[tauri::command]
async fn get_gold_daily(days: usize) -> Result<Vec<gold::GoldDailyPoint>, String> {
    gold::get_gold_daily(days).await
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            refresh_gold_snapshot,
            get_gold_daily,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}