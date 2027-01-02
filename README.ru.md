# wallpaper-rs

<p align="center">🌐 <b>语言 / Language</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

**Кроссплатформенное приложение для обоев и единый рабочий стол** на **Rust + egui/eframe** (Windows / macOS / Linux / Android). В одном интерфейсе: **статичные обои**, **слайд-шоу**, **живые видеообои**, **локальная и онлайн-музыка**, **локальное видео и ТВ-эфир**, **управление подсветкой и HID-периферией**, а также **локальное распознавание лиц**. По умолчанию открывается **Онлайн-библиотека**; **без аккаунтов, подписок и телеметрии.** ТВ-трансляции загружают официальные страницы и могут требовать вход.

<p>
  <img alt="Release Build" src="https://github.com/shuying-code/wallpaper-rs/actions/workflows/release.yml/badge.svg">
  <img alt="Rust" src="https://img.shields.io/badge/rust-1.85%2B-orange">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux%20%7C%20Android%20%7C%20iOS-2f6fed">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green">
  <img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/wallpaper-rs?display_name=tag">
  <img alt="Downloads" src="https://img.shields.io/github/downloads/shuying-code/wallpaper-rs/total?color=green">
</p>

<p align="center"><img src="assets/screenshot-online.png" width="100%" alt="Онлайн-библиотека"></p>
<p align="center"><img src="assets/screenshot-library.png" width="49%" alt="Библиотека"> <img src="assets/screenshot-slideshow.png" width="49%" alt="Слайд-шоу"></p>

---

## Почему wallpaper-rs

- **Нативный и лёгкий, без Electron**: Rust + egui/eframe со встроенными CJK-шрифтами; WebView2/mpv нужны на Windows только по требованию для ТВ-эфира и видео.
- **5 разделов в одном окне**: Обои, Музыка, Видео, Оборудование и Распознавание лиц с адаптивной вёрсткой.
- **Приватность прежде всего**: без аккаунтов и телеметрии; векторы лиц хранятся только локально; без камеры блокировка по простою не включается.
- **17-crate параллельный Cargo Workspace**: ядро, платформа, 4 движка доменов, 7 интегрированных crate удалённого рабочего стола Aurora (`aurora-proto`, `aurora-p2p`, `aurora-client-core`, `aurora-video`, `aurora-viewer`, `aurora-host`, `wp-engine-remote`), а также `wp-ui-pages`, `wallpaper-app` и `wallpaper-android` с опциональными features (`sense`, `peripherals`, `live`, `remote`).

---

## Возможности

- **Aurora Glass v3**: тёмная и светлая темы, сила стекла, уменьшение анимаций и Mica на Windows 11 22H2+.
- **Онлайн-библиотека**: Bing 4K (`bing.ioliu.cn`), Netbian, MoeWalls и MotionBGs — поиск, избранное, загрузка оригиналов/MP4, установка на рабочий стол/экран блокировки/живые обои.
- **Живые обои (Windows / macOS / Linux-X11 / Android)**: окно-хост под иконками + `mpv` (на Android — `VideoWallpaperService` + OpenGL). Пересоздание после сна и кэш постера первого кадра. **mpv не входит в поставку** (на Windows скачивается автоматически).
- **Локальная библиотека и слайд-шоу**: альбомы по папкам, постраничная загрузка по 48, видео в слайд-шоу, режимы Fill/Fit/Stretch/Center/Tile.
- **Музыка, видео и ТВ-эфир**: локальная музыка (до 4000 треков) + независимый онлайн-плеер (Migu/QQMP3/Gequbao); локальное видео; ТВ-каталог 64 каналов (51 бесплатный) на Windows без обхода DRM.
- **Оборудование (Windows)**: ASUS Aura COM, Fan Xpert (только чтение + UAC перезапуск), ATK YOGO75 PRO HID (`373B:119B`, резервная копия до записи), Dareu EM915 HID (`260D:1010`).
- **Распознавание лиц**: встроенный YuNet + загружаемые SFace 128D / ArcFace 512D; ONNX Runtime DirectML на DX12 GPU с откатом на `tract-onnx` CPU; 5 ракурсов, слияние кадров и общий выключатель.
- **Интеграция и watchdog**: автозапуск, трей (Win11 `IsPromoted`), `Ctrl+Alt+W`, `←`/`→`, Bing дня, экран блокировки, watchdog без встроенного токена.

---

