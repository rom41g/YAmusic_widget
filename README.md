# 🎵 Yandex Music Widget

Красивый десктопный виджет Яндекс.Музыки с эквалайзерной анимацией, перетаскиванием и перемоткой треков.

## ✨ Особенности

- **Эквалайзерная визуализация** — живая анимация полосок в стиле Yandex Music
- **Перетаскивание окна** — окно можно свободно перемещать по рабочему столу (благодаря `always_on_top` и декорациям)
- **Перемотка треков** — клик по прогресс-бару перемотывает воспроизведение
- **Управление громкостью** — ползунок громкости с визуальным фидбэком
- **Стиль Яндекс.Музыки** — тёмная тема, фирменный красный градиент (#fc3f4d → #ff6a00)
- **Плавные анимации** — CSS transitions и GPU-accelerated transforms

## 📋 Требования для сборки

```bash
# 1. Rust (toolchain)
rustup toolchain install stable-x86_64-pc-windows-msvc

# 2. Tauri CLI
cargo install tauri-cli@latest

# 3. Node.js & npm (для dev-режима)
npm -g add @tauri-apps/cli

# 4. Опционально — ytmusicapi для получения данных о треке
pip install ytmusicapi requests
```

## 🚀 Запуск

### Dev режим (hot reload):

```bash
cd yt-widget
cargo tauri dev
```

Окно виджета откроется автоматически на рабочем столе.

### Release сборка:

```bash
cargo tauri build
```

Скомпилированный `.msi` установщик будет в `target/release/bundle/msi/`.

## 📁 Структура проекта

```
yt-widget/
├── public/                 # Frontend (HTML/CSS/JS)
│   └── index.html         # Весь UI + анимации
├── src-tauri/            # Rust backend
│   ├── Cargo.toml        # Зависимости
│   ├── build.rs          # Пост-обработка сборки
│   ├── tauri.conf.json   # Конфиг приложения
│   └── src/main.rs       # Основной код (окна, API)
├── README.md             # Эта документация
└── tauri.conf.json       # Tauri конфиг
```

## 🎨 Дизайн-система Yandex Music

```css
:root {
  --yandex-primary:    #fc3f4d; /* фирменный красный */
  --yandex-secondary:  #ff6a00; /* оранжевый акцент */
  --bg-dark:           #121212;
  --text-primary:      #ffffff;
  --gradient-1:        linear-gradient(135deg, #fc3f4d, #ff6a00);
}
```

## 🛠 Технологии

| Слой | Технология | Роль |
|------|-----------|------|
| **Frontend** | HTML + CSS + Vanilla JS | UI, анимации, интерактивность |
| **Backend** | Rust (Tauri) | Окно, перетаскивание, API вызовы |
| **API Client** | ytmusicapi (Rust crate) | Получение данных о треке |

## 🐛 Известные ограничения

- Для получения реальных данных о текущем треке из Яндекс.Музыки рекомендуется использовать Selenium/Playwright через headless browser (в проекте есть пример в `widget_api.rs`).
- Эквалайзерная анимация — процедурная (без реального анализа аудио), но визуально имитирует реакцию на басы и высокие частоты.

## 📝 Лицензия

MIT © 2026
