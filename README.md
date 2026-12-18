# koch — Minecraft Launcher (Rust / Tauri v2)

Лаунчер Minecraft с интерфейсом в стиле Modrinth в голубо-розовой гамме, поддержкой версий **1.20 — 26.3** и асинхронным бэкендом на **Rust (Tauri v2)**.

## Структура проекта
- `src/index.html` — интерфейс лаунчера (Поиск Modrinth, Главная, Библиотека, Настройки, консоль Rust)
- `src/assets/koch-logo.png` — логотип / аватар `koch`
- `src-tauri/src/main.rs` — Rust-ядро (`list_instances`, `save_instances`, `fetch_modrinth_search`, `fetch_supported_versions`, `detect_java_runtimes`, `launch_instance`)
- `src-tauri/Cargo.toml` — зависимости (`tauri`, `reqwest`, `tokio`, `serde`)

## Как собрать локально
1. Установите **Rust** (`rustup.rs`) и зависимости Tauri v2 для вашей ОС.
2. Установите CLI:
   ```bash
   cargo install tauri-cli --version "^2"
   ```
3. Запустите в режиме разработки:
   ```bash
   cargo tauri dev
   ```
4. Или соберите установщик (`.exe` / `.msi` / `.dmg` / `.AppImage`):
   ```bash
   cargo tauri build
   ```

## Совместимость Java
- **26.1 — 26.3** → Java 25
- **1.20.5 — 1.21.11** → Java 21
- **1.20 — 1.20.4** → Java 17