## Стек и архитектура

| Слой | Технологии |
| --- | --- |
| GUI / графика | `eframe 0.29` / `egui 0.29`, `image 0.25`, `zune-jpeg`, `moxcms` |
| ML / сенсинг | YuNet + SFace/ArcFace, `ort 2.0.0-rc.10` (DirectML), `tract-onnx 0.23`, `nokhwa 0.10` |
| Медиа / ТВ / сеть | внешний `mpv`, `wry 0.57.3` + `tao 0.37.3` (WebView2), `ureq 2`, `serde`, `sha2` |
| ОС / мобильные | `tray-icon 0.26`, `global-hotkey 0.6`, `rfd 0.14`, `windows 0.62`, `winit 0.30`, `jni 0.22` |

```mermaid
flowchart TB
    subgraph L0["L0 Базовый слой (быстрый .rmeta)"]
        DOM["wp-domain"]
        KIT["wp-ui-kit"]
        APROTO["aurora-proto"]
        ACCORE["aurora-client-core"]
        KIT --> DOM
    end

    subgraph L1["L1 Платформа и параллельные движки"]
        INF["wp-infra-platform"]
        EW["wp-engine-wallpaper"]
        ES["wp-engine-sense (opt)"]
        EP["wp-engine-peripherals (opt)"]
        EL["wp-engine-live (opt)"]
        subgraph Aurora["Стек удалённого рабочего стола Aurora (feature: remote)"]
            AP2P["aurora-p2p"]
            AVID["aurora-video"]
            AVIEW["aurora-viewer"]
            AHOST["aurora-host"]
            ER["wp-engine-remote (opt)"]
        end
        INF --> DOM
        EW --> DOM
        ES --> DOM
        EP --> DOM
        EL --> DOM
        ER --> DOM
        ER --> APROTO
        ER --> ACCORE
        ER --> AP2P
        ER --> AVID
        ER --> AVIEW
        ER --> AHOST
    end

    subgraph L2["L2 Страницы UI и входные оболочки"]
        PAGES["wp-ui-pages (чистые страницы egui)"]
        APP["wallpaper-app (bin: wallpaper-rs)"]
        AND["wallpaper-android (cdylib: libwallpaper_rs.so)"]
        PAGES --> DOM
        PAGES --> KIT
        PAGES -.->|"feature: remote"| ER
        APP --> PAGES
        APP --> INF
        APP --> EW
        APP -.->|"sense"| ES
        APP -.->|"peripherals"| EP
        APP -.->|"live"| EL
        APP -.->|"remote"| ER
        AND --> PAGES
        AND --> INF
        AND --> EW
        AND -.->|"sense"| ES
        AND -.->|"peripherals"| EP
        AND -.->|"live (без remote)"| EL
    end
```

### Зачем разделять на Crate — параллелизм Cargo Workspace

**Почему параллелизм Cargo Workspace (самый частый и выгодный подход):** Единица параллельной компиляции и инкрементального кэша в Cargo — это **Crate**, а не отдельные файлы `.rs`. Внутри одного crate проверка типов, borrow checker и раскрытие proc-macro выполняются в один поток, а правка одной строки инвалидирует весь crate. В широком и плоском DAG Workspace, как только тонкий базовый crate генерирует `.rmeta` (не дожидаясь LLVM codegen), Cargo компилирует все независимые зависимые crate параллельно на всех ядрах CPU. В сочетании с `default-members`, `[target.'cfg(...)'.dependencies]`, опциональными features и многоуровневыми профилями (`[profile.dev]` с `debug = "line-tables-only"` и оптимизацией зависимостей, `[profile.release-fast]`, `[profile.release]` с `lto = "thin"` / thin LTO) сборки становятся кратно быстрее.

**Почему `wallpaper-rs` разделён именно на 17 crate:** Устранён старый монолит ~1.98 МБ (`application.rs` ~700 КБ с 5 тяжёлыми доменами) и двойная линковка `cdylib` при каждой сборке десктопного `bin`.

