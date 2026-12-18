# koch Badge — Fabric Mod

Клиентский мод, который добавляет голубую букву **`k`** слева от ника:
- в **Tab-листе** (`PlayerListHudMixin`)
- **над головой игрока** (`EntityRendererMixin`)

Сделано для лаунчера **koch** (`made by leverfall_`).

## Сборка через GitHub Actions
1. Создай репозиторий на GitHub и загрузи содержимое папки `koch-badge-mod` (включая `.github/workflows/build.yml`).
2. Открой вкладку **Actions** → запусти **Build koch Badge Mod (Fabric)**.
3. Скачай артефакт **`koch-badge-fabric-jar`** и положи `.jar` в папку `mods/` твоего профиля Fabric.

## Смена цвета или версии Minecraft
- Цвет буквы `k` задаётся в `KochBadgeClient.java` (`BADGE_COLOR = 0x38BDF8`).
- Версия Minecraft / Yarn / Fabric API меняется в `gradle.properties`.
- Чтобы другие игроки с `koch` видели друг у друга значок `k`, подгружай список онлайн-UUID с твоего API в `KochBadgeClient.KOCH_USERS`.
