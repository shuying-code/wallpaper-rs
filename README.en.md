<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="wallpaper-rs" src="assets/banner-dark.svg" width="100%" />
  </picture>
</div>
# wallpaper-rs

<p align="center">🌐 <b>语言 / Language</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

A **cross-platform desktop wallpaper and multi-domain workbench app** built with **Rust + egui/eframe** (Windows / macOS / Linux / Android). One UI handles **fixed wallpapers**, **timed slideshows**, **live video wallpapers**, **local & online music libraries**, **local video & CCTV/satellite live TV**, **peripheral lighting/HID control**, and **local face-recognition presence sensing**. It opens on the **Online library** by default; **no login, no subscription, no telemetry.** Live TV streams from official pages and may require an official account login.

<p>
  <a href="https://github.com/shuying-code/wallpaper-rs/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/shuying-code/wallpaper-rs/actions/workflows/ci.yml/badge.svg"></a>
  <img alt="Release Build" src="https://github.com/shuying-code/wallpaper-rs/actions/workflows/release.yml/badge.svg">
  <img alt="Rust" src="https://img.shields.io/badge/rust-1.85%2B-orange">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux%20%7C%20Android%20%7C%20iOS-2f6fed">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green">
  <img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/wallpaper-rs?display_name=tag">
  <img alt="Downloads" src="https://img.shields.io/github/downloads/shuying-code/wallpaper-rs/total?color=green">
</p>

<p align="center">
  <img src="assets/screenshot-online.png" width="100%" alt="Online library">
</p>

<p align="center">
  <img src="assets/screenshot-library.png" width="49%" alt="Library">
  <img src="assets/screenshot-slideshow.png" width="49%" alt="Slideshow · live wallpaper">
</p>

---

## Why Choose wallpaper-rs

- **Lightweight native UI, zero Electron**: Drawn with Rust + egui/eframe and embedded CJK fonts; Windows live TV calls the system WebView2 Runtime and mpv only on demand.
- **5-section unified workbench**: Wallpaper, Music, Video, Hardware, and Face Sensing in one responsive app (two-level sidebar on desktop, bottom bar on narrow/mobile screens).
- **Local-first & privacy-first**: No accounts, subscriptions, or telemetry. Face embeddings stay on-device; without a camera, sensing never runs and never falls back to idle locking; the crash watchdog ships with no built-in token.
- **17-crate parallel Cargo workspace**: Clean domain separation across 17 crates — thin foundation (`wp-domain`, `wp-ui-kit`, `aurora-proto`, `aurora-client-core`), platform & engine crates (`wp-infra-platform`, `wp-engine-wallpaper`, `wp-engine-sense`, `wp-engine-peripherals`, `wp-engine-live`), the 7 integrated Aurora remote-desktop crates (including `aurora-p2p`, `aurora-video`, `aurora-viewer`, `aurora-host`, `wp-engine-remote`), plus `wp-ui-pages`, `wallpaper-app`, and `wallpaper-android` — with optional Cargo features (`sense`, `peripherals`, `live`, `remote`).

---

## Features

