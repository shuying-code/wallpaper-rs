<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="wallpaper-rs" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <h1>wallpaper-rs</h1>

  <p><b>Кроссплатформенные обои и мультидоменная рабочая среда · Rust + egui/eframe · Без Electron</b><br />
  Единый нативный интерфейс: статические/живые обои, онлайн-музыка, ТВ-трансляции, управление подсветкой периферии и локальное распознавание лиц.</p>

  <p>🌐 <b>Language</b>: <a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

  <p>
    <a href="https://github.com/shuying-code/wallpaper-rs/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/shuying-code/wallpaper-rs/actions/workflows/ci.yml/badge.svg"></a>
    <a href="https://github.com/shuying-code/wallpaper-rs/actions/workflows/release.yml"><img alt="Release Build" src="https://github.com/shuying-code/wallpaper-rs/actions/workflows/release.yml/badge.svg"></a>
    <a href="https://github.com/shuying-code/wallpaper-rs/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/wallpaper-rs?style=flat-square&display_name=tag&color=2f6fed"></a>
    <a href="https://github.com/shuying-code/wallpaper-rs/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/shuying-code/wallpaper-rs/total?style=flat-square&color=10b981"></a>
    <img alt="Rust" src="https://img.shields.io/badge/Rust-1.85%2B-orange?style=flat-square&logo=rust&logoColor=white">
    <img alt="Platform" src="https://img.shields.io/badge/Platform-Win%20%7C%20macOS%20%7C%20Linux%20%7C%20Android%20%7C%20iOS-2f6fed?style=flat-square">
    <a href="LICENSE"><img alt="License" src="https://img.shields.io/badge/License-MIT-10b981?style=flat-square"></a>
  </p>

  <p>
    <a href="#highlights"><b>Преимущества</b></a> ·
    <a href="#preview"><b>Скриншоты</b></a> ·
    <a href="#architecture"><b>Архитектура</b></a> ·
    <a href="#quick-start"><b>Быстрый старт</b></a> ·
    <a href="#features"><b>Функции</b></a> ·
    <a href="#config"><b>Настройки</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#community"><b>Обратная связь</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/wallpaper-rs/releases/latest">📥 Скачать</a> ·
    <a href="https://github.com/shuying-code/wallpaper-rs/issues/new/choose">🐛 Сообщить об ошибке</a> ·
    <a href="docs/用户操作手册.md">📖 Руководство</a> ·
    <a href="CHANGELOG.md">📜 Изменения</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 Содержание</kbd></summary>
  <ul>
  <li><a href="#highlights">Преимущества</a></li>
  <li><a href="#preview">Скриншоты</a></li>
  <li><a href="#architecture">Архитектура</a></li>
  <li><a href="#quick-start">Быстрый старт</a></li>
  <li><a href="#features">Функции</a></li>
  <li><a href="#config">Настройки</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#community">Обратная связь</a></li>
  <li><a href="#contributors-trends">Участники и динамика</a></li>
  </ul>
</details>

---

> [!TIP]
> **Local-First · Без аккаунта · Без подписок · Без телеметрии**  
> По умолчанию открывается «Онлайн-библиотека обоев». Векторы лиц и миниатюры хранятся строго локально; без камеры блокировка по простою никогда не включается. Встроенный сторож ошибок не содержит токенов отправки. ТВ-трансляции загружаются с официальных страниц и могут требовать входа.

---

<a id="highlights"></a>