```mermaid
flowchart BT
    subgraph L0["L0: Тонкая база (.rmeta за 1–2s)"]
        wp_domain["wp-domain<br/>модели домена"]
        wp_ui_kit["wp-ui-kit<br/>виджеты темы"]
        aurora_proto["aurora-proto<br/>протокол"]
        aurora_client_core["aurora-client-core<br/>ядро клиента"]
    end

    subgraph L1["L1: Параллельные движки (тяжёлые deps изолированы)"]
        wp_infra_platform["wp-infra-platform<br/>windows / gtk / objc"]
        wp_engine_wallpaper["wp-engine-wallpaper<br/>ureq / image"]
        wp_engine_sense["wp-engine-sense<br/>tract-onnx / ort / nokhwa<br/>opt: sense"]
        wp_engine_peripherals["wp-engine-peripherals<br/>Aura / ATK / EM915 HID<br/>opt: peripherals"]
        wp_engine_live["wp-engine-live<br/>wry / tao WebView2<br/>opt: live"]

        subgraph L1R["L1R: Параллельный стек Aurora (opt feature: remote)"]
            aurora_p2p["aurora-p2p<br/>quinn"]
            aurora_video["aurora-video<br/>wgpu / mozjpeg"]
            aurora_viewer["aurora-viewer<br/>клиент просмотра"]
            aurora_host["aurora-host<br/>xcap / enigo"]
            wp_engine_remote["wp-engine-remote<br/>фасад remote-движка"]
        end
    end

    subgraph L2["L2: Чистый UI и оболочки по целям"]
        wp_ui_pages["wp-ui-pages<br/>чистые страницы egui"]
        wallpaper_app["wallpaper-app<br/>bin: wallpaper-rs<br/>default-members / без cdylib"]
        wallpaper_android["wallpaper-android<br/>cdylib: libwallpaper_rs.so<br/>без remote"]
    end

    wp_domain --> wp_ui_kit
    wp_domain --> wp_infra_platform
    wp_domain --> wp_engine_wallpaper
    wp_domain --> wp_engine_sense
    wp_domain --> wp_engine_peripherals
    wp_domain --> wp_engine_live
    wp_domain --> wp_engine_remote
    wp_domain --> wp_ui_pages

    aurora_proto --> aurora_p2p
    aurora_proto --> aurora_client_core
    aurora_proto --> aurora_viewer
    aurora_proto --> aurora_host

    aurora_client_core --> aurora_video
    aurora_client_core --> aurora_viewer
    aurora_client_core --> aurora_host

    aurora_video --> aurora_viewer
    aurora_video --> aurora_host

    aurora_p2p --> wp_engine_remote
    aurora_viewer --> wp_engine_remote
    aurora_host --> wp_engine_remote

    wp_ui_kit --> wp_ui_pages
    wp_ui_kit --> wallpaper_app

    wp_engine_remote -.->|"feature: remote"| wp_ui_pages

    wp_infra_platform --> wallpaper_app
    wp_engine_wallpaper --> wallpaper_app
    wp_engine_sense --> wallpaper_app
    wp_engine_peripherals --> wallpaper_app
    wp_engine_live --> wallpaper_app
    wp_engine_remote --> wallpaper_app
    wp_ui_pages --> wallpaper_app

    wallpaper_app -->|"sense/peripherals/live"| wallpaper_android
```

| Слой / Crate | Изолированные тяжёлые зависимости / граница | Выигрыш в сборке и поддержке |
| --- | --- | --- |
| **Тонкий L0**: `wp-domain`, `wp-ui-kit`, `aurora-proto`, `aurora-client-core` | Ноль тяжёлых OS/сетевых зависимостей | `.rmeta` за 1–2 с; разрыв обратных зависимостей config → service / Android JNI |
| **Параллельный L1**: `wp-infra-platform` | `windows` / `gtk` / `objc` / трей / горячие клавиши | Платформенные зависимости в одном crate |
| `wp-engine-wallpaper` | `ureq` / `image` / статичные и живые обои | Независимая инкрементальная сборка обоев |
| `wp-engine-sense` | `tract-onnx` / `ort` DirectML / `nokhwa` | Тяжёлый ML-стек изолирован за feature `sense` |
| `wp-engine-peripherals` | Aura COM / ATK / EM915 HID / медиа | Периферия и медиа за feature `peripherals` |
| `wp-engine-live` | `wry` / `tao` WebView2 | WebView2 изолирован за feature `live` |
| Подстек Aurora: `aurora-p2p`, `aurora-video`, `aurora-viewer`, `aurora-host`, `wp-engine-remote` | `quinn` / `wgpu` / `mozjpeg` / `xcap` / `enigo` | Все 7 crate удалённого рабочего стола (вкл. L0) отключаются через `remote` |
| `wp-ui-pages` | Зависит только от `wp-domain`, `wp-ui-kit`, опц. `wp-engine-remote` и `eframe`/`egui` | Чистый слой страниц `egui`, отделён от 5 остальных движков |
| **Оболочки по целям**: `wallpaper-app` / `wallpaper-android` | Чистый десктоп `bin` (без `cdylib`) / отдельный `cdylib` (`libwallpaper_rs.so`) | Десктоп: `sense`/`peripherals`/`live`/`remote`; Android: без `remote` |