- **Aurora Glass v3 theme**: Dark “Deep Space Cockpit” and light “Moon Mist Glass” themes with optional skin, glass intensity, reduced motion, and Windows 11 22H2+ Mica material.
- **Online wallpaper library (default home)**: Aggregates **Bing Daily 4K** (`bing.ioliu.cn`), **Netbian** (`pic.netbian.com`), **MoeWalls** (`moewalls.com`), and **MotionBGs** (`motionbgs.com`) into Static / Live tabs with unified keyword search, pagination, favorites, thumbnail cache cleanup, original download, lock-screen apply, MP4 download, and live wallpaper apply.
- **Live wallpaper (Windows / macOS / Linux-X11 / Android)**: Self-hosted window behind desktop icons (`WorkerW`/`Progman`, `kCGDesktopWindowLevel`, `_NET_WM_WINDOW_TYPE_DESKTOP`) driven by `mpv` (`--wid`), or Android `VideoWallpaperService` + OpenGL aspect-fit. Handles sleep/wake rebuilds and seamless first-frame poster caching. **mpv is not bundled**: Windows speed-tests mirrors and downloads it on demand to `%LOCALAPPDATA%\wallpaper-rs\mpv-runtime\<version>`; macOS/Linux require system mpv.
- **Local library & slideshow**: Folder-grouped albums with paged lazy loading (48 per page), search, display modes (Fill/Fit/Stretch/Center/Tile), mixed image/video slideshows, and instant start on launch.
- **Music player & online Music Library**: Local folder player (up to 4,000 tracks) plus an independent online Music Library aggregating **Migu Music** (`music.migu.cn`), **QQMP3/Mitu** (`qqmp3.vip`), and **Gequbao** (`gequbao.com`) with its own mpv instance.
- **Local video player & TV live (Windows)**: Independent video library with fullscreen playback. TV live includes a 64-channel directory (51 free channels), hidden WebView2 official-page auth, clear-stream mpv handoff or official player fallback, floating channel/EPG overlay, and `Esc`/`Ctrl+Q` exit. No content sources, membership bypass, or DRM circumvention.
- **Hardware control (Windows)**: Read/control ASUS **Aura COM** (`AsRogAuraService.ServiceMediator.1`, per-device LED toggle), read-only **Fan Xpert** (with optional UAC admin relaunch), **ATK YOGO75 PRO** HID (`373B:119B`, with automatic JSON backup before write), and **Dareu EM915** mouse HID (`260D:1010`). Unverified reset/flash/macro commands are intentionally excluded.
- **Presence sensing (local face recognition)**: Embedded **YuNet** detector + dual **SFace 128-D** & **ArcFace 512-D** embeddings downloaded in the background with mirror speed tests and SHA-256 checks. Prefers **ONNX Runtime DirectML** on Windows DX12 GPUs (falls back to pure-Rust `tract-onnx` CPU). 5-pose enrollment, multi-frame robust fusion (SFace default 45%, ArcFace 36%), timed re-checks, stranger patrol, optional app-lock auto-unlock vs. system Win+L, and master kill switch. Embeddings remain strictly local under `%APPDATA%\wallpaper-rs\faces\`.
- **Desktop integration & watchdog**: Autostart (`Run` / `LaunchAgent` / XDG `.desktop` / Android `BootReceiver`), close-to-tray (Win11 `IsPromoted` pin attempt), global hotkey `Ctrl+Alt+W`, `←`/`→` navigation, Bing daily wallpaper (`cn.bing.com`), Windows `PersonalizationCSP` lock screen (with video poster frame), and crash watchdog (writes `report.log` and opens a pre-filled GitHub Issue; silent API submit only if `WALLPAPER_REPORT_TOKEN` is set).

---

## Tech Stack & Architecture

| Layer | Technology |
| --- | --- |
| GUI | `eframe 0.29` / `egui 0.29` (`glow`, embedded CJK fonts, Aurora Glass v3) |
| Imaging | `image 0.25`, `zune-jpeg`, `moxcms` (`opt-level = 3` in release) |
| ML / Sensing | Embedded YuNet + on-demand SFace/ArcFace; `ort 2.0.0-rc.10` (DirectML) + `tract-onnx 0.23` CPU |
| Camera / Media / Live | `nokhwa 0.10`, external `mpv` (JSON IPC / `--wid`), Windows `wry 0.57.3` + `tao 0.37.3` (WebView2) |
| Net / Serialization | `ureq 2`, `serde` / `serde_json`, `sha2 0.10`, `url 2`, `semver 1` |
| OS / Mobile | `tray-icon 0.26`, `global-hotkey 0.6`, `rfd 0.14`, `windows 0.62`, `objc 0.2`, `gtk 0.18`, `winit 0.30`, `jni 0.22` |

```mermaid
flowchart TB
    subgraph L0["L0 Foundation (Thin, Fast .rmeta)"]
        DOM["wp-domain"]
        KIT["wp-ui-kit"]
        APROTO["aurora-proto"]
        ACCORE["aurora-client-core"]
        KIT --> DOM
    end

    subgraph L1["L1 Platform & Parallel Engines"]
        INF["wp-infra-platform"]
        EW["wp-engine-wallpaper"]
        ES["wp-engine-sense (opt)"]
        EP["wp-engine-peripherals (opt)"]
        EL["wp-engine-live (opt)"]
        subgraph Aurora["Aurora Remote-Desktop Stack (feature: remote)"]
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

    subgraph L2["L2 UI Pages & Target Shells"]
        PAGES["wp-ui-pages (egui pages)"]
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
        AND -.->|"live (no remote)"| EL
    end