## ✨ Ключевые особенности

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>🌌 Интерфейс Aurora Glass v3</h3>
      <p>Тёмная тема «Глубокий космос» и светлая «Лунный туман», поддержка Win11 Mica, настройка качества стекла и уменьшение анимаций. Чистый Rust + <code>egui</code> без Electron.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🖼️ Статические и живые обои</h3>
      <p>Поиск по Bing Daily 4K, Netbian, MoeWalls и MotionBGs сразу. Видеообои воспроизводятся под слоем значков рабочего стола через собственный хост + <code>mpv</code> (Win / macOS / Linux-X11) и <code>VideoWallpaperService</code> на Android.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🎵 Музыка · Видео · 51 ТВ-канал</h3>
      <p>Локальная медиатека и бесплатная онлайн-музыка Migu / Mitu / Gequbao (отдельный экземпляр <code>mpv</code>). На Windows доступно 51 бесплатный ТВ-канал через скрытый WebView2 + нативный <code>mpv</code> с авто-резервом.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🎮 Подсветка и периферия (Windows)</h3>
      <p>ASUS Aura COM и Fan Xpert (только чтение + запуск с UAC). Прямой HID для клавиатуры <b>ATK YOGO75 PRO</b> (8 вкладок + запись макросов) и мыши <b>Dareu EM915</b> (6 уровней DPI / подсветка / опрос / 7 кнопок).</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🧠 Двухмодельное распознавание лиц</h3>
      <p>Встроенный детектор <b>YuNet</b> + загружаемые по запросу <b>SFace 128-d</b> и <b>ArcFace 512-d</b>. На Windows приоритет у ONNX Runtime DirectML GPU с авто-откатом на чистый Rust <code>tract-onnx</code> CPU.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🧱 Параллельный Workspace из 17 крейтов</h3>
      <p>Плоский DAG: базовые, платформенные, обои, сенсинг, периферия, ТВ и 7 крейтов удалённого рабочего стола Aurora. Опциональные feature <code>sense</code> / <code>peripherals</code> / <code>live</code> / <code>remote</code> ускоряют сборку.</p>
    </td>
  </tr>
</table>

---

<a id="preview"></a>

## 🖼️ Обзор интерфейса

<div align="center">
  <img src="assets/screenshot-online.png" width="100%" alt="Онлайн-библиотека обоев — стартовый экран Aurora Glass" />
  <br /><sub><b>Онлайн-библиотека обоев (по умолчанию)</b> · Единый поиск, предпросмотр и применение статических и живых обоев</sub>
</div>

<br />

<table>
  <tr>
    <td width="50%" align="center">
      <img src="assets/screenshot-library.png" width="100%" alt="Локальная библиотека обоев" />
      <br /><sub><b>Локальная библиотека</b> · Альбомы по папкам и ленивая пагинация</sub>
    </td>
    <td width="50%" align="center">
      <img src="assets/screenshot-slideshow.png" width="100%" alt="Слайд-шоу и живые обои" />
      <br /><sub><b>Слайд-шоу · Живые обои</b> · Смешивание видео и кэш постеров без мерцания</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="assets/screenshot-lighting.png" width="100%" alt="Подсветка и Aura Sync" />
      <br /><sub><b>Оборудование</b> · Подсветка &amp; Aura Sync / управление периферией</sub>
    </td>
    <td width="50%" align="center">
      <img src="assets/screenshot-sense.png" width="100%" alt="Локальное распознавание лиц" />
      <br /><sub><b>Умное восприятие</b> · Двухмодельное локальное распознавание и блокировка</sub>
    </td>
  </tr>
</table>

<details>
<summary><b>📸 Показать больше скриншотов (Музыка / Видео / Настройки / Мобильная версия)</b></summary>

<br />

| Музыкальный плеер | Видеоплеер |
| :---: | :---: |
| ![Музыка](assets/screenshot-music.png) | ![Видео](assets/screenshot-video.png) |

| Общие настройки | Настройки обоев |
| :---: | :---: |
| ![Общие настройки](assets/screenshot-settings.png) | ![Настройки обоев](assets/screenshot-settings-wallpaper.png) |

| Моб. библиотека | Моб. музыка | Моб. настройки |
| :---: | :---: | :---: |
| ![Моб. библиотека](assets/screenshot-mobile-library.png) | ![Моб. музыка](assets/screenshot-mobile-music.png) | ![Моб. настройки](assets/screenshot-mobile-settings.png) |

</details>

---

<a id="architecture"></a>

## 🏗️ Архитектура

**Многоуровневая архитектура из 17 крейтов**