**Инкрементальные и кроссплатформенные выгоды:**
- Правки UI/страниц не пересобирают движки.
- `--no-default-features` пропускает ONNX, WebView2, HID и стек `remote`.
- Десктопная сборка по умолчанию (`default-members`) пропускает Android `cdylib`.
- Сборка Android APK полностью пропускает стек `remote`.

---

## Интерфейс (GUI)

Двухуровневая боковая панель (Обои/Музыка/Видео/Оборудование/Лицо + Общие настройки/О программе); при ширине `< 900pt` переключается в нижнюю панель.

| Библиотека | Слайд-шоу |
| --- | --- |
| ![Библиотека](assets/screenshot-library.png) | ![Слайд-шоу](assets/screenshot-slideshow.png) |

| Музыка | Видео |
| --- | --- |
| ![Музыка](assets/screenshot-music.png) | ![Видео](assets/screenshot-video.png) |

| Сенсинг | Подсветка Aura Sync |
| --- | --- |
| ![Сенсинг](assets/screenshot-sense.png) | ![Подсветка](assets/screenshot-lighting.png) |

| Общие настройки | Настройки обоев |
| --- | --- |
| ![Настройки](assets/screenshot-settings.png) | ![Настройки обоев](assets/screenshot-settings-wallpaper.png) |

---

## Поддерживаемые платформы

| Платформа | Статус | Реализация |
| --- | --- | --- |
| Windows x64 | ✅ Проверено | `SystemParametersInfoW` + реестр; окно-хост + `mpv` по требованию |
| macOS (Universal) | ✅ Код и CI | `osascript`; `kCGDesktopWindowLevel` + системный `mpv` |
| Linux / Ubuntu (x64) | ✅ Код и CI | `gsettings` / `feh`; X11 + `mpv` (без Wayland) |
| Android | ✅ Проверено | `WallpaperManager` + `VideoWallpaperService` + `BootReceiver` |
| iOS / iPadOS | 🧩 Неподписанный IPA | `WallpaperStudio-unsigned.ipa` (нужна подпись) |

> Однофайловый exe для Windows не включает mpv, WebView2, ONNX Runtime, DirectML и VC++. См. `THIRD-PARTY-NOTICES.md`.

---

## Сборка

Требуется Rust **1.85+** (`edition = "2021"`).

```bash
cargo build --release                        # Полная сборка
cargo build --release --no-default-features  # Минимальная сборка
```

Android: [MOBILE.md](MOBILE.md), iOS: [ios/README.md](ios/README.md) и [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md).

---

## Готовые сборки / Кроссплатформенные артефакты