```

### Why Split by Crate — Cargo Workspace Multi-Crate Parallelism

**Why Cargo Workspace multi-crate parallelism (most common, highest ROI):** Cargo's unit of parallelism and incremental caching is the **Crate**, not individual `.rs` files. Inside a single crate, type-checking, borrow-checking, and proc-macro expansion execute single-threaded, and changing one line invalidates the entire crate. With a wide, flat DAG Workspace, as soon as a thin foundation crate emits `.rmeta` (without waiting for LLVM codegen), Cargo compiles all independent downstream crates in parallel across every CPU core. Paired with `default-members`, `[target.'cfg(...)'.dependencies]`, optional features, and tiered profiles (`[profile.dev]` with `debug = "line-tables-only"` plus pre-optimized hot deps, `[profile.release-fast]`, and `[profile.release]` with `lto = "thin"` / thin LTO), both iterative and full builds stay fast.

**Why `wallpaper-rs` is split into these exact 17 crates:** It eliminates the legacy ~1.98 MB monolith (`application.rs` ~700 KB mixing 5 heavy domains) and avoids double-linking the Android `cdylib` on every desktop `bin` build.

```mermaid
flowchart BT
    subgraph L0["L0: Thin Foundation (1–2s .rmeta)"]
        wp_domain["wp-domain<br/>domain models"]
        wp_ui_kit["wp-ui-kit<br/>theme widgets"]
        aurora_proto["aurora-proto<br/>protocol"]
        aurora_client_core["aurora-client-core<br/>client core"]
    end

    subgraph L1["L1: Multi-Core Parallel Engines (isolated heavy deps)"]
        wp_infra_platform["wp-infra-platform<br/>windows / gtk / objc"]
        wp_engine_wallpaper["wp-engine-wallpaper<br/>ureq / image"]
        wp_engine_sense["wp-engine-sense<br/>tract-onnx / ort / nokhwa<br/>opt: sense"]
        wp_engine_peripherals["wp-engine-peripherals<br/>Aura / ATK / EM915 HID<br/>opt: peripherals"]
        wp_engine_live["wp-engine-live<br/>wry / tao WebView2<br/>opt: live"]

        subgraph L1R["L1R: Aurora Remote-Desktop Stack (opt feature: remote)"]
            aurora_p2p["aurora-p2p<br/>quinn"]
            aurora_video["aurora-video<br/>wgpu / mozjpeg"]
            aurora_viewer["aurora-viewer<br/>remote viewer"]
            aurora_host["aurora-host<br/>xcap / enigo"]
            wp_engine_remote["wp-engine-remote<br/>remote engine facade"]
        end
    end

    subgraph L2["L2: Pure UI Pages & Per-Target Shells"]
        wp_ui_pages["wp-ui-pages<br/>pure egui pages"]
        wallpaper_app["wallpaper-app<br/>bin: wallpaper-rs<br/>default-members / no cdylib"]
        wallpaper_android["wallpaper-android<br/>cdylib: libwallpaper_rs.so<br/>skips remote"]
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

