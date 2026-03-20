use tauri::Emitter;

/// Say hello to the world
#[tauri::command]
pub fn hello_world(name: String) -> String {
    format!("Hello, {}! Welcome to Data Export Tool.", name)
}

/// Ping command for testing
#[tauri::command]
pub async fn ping(window: tauri::Window) -> Result<String, String> {
    window
        .emit("ping-response", "Pong from backend!")
        .map_err(|e| e.to_string())?;
    Ok("Ping successful!".to_string())
}