[Последний Release](https://github.com/shuying-code/wallpaper-rs/releases/latest): Windows (`.zip`/`.exe`/`setup.exe`/модели/DirectML), macOS (`.tar.gz`/`.dmg`), Linux (`.tar.gz`/`.deb`/`.AppImage`), Android `.apk`, iOS неподписанный IPA.

Единый workflow: [`.github/workflows/release.yml`](.github/workflows/release.yml) (`Release Build`).

```bash
docker pull ghcr.io/shuying-code/wallpaper-rs:latest
docker run --rm ghcr.io/shuying-code/wallpaper-rs:latest --selftest
```

---

## Использование

1. Онлайн-библиотека: поиск, загрузка оригиналов/MP4, применение.
2. Локальная библиотека: выберите папку и кликните по миниатюре.
3. Слайд-шоу: поддерживает видео. Клавиши `←`/`→`, `Ctrl+Alt+W`, выход из ТВ `Esc`/`Ctrl+Q`. См. [docs/用户操作手册.en.md](docs/用户操作手册.en.md).

---

## Конфигурация

Переменные: `WALLPAPER_MPV`, `WALLPAPER_MPV_LOG` / `WP_MPV_LOG`, `ORT_DYLIB_PATH`, `WALLPAPER_WEBVIEW_DATA_DIR`, `WALLPAPER_UI_STYLE`, `WALLPAPER_REPORT_TOKEN`, `WALLPAPER_REPORT_NO_SUBMIT`, `WALLPAPER_RS_AUTOSTART`, `WP_SHOT_*`, `WP_FACE_TEST_IMAGE`.

---

## Рабочие и служебные каталоги

| Платформа | Путь к конфигурации |
| --- | --- |
| Windows | `%APPDATA%\wallpaper-rs\config.json` |
| macOS | `~/Library/Application Support/wallpaper-rs/config.json` |
| Linux | `$XDG_CONFIG_HOME/wallpaper-rs/config.json` |

Дополнительно на Windows: `%LOCALAPPDATA%\wallpaper-rs\mpv-runtime\<версия>`, `runtimes\onnxruntime-directml\1.22.0-dml1.15.4`, `webview2`, `%APPDATA%\wallpaper-rs\faces\`, `armoury\keyboard\*.json`, `live_posters\`, `lock_posters\`, `logs\report.log`.

---

## Обзор API (CLI и источники данных)

CLI: `--selftest`, `--version`/`-V`, `--getwp`, `--managers`, `--apply <PATH>`, `--shots <DIR>`.
Источники: Bing 4K, Netbian, MoeWalls, MotionBGs, Migu/QQMP3/Gequbao, ТВ-каталог (64 канала, 51 бесплатный), Aura COM / Fan Xpert, ATK YOGO75 PRO HID, Dareu EM915 HID.

---

## Структура проекта

```text
wallpaper-rs/
├─ Cargo.toml                     # 17-crate Workspace (default-members: crates/wallpaper-app)
├─ README.md                      # + 9 переводов README
├─ crates/                        # wp-domain / wp-ui-kit / aurora-proto / aurora-client-core / wp-infra-platform / wp-engine-wallpaper / wp-engine-sense / wp-engine-peripherals / wp-engine-live / aurora-p2p / aurora-video / aurora-viewer / aurora-host / wp-engine-remote / wp-ui-pages / wallpaper-app / wallpaper-android
├─ ios/  packaging/  assets/  tests/  docs/
├─ Dockerfile  .github/workflows/release.yml
└─ CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md / MOBILE.md / LICENSE
```

---

## Проверка

- `wallpaper-rs --selftest` проверяет конфигурацию и декодер изображений (код выхода `0`).
- Docker-образ по умолчанию запускает `--selftest`.
- `--shots ./shots` проверяет адаптивность для разных экранов.

---

## FAQ

- **Нет `mpv` или `onnxruntime.dll`?** Windows загрузит их автоматически при первом использовании (при сбое GPU используется CPU).
- **Нет веб-камеры?** Распознавание не запускается, блокировки по простою нет.
- **Как полностью выйти?** Правый клик по значку в трее → Выход.

---

## Обратная связь (Issues)

<https://github.com/shuying-code/wallpaper-rs/issues/new/choose> (см. [docs/FEEDBACK.md](docs/FEEDBACK.md)).

---

## Сводка обновлений

- **17-crate параллельный Cargo Workspace** с интеграцией 7 crate Aurora (`aurora-proto`, `aurora-p2p`, `aurora-client-core`, `aurora-video`, `aurora-viewer`, `aurora-host`, `wp-engine-remote`) и опциональными features `sense`, `peripherals`, `live`, `remote`.
- **Единый workflow** [`.github/workflows/release.yml`](.github/workflows/release.yml) (`Release Build`) и `SHA256SUMS.txt`.
- **Китайские комментарии** в исходном коде Rust и тема Aurora Glass v3. См. [CHANGELOG.md](CHANGELOG.md).

---

## Документация

| Файл | Описание |
| --- | --- |
| [docs/用户操作手册.md](docs/用户操作手册.md) | Руководство (ZH) |
| [docs/用户操作手册.en.md](docs/用户操作手册.en.md) | Руководство (EN) |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | Обратная связь |
| [docs/README.md](docs/README.md) | Индекс |
| [MOBILE.md](MOBILE.md) | Сборка Android |
| [ios/README.md](ios/README.md) | Проект iOS |
| [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) | Sideload на Windows |
| [CHANGELOG.md](CHANGELOG.md) | История изменений |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Участие |
| [SECURITY.md](SECURITY.md) | Безопасность |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | Кодекс поведения |

---

## Лицензия

[MIT](LICENSE) © shuying-code