```mermaid
flowchart TB
    subgraph L0["L0 Базовый слой (быстрая генерация .rmeta)"]
        DOM["wp-domain"]
        KIT["wp-ui-kit"]
        APROTO["aurora-proto"]
        ACCORE["aurora-client-core"]
        KIT --> DOM
    end

    subgraph L1["L1 Платформы и параллельные движки"]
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

    subgraph L2["L2 Страницы и точки входа"]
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

### Стек технологий

| Слой | Технологии / Примечания |
| --- | --- |
| GUI | `eframe 0.29` / `egui 0.29` (`glow` + встроенные CJK-шрифты, токены Aurora Glass v3) |
| Изображения | `image 0.25` (jpeg/png/webp/bmp/gif/tiff), `zune-jpeg`, `moxcms` (`opt-level = 3` в release) |
| ML / Сенсинг | Встроенный YuNet + SFace / ArcFace; Windows: `ort 2.0.0-rc.10` (DirectML), откат на `tract-onnx 0.23` CPU |
| Камера / Медиа / ТВ | `nokhwa 0.10`, внешний `mpv` (JSON IPC / `--wid`), Windows `wry 0.57.3` + `tao 0.37.3` (WebView2) |
| Сеть / Сериализация | `ureq 2` (TLS + native-certs + cookies), `serde` / `serde_json`, `sha2 0.10`, `url 2`, `semver 1` |
| Интеграция с ОС | `tray-icon 0.26`, `global-hotkey 0.6`, `rfd 0.14`, `windows 0.62` / `winreg 0.52`, `objc 0.2`, `gtk 0.18` |
| Мобильные ОС | `winit 0.30` (`android-native-activity`), `jni 0.22`, `android_logger`, `ios/` (XcodeGen) |

<details>
<summary><b>🧩 Подробнее о разделении на 17 крейтов, графе зависимостей и структуре каталогов</b></summary>

Cargo распараллеливает и кэширует сборку на уровне **крейтов**. Плоский DAG позволяет компилировать независимые движки на всех ядрах сразу после генерации `.rmeta` в тонком слое L0. Профили `dev`, `release-fast` и `release` (`lto = "thin"`) вместе с опциональными feature ускоряют разработку и релизные сборки.

```mermaid
flowchart BT
    subgraph L0["L0: Тонкая база (1–2s .rmeta)"]
        wp_domain["wp-domain"]
        wp_ui_kit["wp-ui-kit"]
        aurora_proto["aurora-proto"]
        aurora_client_core["aurora-client-core"]
    end

    subgraph L1["L1: Параллельные движки (тяжёлые зависимости изолированы)"]
        wp_infra_platform["wp-infra-platform (windows/gtk/objc)"]
        wp_engine_wallpaper["wp-engine-wallpaper (ureq/image)"]
        wp_engine_sense["wp-engine-sense (tract-onnx/ort/nokhwa)"]
        wp_engine_peripherals["wp-engine-peripherals (Aura/ATK/EM915)"]
        wp_engine_live["wp-engine-live (wry/tao WebView2)"]

        subgraph L1R["L1R: Стек Aurora (feature: remote)"]
            aurora_p2p["aurora-p2p (quinn)"]
            aurora_video["aurora-video (wgpu/mozjpeg)"]
            aurora_viewer["aurora-viewer"]
            aurora_host["aurora-host (xcap/enigo)"]
            wp_engine_remote["wp-engine-remote"]
        end
    end

    subgraph L2["L2: UI и оболочки платформ"]
        wp_ui_pages["wp-ui-pages"]
        wallpaper_app["wallpaper-app (bin: wallpaper-rs)"]
        wallpaper_android["wallpaper-android (cdylib: libwallpaper_rs.so)"]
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

| Слой / Крейт | Изолированные зависимости | Выигрыш |
| --- | --- | --- |
| **L0**: `wp-domain`, `wp-ui-kit`, `aurora-proto`, `aurora-client-core` | Без тяжёлых OS/сетевых зависимостей | `.rmeta` за 1–2 с, устранение циклических зависимостей |
| **L1**: `wp-infra-platform` | `windows` / `gtk` / `objc` / трей / горячие клавиши / Mica | Изоляция кода ОС в одном крейте |
| `wp-engine-wallpaper` | `ureq` / `image` / хост обоев, альбомы, миниатюры | Независимая инкрементальная сборка |
| `wp-engine-sense` | `tract-onnx` / `ort` DirectML / `nokhwa` | Самые тяжёлые ML-зависимости (`sense`) |
| `wp-engine-peripherals` | Aura COM / ATK / EM915 HID / музыка и видео | Параллельная компиляция (`peripherals`) |
| `wp-engine-live` | `wry` / `tao` WebView2 | Только для ТВ на Windows (`live`) |
| Aurora: `aurora-p2p`, `aurora-video`, `aurora-viewer`, `aurora-host`, `wp-engine-remote` | `quinn` / `wgpu` / `mozjpeg` / `xcap` / `enigo` | 7 крейтов удалённого стола (`remote`) |
| `wp-ui-pages` | `wp-domain`, `wp-ui-kit`, опционально `wp-engine-remote`, `eframe`/`egui` | Полная отвязка UI от 5 бэкенд-движков |
| `wallpaper-app` | Чистый десктопный `bin` (`wallpaper-rs`) | По умолчанию включены все 4 feature |
| `wallpaper-android` | Отдельный `cdylib` (`libwallpaper_rs.so`) и JNI | Автоматически пропускает `remote` |

