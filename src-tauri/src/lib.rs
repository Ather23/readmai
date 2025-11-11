#[tauri::command]
async fn prompt(prompt: &str) -> Result<String, String> {
    let mut chat = nemembory_chat::AgentChat::new(nemembory_core::ModelProvider::Anthropic);
    let answer = chat.run(prompt, 10).await;
    match answer {
        Ok(answer) => Ok(answer.clone()),
        Err(e) => Ok("Error".to_string()),
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder
        ::default()
        .setup(|app| { Ok(()) })
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![prompt])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

//TODO:
// 1. Make it stream
// 2. Fix input bug
// 3. Available agents
// 4. Agents menu