| Layer / Crates | Isolated Heavy Deps or Decoupling Boundary | Build & Maintenance Benefit |
| --- | --- | --- |
| **Thin L0 Foundation**: `wp-domain`, `wp-ui-kit`, `aurora-proto`, `aurora-client-core` | Zero heavy OS/network deps (models, widgets, protocol, client core) | Emits `.rmeta` in 1–2s; breaks config → service and Android JNI reverse deps |
| **Parallel L1**: `wp-infra-platform` | `windows` / `gtk` / `objc` / tray / global hotkey / power / material | Platform-specific deps stay confined to one crate |
| `wp-engine-wallpaper` | `ureq` / `image` / static & live wallpaper host, albums, thumbs | Core wallpaper engine rebuilds independently |
| `wp-engine-sense` | `tract-onnx` / `ort` DirectML / `nokhwa` camera inference | Isolates the heaviest ML stack behind `sense` feature |
| `wp-engine-peripherals` | Aura COM / ATK & EM915 HID / local & online media | Isolates device/media logic behind `peripherals` feature |
| `wp-engine-live` | `wry` / `tao` WebView2 auth host & live TV catalog | Isolates WebView2 behind `live` feature |
| Aurora remote-desktop sub-stack: `aurora-p2p`, `aurora-video`, `aurora-viewer`, `aurora-host`, `wp-engine-remote` | `quinn` / `wgpu` / `mozjpeg` / `xcap` / `enigo` | All 7 Aurora crates (incl. L0 proto/core) compile cleanly and toggle via `remote` |
| `wp-ui-pages` | Depends only on `wp-domain`, `wp-ui-kit`, optional `wp-engine-remote`, and `eframe`/`egui` | Pure `egui` pages, decoupled from the 5 non-remote backend engines |
| **Per-Target Shells**: `wallpaper-app` | Pure desktop `bin` (`wallpaper-rs`, lib: `wallpaper_app`), no `cdylib` | Optional features: `sense` / `peripherals` / `live` / `remote` (all enabled by default) |
| `wallpaper-android` | Standalone `cdylib` exporting `libwallpaper_rs.so` + JNI bridge | Enables `sense` / `peripherals` / `live`; skips `remote` |

**Incremental & cross-target build wins:**
- Editing UI/pages (`wp-ui-pages`) skips recompiling the backend engine crates.
- `--no-default-features` skips ONNX, WebView2, HID, and the `remote` desktop stack.
- Default desktop builds (`default-members = ["crates/wallpaper-app"]`) skip the Android `cdylib`.
- Android APK builds skip the `remote` desktop stack entirely.

---

## GUI Overview

Desktop uses a two-level left sidebar across **Wallpaper**, **Music**, **Video**, **Hardware**, and **Face Sensing**, plus pinned **General Settings** and **About** (each section has its own independent settings page). Windows narrower than `900pt` collapse into a bottom bar with wrapping sub-tabs.

| Library | Slideshow |
| --- | --- |
| ![Library](assets/screenshot-library.png) | ![Slideshow](assets/screenshot-slideshow.png) |

| Music player | Video player |
| --- | --- |
| ![Music](assets/screenshot-music.png) | ![Video](assets/screenshot-video.png) |

| Face sensing | Lighting & Aura Sync |
| --- | --- |
| ![Face sensing](assets/screenshot-sense.png) | ![Lighting](assets/screenshot-lighting.png) |

| General settings | Wallpaper settings |
| --- | --- |
| ![Settings](assets/screenshot-settings.png) | ![Wallpaper settings](assets/screenshot-settings-wallpaper.png) |

| Mobile library | Mobile music |
| --- | --- |
| ![Mobile library](assets/screenshot-mobile-library.png) | ![Mobile music](assets/screenshot-mobile-music.png) |

---

## Supported Platforms

| Platform | Status | Implementation |
| --- | --- | --- |
| Windows x64 | ✅ Built & verified | `SystemParametersInfoW` + registry; live wallpaper via desktop host + on-demand `mpv` |
| macOS (Universal) | ✅ Source & CI | `osascript` (System Events); live wallpaper via `kCGDesktopWindowLevel` + system `mpv` |
| Linux / Ubuntu (x64) | ✅ Source & CI | GNOME `gsettings` / `feh`; live wallpaper via X11 desktop window + `mpv` (Wayland unsupported) |
| Android | ✅ Verified on device | `WallpaperManager` + `VideoWallpaperService` (OpenGL aspect-fit) + `BootReceiver` |
| iOS / iPadOS | 🧩 Unsigned IPA | CI builds `WallpaperStudio-unsigned.ipa`; export to Photos to apply manually |