#### Структура каталогов

```text
wallpaper-rs/
├─ Cargo.toml                     # Корень Workspace (default-members: crates/wallpaper-app)
├─ Cargo.lock
├─ README.md                      # Китайский README (также en / zh-TW / ja / ko / ru / es / fr / de / pt-BR)
├─ crates/
│  ├─ wp-domain/                  # L0: конфиг, контракты, модели, пути, диагностика
│  ├─ wp-ui-kit/                  # L0: токены темы, виджеты Aurora Glass, скриншоты
│  ├─ aurora-proto/               # L0: протокол удалённого рабочего стола
│  ├─ aurora-client-core/         # L0: ядро клиента удалённого рабочего стола
│  ├─ wp-infra-platform/          # L1: автозапуск, UAC, хоткеи, питание, трей, Mica
│  ├─ wp-engine-wallpaper/        # L1: статические/живые обои, альбомы, онлайн-источники
│  ├─ wp-engine-sense/            # L1: распознавание лиц (feature: sense)
│  ├─ wp-engine-peripherals/      # L1: периферия и медиа (feature: peripherals)
│  ├─ wp-engine-live/             # L1: ТВ-трансляции (feature: live)
│  ├─ aurora-p2p/                 # L1: транспорт P2P (quinn)
│  ├─ aurora-video/               # L1: видеокодек (mozjpeg)
│  ├─ aurora-viewer/              # L1: клиент просмотра (wgpu)
│  ├─ aurora-host/                # L1: хост захвата (xcap / enigo)
│  ├─ wp-engine-remote/           # L1: мост удалённого стола (feature: remote)
│  ├─ wp-ui-pages/                # L2: чистые страницы egui
│  ├─ wallpaper-app/              # L2: точка входа для ПК и CLI-диагностика
│  └─ wallpaper-android/          # L2: Android cdylib & JNI (без remote)
├─ ios/                           # Проект iOS XcodeGen и инструкция sideload
├─ packaging/                     # Скрипты упаковки под ОС
├─ assets/                        # Скриншоты и ресурсы
├─ tests/                         # Интеграционные тесты
├─ docs/                          # Руководства (zh/en) и гайд по обратной связи
├─ Dockerfile                     # Сборка контейнера (--selftest по умолчанию)
├─ .github/workflows/release.yml  # Единый релизный workflow
└─ CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md / MOBILE.md / LICENSE
```

</details>

---

<a id="quick-start"></a>

## 🚀 Быстрый старт

### Готовые сборки (рекомендуется)

