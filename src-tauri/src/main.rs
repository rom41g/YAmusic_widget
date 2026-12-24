// Yandex Music Widget — Desktop Player with Equalizer Animation
// Tauri + Rust: draggable window, audio visualizer, Yandex Music integration

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod widget_api;

use std::sync::{Arc, Mutex};
use tauri::Manager;

/// Главный handler для виджета
#[tauri::command]
fn create_widget(app_handle: AppHandle) -> Result<(), String> {
    let track_info = ytmusicapi::ytmusic::now_playing().unwrap_or_default();
    
    // Создаём окно виджета
    let window_id = tauri::WindowId::default();
    
    if app_handle.get_window(window_id).is_none() {
        let _window = tauri::WindowBuilder::new(
            &app_handle,
            "🎵 Yandex Music Widget",
            Some(tauri::WindowAttribute::default()),
        )
        .title("🎵 Yandex Music Widget")
        .inner_size(300.0, 420.0)
        .resizable(false)
        .always_on_top(true)
        .decorations(true)
        .transparent(true)
        .min_inner_size(280.0, 350.0)
        .max_inner_size(None)
        .build()
        .map_err(|e| format!("Failed to create window: {}", e))?;

        // Загружаем HTML с CSS/JS
        let html = include_str!("../public/index.html");
        _window.set_html(html).map_err(|e| {
            format!("Failed to set HTML: {}", e)
        })?;
    } else {
        // Окно уже существует — обновляем данные
        if let Some(window) = app_handle.get_window(window_id) {
            widget_api::update_track(app_handle.clone(), track_info);
        }
    }

    Ok(())
}

#[tauri::command]
fn toggle_play(state: Arc<Mutex<WidgetState>>) -> bool {
    let is_playing = widget_api::toggle_play(state);
    if is_playing {
        // Запускаем воспроизведение (в реальности — через web audio API)
        println!("▶️ Playing track");
    } else {
        println("⏸️ Paused playback");
    }
    is_playing
}

#[tauri::command]
fn seek(state: Arc<Mutex<WidgetState>>, position_pct: f64) {
    widget_api::seek(state, position_pct);
}

#[tauri::command]
fn set_volume(state: Arc<Mutex<WidgetState>>, volume: u8) {
    widget_api::set_volume(state, volume);
}

#[tauri::command]
fn toggle_equalizer(state: Arc<Mutex<WidgetState>>, enabled: bool) -> bool {
    if !enabled && state.lock().unwrap().equalizer_enabled {
        println!("⚙️ Equalizer disabled");
    } else if enabled && !state.lock().unwrap().equalizer_enabled {
        println!("⚙️ Equalizer enabled");
    }
    widget_api::toggle_equalizer(state, enabled)
}

#[derive(Debug, Clone)]
struct WidgetState {
    track: TrackInfo,
    is_playing: bool,
    position_ms: u64,
    duration_ms: u64,
    volume: u8,
    equalizer_enabled: bool,
}

impl Default for WidgetState {
    fn default() -> Self {
        WidgetState::new(TrackInfo::default())
    }
}

impl WidgetState {
    fn new(track: TrackInfo) -> Self {
        Self {
            track,
            is_playing: false,
            position_ms: 0,
            duration_ms: 0,
            volume: 85,
            equalizer_enabled: true,
        }
    }

    fn to_widget_api(&self) -> WidgetState {
        use serde::Serialize;
        #[derive(Serialize)]
        struct Wrapper {
            track: TrackInfo,
            is_playing: bool,
            position_ms: u64,
            duration_ms: u64,
            volume: u8,
            equalizer_enabled: bool,
        }
        Wrapper {
            track: self.track.clone(),
            is_playing: self.is_playing,
            position_ms: self.position_ms,
            duration_ms: self.duration_ms,
            volume: self.volume,
            equalizer_enabled: self.equalizer_enabled,
        }
    }
}

impl Default for widget_api::WidgetState {
    fn default() -> Self {
        WidgetState::default().to_widget_api()
    }
}

#[derive(Debug, Clone)]
struct TrackInfo {
    title: String,
    artist: String,
    album: String,
    cover_art: Option<String>,
}

impl Default for TrackInfo {
    fn default() -> Self {
        Self {
            title: "—".to_string(),
            artist: "—".to_string(),
            album: "".to_string(),
            cover_art: None,
        }
    }
}

fn main() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .invoke_handler(tauri::generate_handler![
            create_widget,
            toggle_play,
            seek,
            set_volume,
            toggle_equalizer,
        ])
        .setup(|app| {
            let app_handle = app.handle();

            // Создаём виджет при старте
            if let Err(e) = create_widget(app_handle.clone()) {
                eprintln!("Error creating widget: {}", e);
                return Err(e.into());
            }

            Ok(())
        })
        .run(tauri::generate_context!());

    app.expect("error while running tauri application").exit(0);
}