> Windows requires **Windows 10+** (1803+ recommended for `tar.exe`). The **single-file exe** does not embed mpv, WebView2, ONNX Runtime, DirectML, or the VC++ runtime; the portable ZIP and installer include `vcruntime140*.dll`. See `THIRD-PARTY-NOTICES.md` bundled with releases.

---

## Build

Requires Rust **1.85+** (`edition = "2021"`).

```bash
cargo build --release                        # Full build (default features: sense, peripherals, live, remote)
cargo build --release --no-default-features  # Minimal wallpaper-only build
```

Linux requires `libxkbcommon-dev libgtk-3-dev libgl1-mesa-dev libayatana-appindicator3-dev libx11-dev libxi-dev libxrandr-dev libxcursor-dev libxinerama-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev`. For Android see [MOBILE.md](MOBILE.md); for iOS see [ios/README.md](ios/README.md) and [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md).

---

## Prebuilt / Cross-Platform Artifacts

Download from the [latest Release](https://github.com/shuying-code/wallpaper-rs/releases/latest):

| Platform | Portable | Installer / Packs |
| --- | --- | --- |
| Windows (x64) | [.zip](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-windows-x64.zip) · [single-file exe](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-windows-x64.exe) | [setup.exe](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-windows-x64-setup.exe) · [face model pack](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-face-model-pack.zip) · [DirectML runtime](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-directml-runtime.zip) |
| macOS (Universal) | [.tar.gz](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-macos-universal.tar.gz) | [.dmg](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-macos-universal.dmg) |
| Linux (x64) | [.tar.gz](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-linux-x64.tar.gz) | [.deb](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-linux-x64.deb) · [.AppImage](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-linux-x64.AppImage) |
| Android | — | [.apk](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-android-universal.apk) |
| iOS | — | `WallpaperStudio-unsigned.ipa` (requires signing/sideloading) |

Unified workflow: [`.github/workflows/release.yml`](.github/workflows/release.yml) (`Release Build`), triggered manually or on `vXX.XX.XX` tags, generates `SHA256SUMS.txt` and pushes to GHCR:

```bash
docker pull ghcr.io/shuying-code/wallpaper-rs:latest
docker run --rm ghcr.io/shuying-code/wallpaper-rs:latest --selftest
```

---

## Usage

1. Opens directly to **Online library** — search Static or Live tabs, download originals/MP4s, or apply to desktop/lock screen/live wallpaper.
2. In **Local library**, choose a folder (grouped into albums); click any thumbnail to apply.
3. In **Slideshow**, pick interval and order (auto-starts on launch in slideshow mode and supports mixed videos).
4. Shortcuts: `←`/`→` prev/next; `Ctrl+Alt+W` global toggle; `Esc`/`Ctrl+Q` exits live TV. See [docs/用户操作手册.en.md](docs/用户操作手册.en.md).

---

## Configuration

| Env Var | Purpose |
| --- | --- |
| `WALLPAPER_MPV` / `WALLPAPER_MPV_LOG` / `WP_MPV_LOG` | Custom `mpv` path and debug log file |
| `ORT_DYLIB_PATH` | Existing `onnxruntime.dll` path for DirectML GPU inference |
| `WALLPAPER_WEBVIEW_DATA_DIR` | Custom WebView2 data dir (supports RAM disk) |
| `WALLPAPER_UI_STYLE` | Override UI skin style |
| `WALLPAPER_REPORT_TOKEN` / `WALLPAPER_REPORT_NO_SUBMIT` | Opt-in silent Issue reporting (no built-in token) / disable submit |
| `WALLPAPER_RS_AUTOSTART` | Autostart launch marker |
| `WP_SHOT_DIR` / `WP_SHOT_SIZES` / `WP_SHOT_TABS` / `WP_SHOT_SCROLL_Y` / `WP_SHOT_SETTLE_FRAMES` | Responsive screenshot capture options |
| `WP_FACE_TEST_IMAGE` | Face-recognition test image path |

---

## Workspace & Data Directories

| Platform | Config Path |
| --- | --- |
| Windows | `%APPDATA%\wallpaper-rs\config.json` |
| macOS | `~/Library/Application Support/wallpaper-rs/config.json` |
| Linux | `$XDG_CONFIG_HOME/wallpaper-rs/config.json` (default `~/.config/wallpaper-rs/config.json`) |

Additional Windows runtime paths: `%LOCALAPPDATA%\wallpaper-rs\mpv-runtime\<version>`, `%LOCALAPPDATA%\wallpaper-rs\runtimes\onnxruntime-directml\1.22.0-dml1.15.4`, `%LOCALAPPDATA%\wallpaper-rs\webview2`, `%APPDATA%\wallpaper-rs\faces\`, `%APPDATA%\wallpaper-rs\armoury\keyboard\*.json`, `%APPDATA%\wallpaper-rs\live_posters\`, `lock_posters\`, and `logs\report.log`.

---

## API Overview (CLI Flags & Data Sources)

| Flag | Purpose |
| --- | --- |
| `--selftest` | Config roundtrip + image decoder self-test |
| `--version` / `-V` | Print app version |
| `--getwp` | Print current desktop wallpaper path |
| `--managers` | List conflicting wallpaper managers |
| `--apply <PATH>` | Apply image with `Fill` and read back |
| `--shots <DIR>` | Export multi-size responsive screenshots |

Integrated sources: Bing Daily 4K (`bing.ioliu.cn` / `cn.bing.com`), Netbian (`pic.netbian.com`), MoeWalls (`moewalls.com`), MotionBGs (`motionbgs.com`), Migu/Mitu/Gequbao music libraries, 64-channel CCTV/satellite TV catalog (51 free), ASUS Aura COM / Fan Xpert (read-only), ATK YOGO75 PRO HID (`373B:119B`), Dareu EM915 HID (`260D:1010`).

---

## Project Structure

```text
wallpaper-rs/
├─ Cargo.toml                     # 17-crate workspace (default-members: crates/wallpaper-app)
├─ README.md                      # + 9 translated READMEs
├─ crates/
│  ├─ wp-domain/                  # L0: Config, contracts, domain models, paths, diagnostics
│  ├─ wp-ui-kit/                  # L0: Theme, Aurora Glass widgets, screenshot harness
│  ├─ aurora-proto/               # L0: Aurora remote-desktop protocol definitions
│  ├─ aurora-client-core/         # L0: Aurora remote-desktop client core
│  ├─ wp-infra-platform/          # L1: OS integration (autostart, elevate, hotkey, tray, power, material)
│  ├─ wp-engine-wallpaper/        # L1: Static/live wallpaper, albums, disk scan, thumbs, online providers
│  ├─ wp-engine-sense/            # L1 (feature: sense): YuNet + SFace/ArcFace, camera, ONNX/tract, blur-on-away
│  ├─ wp-engine-peripherals/      # L1 (feature: peripherals): Aura COM, ATK keyboard, EM915 mouse, media, watchdog
│  ├─ wp-engine-live/             # L1 (feature: live): Live TV catalog, EPG, WebView2 auth host, mpv player
│  ├─ aurora-p2p/                 # L1: Aurora P2P transport (quinn)
│  ├─ aurora-video/               # L1: Aurora video codec (mozjpeg)
│  ├─ aurora-viewer/              # L1: Aurora viewer rendering (wgpu)
│  ├─ aurora-host/                # L1: Aurora host capture/input (xcap, enigo)
│  ├─ wp-engine-remote/           # L1 (feature: remote): Remote-desktop engine bridging aurora-*
│  ├─ wp-ui-pages/                # L2: Pure egui pages (wp-domain, wp-ui-kit, optional wp-engine-remote)
│  ├─ wallpaper-app/              # L2: Desktop bin (wallpaper-rs, lib: wallpaper_app), single-instance, CLI
│  └─ wallpaper-android/          # L2: Android cdylib (libwallpaper_rs.so) + JNI bridge (no remote)
├─ ios/                           # XcodeGen project & Windows sideload guide
├─ packaging/                     # windows / macos / linux / android scripts
├─ assets/                        # Screenshots & models
├─ tests/                         # Integration tests
├─ docs/                          # Manuals, feedback guide, index
├─ Dockerfile                     # Container build (runs --selftest)
├─ .github/workflows/release.yml  # Unified Release Build workflow
└─ CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md / MOBILE.md / LICENSE
```

---

## Verification

- `wallpaper-rs --selftest` passes config roundtrip and image decoder checks (exit code `0`).
- Docker image runs `--selftest` headlessly.
- `cargo run --release -- --shots ./shots` verifies responsive layout across phone/tablet/laptop/desktop.
- `.github/workflows/release.yml` builds all desktop/mobile/container targets and emits `SHA256SUMS.txt`.

---

## FAQ

- **Missing `mpv` or `onnxruntime.dll` on Windows?** Both download on demand with mirror speed testing (GPU inference falls back to pure-Rust CPU if unavailable).
- **No webcam attached?** Sensing never runs and never uses keyboard/mouse idle locking.
- **Why do some TV channels ask for login?** Only 51 free channels are shown; streams authenticate on official pages with no DRM/membership bypass.
- **How to truly quit?** Closing hides to tray; right-click the tray icon and click Quit (terminates other running instances too).
- **Does reporting contain a hidden token?** No. It writes `report.log` and opens a pre-filled Issue URL unless `WALLPAPER_REPORT_TOKEN` is explicitly set.

---

## Issues & Feedback

Submit feedback at <https://github.com/shuying-code/wallpaper-rs/issues/new/choose> after reading [docs/FEEDBACK.md](docs/FEEDBACK.md). Bug reports, feature requests, and questions are reviewed roughly weekly.

---

## Changelog Summary

- **17-crate parallel Cargo workspace** integrating the 7 Aurora remote-desktop crates (`aurora-proto`, `aurora-p2p`, `aurora-client-core`, `aurora-video`, `aurora-viewer`, `aurora-host`, `wp-engine-remote`) with optional `sense`, `peripherals`, `live`, and `remote` features (Android omits `remote`).
- **Unified release workflow**: [`.github/workflows/release.yml`](.github/workflows/release.yml) (`Release Build`) with auto-incrementing `vXX.XX.XX` tags, offline model/DirectML packs, Android APK, unsigned iOS IPA, GHCR image, and `SHA256SUMS.txt`.
- **Full Chinese line comments** across Rust sources.
- **Aurora Glass v3 theme & full workbench** across wallpapers, music, live TV, peripherals, and dual-model face sensing.
- Full history: [CHANGELOG.md](CHANGELOG.md).

---

## Documentation

| File | Description |
| --- | --- |
| [docs/用户操作手册.md](docs/用户操作手册.md) | Chinese user manual |
| [docs/用户操作手册.en.md](docs/用户操作手册.en.md) | English user manual |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | Feedback guide |
| [docs/README.md](docs/README.md) | Docs index |
| [MOBILE.md](MOBILE.md) | Android build guide |
| [ios/README.md](ios/README.md) | iOS project guide |
| [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) | Windows iOS sideload guide |
| [CHANGELOG.md](CHANGELOG.md) | Changelog |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Contributing |
| [SECURITY.md](SECURITY.md) | Security policy |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | Code of conduct |

---

## License

[MIT](LICENSE) © shuying-code

---

<div align="center">
  <p>
    <a href="#readme-top">⬆️ Back to Top</a> ·
    <a href="https://github.com/shuying-code/wallpaper-rs/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/wallpaper-rs/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">More by @shuying-code</a>
  </p>
</div>