Скачайте подходящий файл из [последнего релиза](https://github.com/shuying-code/wallpaper-rs/releases/latest):

| Платформа | Портативная версия | Установщик / доп. пакеты |
| --- | --- | --- |
| Windows (x64) | [.zip](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-windows-x64.zip) · [один exe](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-windows-x64.exe) | [setup.exe](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-windows-x64-setup.exe) · [офлайн-модели лиц](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-face-model-pack.zip) · [DirectML runtime](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-directml-runtime.zip) |
| macOS (Universal, Intel+M) | [.tar.gz](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-macos-universal.tar.gz) | [.dmg](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-macos-universal.dmg) |
| Linux / Ubuntu (x64) | [.tar.gz](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-linux-x64.tar.gz) | [.deb](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-linux-x64.deb) · [.AppImage](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-linux-x64.AppImage) |
| Android | — | [.apk](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-android-universal.apk) (arm64 / armv7 / x86_64) |
| iOS | — | `WallpaperStudio-unsigned.ipa` (неподписанный, требуется sideloading) |

### Сборка из исходников и Docker

Требуется Rust **1.85+**. По умолчанию включены `["sense", "peripherals", "live", "remote"]`.

```bash
# Полная сборка для ПК (target/release/wallpaper-rs[.exe])
cargo build --release

# Минимальная сборка (без сенсинга / периферии / ТВ / удалённого стола)
cargo build --release --no-default-features

# Docker-образ (по умолчанию запускает --selftest)
docker pull ghcr.io/shuying-code/wallpaper-rs:latest
docker run --rm ghcr.io/shuying-code/wallpaper-rs:latest --selftest
```

> Зависимости Linux: `libxkbcommon-dev libgtk-3-dev libgl1-mesa-dev libayatana-appindicator3-dev libx11-dev libxi-dev libxrandr-dev libxcursor-dev libxinerama-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev`.  
> Сборка для мобильных: [MOBILE.md](MOBILE.md), [ios/README.md](ios/README.md), [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md).

### Первые шаги

1. При запуске открывается **Онлайн-библиотека обоев** — переключайтесь между статическими и живыми обоями и ищите по всем сайтам разом.
2. В **Локальной библиотеке** выберите папку (автогруппировка в альбомы) и нажмите на миниатюру для применения.
3. В разделе **Слайд-шоу** задайте интервал и порядок (поддерживаются локальные видео).
4. Клавиши: <kbd>←</kbd> / <kbd>→</kbd> для переключения, <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>W</kbd> для показа/скрытия окна, <kbd>Esc</kbd> / <kbd>Ctrl</kbd>+<kbd>Q</kbd> для выхода из ТВ.

---

<a id="platforms"></a>

## 💻 Поддерживаемые платформы

| Платформа | Статус | Реализация |
| --- | --- | --- |
| Windows x64 | ✅ Проверено | `SystemParametersInfoW` + `Control Panel\Desktop`; **живые**: хост под значками + `mpv` (автозагрузка при отсутствии) |
| macOS (Intel / Apple Silicon) | ✅ Исходники и CI | `osascript` (System Events); **живые**: окно `kCGDesktopWindowLevel` + `mpv` |
| Linux / Ubuntu (x64) | ✅ Исходники и CI | GNOME `gsettings` (откат на `feh`); **живые**: X11 `_NET_WM_WINDOW_TYPE_DESKTOP` + `mpv` (Wayland не поддерживается) |
| Android | ✅ Проверено на устройстве | `WallpaperManager` и `VideoWallpaperService` + OpenGL; восстановление через `BootReceiver` |
| iOS / iPadOS | 🧩 Неподписанный IPA | Сборка CI (нужен sideloading); экспорт в Фото и ручная установка |

> [!NOTE]
> **Совместимость Windows и портативный exe**  
> Требуется **Windows 10** x64 (рекомендуется 1803+). Одиночный `.exe` не включает mpv, WebView2, ONNX Runtime, DirectML и VC++ — недостающий mpv и DirectML скачиваются по запросу (с откатом на CPU). В `.zip` и `setup.exe` включены `vcruntime140*.dll`.

- **Единый workflow релиза**: [`.github/workflows/release.yml`](.github/workflows/release.yml) (`Release Build`) собирает пакеты для всех платформ, образ GHCR и `SHA256SUMS.txt`.

---

<a id="features"></a>

## 📖 Подробные функции

<details>
<summary><b>Раскрыть описание всех 5 доменов (Обои / Музыка / Видео и ТВ / Периферия / Лица)</b></summary>

- **Aurora Glass v3**: тёмная и светлая темы, переключение скина, качества стекла, уменьшения анимаций и Win11 Mica в *Общие настройки → Внешний вид*.
- **Онлайн-библиотека обоев**: агрегирует **Bing Daily 4K** (`bing.ioliu.cn`), **Netbian** (`pic.netbian.com`), **MoeWalls** (`moewalls.com`) и **MotionBGs** (`motionbgs.com`). Единый поиск, избранное, очистка кэша, загрузка MP4 и установка живых обоев.
- **Живые обои**: хост под слоем значков + цикл **mpv** (`--wid`) с сохранением пропорций. Автоматическое восстановление после сна или смены разрешения. На macOS/Linux установите `mpv` вручную.
- **Локальная библиотека и 5 доменов**: складные альбомы по папкам; независимые разделы **Обои / Музыка / Видео / Оборудование / Лица**. При ширине `< 900pt` включается мобильная раскладка.
- **Музыкальный плеер и онлайн-библиотека**: локальная музыка (до 4000 треков) + **Migu / Mitu / Gequbao** (фильтрация VIP/превью). Онлайн использует **отдельный экземпляр mpv**.
- **Видеоплеер и ТВ (Windows)**: полноэкранный локальный видеоплеер. ТВ показывает 51 бесплатный канал через скрытый WebView2 + `mpv`; оверлей с программой передач и качеством скрывается через 5 секунд.
- **Оборудование (Windows)**: ASUS Aura COM (`AsRogAuraService.ServiceMediator.1`) с независимым отключением LED (Group S0). Fan Xpert работает только на чтение + кнопка перезапуска с UAC.
- **Клавиатура ATK (Windows)**: прямое управление **ATK YOGO75 PRO** (`373B:119B`) через HID (8 вкладок, включая запись макросов `0x2D` и авто-бэкапы).
- **Мышь EM915 (Windows)**: **Dareu EM915** (`260D:1010`) — 6 уровней DPI (100–9800), 4 режима подсветки, 125–1000 Гц, маппинг 7 кнопок и 6 профилей.
- **Умное восприятие (локальное распознавание лиц)**: встроенный **YuNet** + **SFace 128-d** и **ArcFace 512-d**. На Windows приоритет **DirectML GPU**, откат на `tract-onnx` CPU. Захват **1280×720 MJPEG**, 5 ракурсов в локальный `gallery.json`. Мультикадровое слияние за **3–4 с** (SFace **45%**, ArcFace **36%**; 5 сбоев подряд — мгновенная блокировка). **Без камеры сенсинг полностью выключен и не заменяется блокировкой по простою.**
- **Прочее**: пагинация по 48 элементов, кэш постеров, режимы `Fill / Fit / Stretch / Center / Tile`, автозапуск, трей, <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>W</kbd>, Bing дня, экран блокировки Windows и сторож ошибок без встроенного токена.

</details>

---

<a id="config"></a>

## ⚙️ Конфигурация и каталоги

<details>
<summary><b>Раскрыть переменные окружения, каталоги данных и CLI-флаги</b></summary>

### Переменные окружения

| Переменная | Описание |
| --- | --- |
| `WALLPAPER_MPV` | Путь к пользовательскому `mpv` |
| `WALLPAPER_MPV_LOG` / `WP_MPV_LOG` | Путь к логу отладки `mpv` |
| `ORT_DYLIB_PATH` | Путь к `onnxruntime.dll` (DirectML GPU) |
| `WALLPAPER_WEBVIEW_DATA_DIR` | Каталог данных WebView2 для ТВ (поддерживает RAM-диск) |
| `WALLPAPER_UI_STYLE` | Переопределение стиля интерфейса |
| `WALLPAPER_REPORT_TOKEN` | Разрешает тихую отправку Issue (по умолчанию токен отсутствует) |
| `WALLPAPER_REPORT_NO_SUBMIT` | Отключить автоотправку отчётов |
| `WALLPAPER_RS_AUTOSTART` | Маркер автозапуска |
| `WP_SHOT_DIR` / `WP_SHOT_SIZES` / `WP_SHOT_TABS` / `WP_SHOT_SCROLL_Y` / `WP_SHOT_SETTLE_FRAMES` | Параметры снятия скриншотов |
| `WP_FACE_TEST_IMAGE` | Тестовое изображение для распознавания лиц |

### Пути конфигурации

| Платформа | Файл конфигурации |
| --- | --- |
| Windows | `%APPDATA%\wallpaper-rs\config.json` |
| macOS | `~/Library/Application Support/wallpaper-rs/config.json` |
| Linux | `$XDG_CONFIG_HOME/wallpaper-rs/config.json` (по умолчанию `~/.config/wallpaper-rs/config.json`) |

Дополнительно (Windows): `mpv-runtime`, `runtimes\onnxruntime-directml\1.22.0-dml1.15.4`, `webview2` в `%LOCALAPPDATA%\wallpaper-rs\`; `faces\gallery.json`, `armoury\keyboard\*.json`, `live_posters\`, `lock_posters\` и `logs\report.log` в `%APPDATA%\wallpaper-rs\`.

### CLI-диагностика (`crates/wallpaper-app/src/main.rs`)

| Флаг | Описание |
| --- | --- |
| `--selftest` | Самопроверка конфига и декодера изображений |
| `--version` / `-V` | Показать версию |
| `--getwp` | Вывести путь к текущим обоям |
| `--managers` | Найти конфликтующие менеджеры обоев |
| `--apply <PATH>` | Применить изображение в режиме `Fill` с проверкой |
| `--shots <DIR>` | Экспорт адаптивных скриншотов в `<DIR>` |

### Проверка

- `wallpaper-rs --selftest` должен вернуть код `0` и строки `[PASS] config serialize + roundtrip` и `[PASS] image decoder available`.
- `cargo run --release -- --shots ./shots` проверяет вёрстку на всех разрешениях.

</details>

---

<a id="faq"></a>

## ❓ Частые вопросы

<details>
<summary><b>Что делать, если в standalone exe на Windows нет <code>mpv</code> или <code>onnxruntime.dll</code>?</b></summary>
Ставить вручную не нужно: mpv и DirectML скачиваются автоматически при первом использовании (при сбое сработает чистый Rust CPU-режим).
</details>

<details>
<summary><b>Сработает ли блокировка, если нет веб-камеры?</b></summary>
Нет. Без камеры умное восприятие не запускается и не переключается на отслеживание клавиатуры/мыши.
</details>

<details>
<summary><b>Почему некоторые ТВ-каналы требуют входа?</b></summary>
Доступны 51 бесплатный канал. Аутентификация идёт на официальных страницах через скрытый WebView2 без обхода DRM и подписок.
</details>

<details>
<summary><b>Как полностью закрыть программу?</b></summary>
Нажмите правой кнопкой мыши по значку в системном трее и выберите пункт выхода из `wallpaper-rs`.
</details>

<details>
<summary><b>Отправляет ли приложение данные скрытно?</b></summary>
Нет. Встроенного токена нет; лог пишется в `report.log`, а Issue открывается для ручного подтверждения. Тихая отправка работает только при явном `WALLPAPER_REPORT_TOKEN`.
</details>

---

<a id="docs"></a>

## 📚 Документация и сводка обновлений

- **17-Crate Cargo Workspace**: интеграция 7 крейтов Aurora за опциональной feature `remote` (пропускается на Android).
- **Единый релизный workflow**: [`.github/workflows/release.yml`](.github/workflows/release.yml) (`Release Build`) генерирует все сборки и `SHA256SUMS.txt`.

<details>
<summary><b>Полный индекс документации</b></summary>

| Файл | Описание |
| --- | --- |
| [docs/用户操作手册.md](docs/用户操作手册.md) | Руководство пользователя (китайский) |
| [docs/用户操作手册.en.md](docs/用户操作手册.en.md) | Руководство пользователя (английский) |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | Гайд по обратной связи |
| [docs/README.md](docs/README.md) | Индекс документации |
| [MOBILE.md](MOBILE.md) | Сборка для Android / мобильных |
| [ios/README.md](ios/README.md) | Проект iOS |
| [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) | Установка iOS IPA с Windows |
| [CHANGELOG.md](CHANGELOG.md) | История изменений |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Руководство для участников |
| [SECURITY.md](SECURITY.md) | Политика безопасности |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | Кодекс поведения |

</details>

---

<a id="community"></a>

## 🤝 Участие и обратная связь

Сообщить о проблеме можно через [GitHub Issues](https://github.com/shuying-code/wallpaper-rs/issues/new/choose) (см. [FEEDBACK.md](docs/FEEDBACK.md)). Лог ошибок хранится в `%APPDATA%\wallpaper-rs\logs\report.log`.

- 🐞 **Баги** · 💡 **Идеи** · ❓ **Вопросы** (разбираются обычно раз в неделю)
- 📜 [Changelog](CHANGELOG.md) · 🤝 [Contributing](CONTRIBUTING.md) · 🔐 [Security](SECURITY.md) · ⚖️ [Code of Conduct](CODE_OF_CONDUCT.md) · 📄 [MIT License](LICENSE)

---

<a id="contributors-trends"></a>

## 👥 Участники и динамика

<a href="https://github.com/shuying-code/wallpaper-rs/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=shuying-code/wallpaper-rs" alt="Contributors" />
</a>

<br /><br />

<details>
  <summary><kbd>📈 Star History</kbd></summary>
  <br />
  <a href="https://star-history.com/#shuying-code/wallpaper-rs&Date">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=shuying-code/wallpaper-rs&type=Date&theme=dark" />
      <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=shuying-code/wallpaper-rs&type=Date" />
      <img alt="Star History Chart" src="https://api.star-history.com/svg?repos=shuying-code/wallpaper-rs&type=Date" width="100%" />
    </picture>
  </a>
</details>

<div align="center">
  <br />
  <p>⭐ Если <b>wallpaper-rs</b> оказался полезен, поставьте Star!</p>
  <p>
    <a href="https://github.com/shuying-code/wallpaper-rs/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/wallpaper-rs/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">Другие проекты (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ Наверх</a>)</p>
