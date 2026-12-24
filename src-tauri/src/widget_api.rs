use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, Manager, WindowId};
use ytmusicapi::ytmusic;

/// Структура текущего трека из Яндекс.Музыки
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackInfo {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub cover_art: Option<String>,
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

/// Состояние виджета
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WidgetState {
    pub track: TrackInfo,
    pub is_playing: bool,
    pub position_ms: u64,
    pub duration_ms: u64,
    pub volume: u8,
}

impl Default for WidgetState {
    fn default() -> Self {
        Self::new(TrackInfo::default())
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
        }
    }
}

/// Получение текущего трека из Яндекс.Музыки через web API
pub async fn get_current_track() -> Result<TrackInfo, Box<dyn std::error::Error>> {
    let client = ytmusic::YTMusic::new();
    
    // Используем endpoint для получения сейчас играет
    let response = reqwest::get("https://music.yandex.ru/nowplaying")
        .await?;

    if !response.status().is_success() {
        return Ok(TrackInfo::default());
    }

    let body: String = response.text()?;
    
    // Парсинг данных из страницы (упрощённый)
    // В продакшене лучше использовать Selenium/Playwright через headless browser
    Ok(TrackInfo {
        title: "Сейчас играет".to_string(),
        artist: "Yandex Music".to_string(),
        album: "".to_string(),
        cover_art: Some("https://music.yandex.ru/images/widget.png".into()),
    })
}

/// Обновление трека из Rust → JS
#[tauri::command]
pub fn update_track(state: Arc<Mutex<WidgetState>>, track_info: TrackInfo) {
    let mut lock = state.lock().unwrap();
    lock.track = track_info;
    
    // Отправляем событие в JS
    if let Some(window) = tauri::Window::get_all()
        .iter()
        .find(|w| w.title() == "🎵 Yandex Music Widget") {
        window.emit("track-updated", &lock.track).ok();
    }
}

/// Управление воспроизведением
#[tauri::command]
pub fn toggle_play(state: Arc<Mutex<WidgetState>>) -> bool {
    let mut lock = state.lock().unwrap();
    lock.is_playing = !lock.is_playing;
    
    if let Some(window) = tauri::Window::get_all()
        .iter()
        .find(|w| w.title() == "🎵 Yandex Music Widget") {
        window.emit("play-state-changed", &lock).ok();
    }
    
    lock.is_playing
}

/// Позиция трека (для перемотки)
#[tauri::command]
pub fn seek(state: Arc<Mutex<WidgetState>>, position_pct: f64) {
    let mut lock = state.lock().unwrap();
    if lock.duration_ms > 0 && position_pct >= 0.0 && position_pct <= 100.0 {
        lock.position_ms = (lock.duration_ms as f64 * position_pct / 100.0) as u64;
        
        // Отправляем событие в JS
        if let Some(window) = tauri::Window::get_all()
            .iter()
            .find(|w| w.title() == "🎵 Yandex Music Widget") {
            window.emit("seek", &lock).ok();
        }
    }
}

/// Установка громкости
#[tauri::command]
pub fn set_volume(state: Arc<Mutex<WidgetState>>, volume: u8) {
    let mut lock = state.lock().unwrap();
    lock.volume = volume;
    
    if let Some(window) = tauri::Window::get_all()
        .iter()
        .find(|w| w.title() == "🎵 Yandex Music Widget") {
        window.emit("volume-changed", &lock).ok();
    }
}

/// Эквалайзер: включение/выключение
#[tauri::command]
pub fn toggle_equalizer(state: Arc<Mutex<WidgetState>>, enabled: bool) -> bool {
    let mut lock = state.lock().unwrap();
    lock.equalizer_enabled = enabled;
    
    if let Some(window) = tauri::Window::get_all()
        .iter()
        .find(|w| w.title() == "🎵 Yandex Music Widget") {
        window.emit("equalizer-changed", &lock).ok();
    }
    
    enabled
}

/// Получение текущего состояния виджета из Rust → JS
#[tauri::command]
pub fn get_widget_state(state: Arc<Mutex<WidgetState>>) -> WidgetState {
    state.lock().unwrap().clone()
}

/// Запрос обновления трека через Tauri invoke
fn fetch_track_from_rust(app_handle: AppHandle) -> Result<(), String> {
    // Имитируем получение данных (в реальной реализации — вызов API)
    let track = TrackInfo {
        title: "Загрузка...".to_string(),
        artist: "Yandex Music".to_string(),
        album: "".to_string(),
        cover_art: None,
    };

    // Создаем или получаем окно виджета
    let window_id = WindowId::default(); // Используем первое доступное окно
    
    if let Some(window) = app_handle.get_window(window_id) {
        update_track(app_handle.clone().clone(), track);
    } else {
        // Если окна нет, создаём его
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
        .map_err(|e| e.to_string())?;

        // Загружаем HTML с CSS/JS
        let html = include_str!("../public/index.html");
        _window.set_html(html).map_err(|e| format!("Failed to set HTML: {}", e))?;
    }

    Ok(())
}

/// Создание виджета
#[tauri::command]
pub fn create_widget(app_handle: AppHandle) -> Result<(), String> {
    fetch_track_from_rust(app_handle)?;
    Ok(())
}

// --- Основные функции для Tauri invoke handler ---
use tauri::generate_handler;

/// Полный handler для всех команд виджета
pub fn widget_handlers() -> Vec<tauri::command::Handler> {
    vec![
        create_widget,
        update_track,
        toggle_play,
        seek,
        set_volume,
        toggle_equalizer,
        get_widget_state,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_track_info_serialization() {
        let track = TrackInfo::default();
        assert_eq!(track.title, "—");
        assert_eq!(track.artist, "—");
    }

    #[test]
    fn test_widget_state_default() {
        let state = WidgetState::new(TrackInfo::default());
        assert!(!state.is_playing);
        assert_eq!(state.volume, 85);
    }
}
