use tauri::LogicalPosition;
use tauri::WebviewUrl;
use tauri::webview::WebviewBuilder;
use tauri::window::{Effect, EffectsBuilder, WindowBuilder};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let window = WindowBuilder::new(app, "main")
                .title("tauri-noredirectionbitmap-repro")
                .inner_size(800.0, 600.0)
                .transparent(true)
                // .no_redirection_bitmap(true)
                .effects(EffectsBuilder::new().effect(Effect::Mica).build())
                .build()?;

            let size = window.inner_size()?;
            window.add_child(
                WebviewBuilder::new("main", WebviewUrl::default())
                    .transparent(true)
                    .auto_resize(),
                LogicalPosition::new(0.0, 0.0),
                size,
            )?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
