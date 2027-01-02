<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="wallpaper-rs" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <h1>wallpaper-rs</h1>

  <p><b>Cross-Platform Desktop Wallpaper &amp; Multi-Domain Workbench · Rust + egui/eframe · Zero Electron</b><br />
  A single native interface combining static/live wallpapers, online music library, live TV, peripheral RGB lighting drivers, and local face-presence sensing.</p>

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
    <a href="#highlights"><b>Highlights</b></a> ·
    <a href="#preview"><b>Preview</b></a> ·
    <a href="#architecture"><b>Architecture</b></a> ·
    <a href="#quick-start"><b>Quick Start</b></a> ·
    <a href="#features"><b>Features</b></a> ·
    <a href="#config"><b>Config &amp; Paths</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#community"><b>Feedback</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/wallpaper-rs/releases/latest">📥 Download Latest</a> ·
    <a href="https://github.com/shuying-code/wallpaper-rs/issues/new/choose">🐛 Report an Issue</a> ·
    <a href="docs/用户操作手册.en.md">📖 User Manual</a> ·
    <a href="CHANGELOG.md">📜 Changelog</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 Table of Contents</kbd></summary>
  <ul>
  <li><a href="#highlights">Highlights</a></li>
  <li><a href="#preview">Preview</a></li>
  <li><a href="#architecture">Architecture</a></li>
  <li><a href="#quick-start">Quick Start</a></li>
  <li><a href="#features">Features</a></li>
  <li><a href="#config">Config &amp; Paths</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#community">Feedback</a></li>
  <li><a href="#contributors-trends">Contributors & Trends</a></li>
  </ul>
</details>

---

> [!TIP]
> **Local-First · No Account · No Subscription · Zero Telemetry**  
> Opens on the Online Wallpaper Library by default. Face recognition embeddings and thumbnails stay strictly local; without a camera, idle lock is never enabled. The issue watchdog ships with no built-in reporting token. Live TV loads official web pages, which may require an official account sign-in.

---

<a id="highlights"></a>

## ✨ Core Highlights

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>🌌 Aurora Glass v3 Interface</h3>
      <p>Dual themes: dark "Deep-Space Cockpit" and light "Moon-Mist Glass", with Win11 Mica backdrop, adjustable glass quality, and reduced motion. Responsive two-tier floating desktop nav plus bottom tab bar on narrow screens—rendered in pure Rust + <code>egui</code> with zero Electron.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🖼️ Full-Stack Static &amp; Live Wallpapers</h3>
      <p>Aggregates Bing Daily 4K, Netbian, MoeWalls, and MotionBGs with unified cross-site search. Plays looping video wallpapers behind desktop icons via a custom host + <code>mpv</code> (Win / macOS / Linux-X11) and Android <code>VideoWallpaperService</code>.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🎵 Music · Video · 51 Live TV Channels</h3>
      <p>Local audio/video library plus free online music from Migu, Mitu, and Gequbao (via an isolated <code>mpv</code> instance). Windows offers 51 CCTV / provincial satellite TV channels using hidden WebView2 official auth + native <code>mpv</code> playback with automatic fallback.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🎮 Hardware Lighting &amp; Direct Peripherals (Windows)</h3>
      <p>ASUS Aura COM lighting and Fan Xpert (read-only + UAC elevation button); direct private HID control for <b>ATK YOGO75 PRO</b> keyboard (8 tabs + macro flashing) and <b>Dareu EM915</b> mouse (6 DPI stages / lighting / polling rate / 7-key remapping).</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🧠 Local Dual-Model Face Sensing</h3>
      <p>Embedded <b>YuNet</b> detector plus on-demand <b>SFace 128-d</b> &amp; <b>ArcFace 512-d</b> multi-frame fusion. On Windows, prefers ONNX Runtime DirectML GPU and falls back automatically to pure-Rust <code>tract-onnx</code> CPU.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🧱 17-Crate Parallel Workspace</h3>
      <p>Split into a flat DAG across base, platform, wallpaper, sensing, peripherals, live TV, and 7 integrated Aurora remote-desktop crates. Optional <code>sense</code> / <code>peripherals</code> / <code>live</code> / <code>remote</code> features trim heavy dependencies for faster incremental and cross-platform builds.</p>
    </td>
  </tr>
</table>

---

<a id="preview"></a>

## 🖼️ Interface Preview

<div align="center">
  <img src="assets/screenshot-online.png" width="100%" alt="Online Wallpaper Library — Aurora Glass default home" />
  <br /><sub><b>Online Wallpaper Library (Default Home)</b> · Aggregates static and live sources for one-click search, preview, and apply</sub>
</div>

<br />

<table>
  <tr>
    <td width="50%" align="center">
      <img src="assets/screenshot-library.png" width="100%" alt="Local Wallpaper Library" />
      <br /><sub><b>Local Wallpaper Library</b> · Folder-grouped albums with paginated lazy loading</sub>
    </td>
    <td width="50%" align="center">
      <img src="assets/screenshot-slideshow.png" width="100%" alt="Slideshow and Live Wallpaper" />
      <br /><sub><b>Slideshow · Live Wallpaper</b> · Mixes videos with cached posters to prevent flicker</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="assets/screenshot-lighting.png" width="100%" alt="Lighting and Aura Sync" />
      <br /><sub><b>Hardware Domain</b> · Lighting &amp; Aura Sync / peripheral driver control</sub>
    </td>
    <td width="50%" align="center">
      <img src="assets/screenshot-sense.png" width="100%" alt="Local Face Smart Sensing" />
      <br /><sub><b>Smart Sensing</b> · Dual-model local face recognition and lock policies</sub>
    </td>
  </tr>
</table>

<details>
<summary><b>📸 Expand more screenshots (Music / Video / Settings / Mobile)</b></summary>

<br />

| Music Player | Video Player |
| :---: | :---: |
| ![Music](assets/screenshot-music.png) | ![Video](assets/screenshot-video.png) |

| General Settings | Wallpaper Settings (Dedicated Page) |
| :---: | :---: |
| ![General Settings](assets/screenshot-settings.png) | ![Wallpaper Settings](assets/screenshot-settings-wallpaper.png) |

| Mobile · Library | Mobile · Music | Mobile · Settings |
| :---: | :---: | :---: |
| ![Mobile Library](assets/screenshot-mobile-library.png) | ![Mobile Music](assets/screenshot-mobile-music.png) | ![Mobile Settings](assets/screenshot-mobile-settings.png) |

</details>

---

<a id="architecture"></a>

## 🏗️ Architecture Design

**17-Crate Parallel Workspace Layered Architecture**

```mermaid
flowchart TB
    subgraph L0["L0 Foundation (fast .rmeta output)"]
        DOM["wp-domain"]
        KIT["wp-ui-kit"]
        APROTO["aurora-proto"]
        ACCORE["aurora-client-core"]
        KIT --> DOM
    end

    subgraph L1["L1 Platform Adapters & Parallel Domain Engines"]
        INF["wp-infra-platform"]
        EW["wp-engine-wallpaper"]
        ES["wp-engine-sense (opt)"]
        EP["wp-engine-peripherals (opt)"]
        EL["wp-engine-live (opt)"]
        subgraph Aurora["Aurora Remote Desktop Sub-Stack (feature: remote)"]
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

    subgraph L2["L2 Pages & Multi-Platform Entrypoints"]
        PAGES["wp-ui-pages (pure egui pages)"]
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

### Tech Stack Overview

| Layer | Technology / Notes |
| --- | --- |
| GUI Framework | `eframe 0.29` / `egui 0.29` (`glow` + embedded CJK fonts, Aurora Glass v3 design tokens) |
| Image Processing | `image 0.25` (jpeg/png/webp/bmp/gif/tiff), `zune-jpeg`, `moxcms` (hot crates pinned to `opt-level = 3` in release) |
| Inference / Sensing | Embedded YuNet + on-demand SFace / ArcFace; Windows prefers `ort 2.0.0-rc.10` (ONNX Runtime DirectML), fallback pure-Rust `tract-onnx 0.23` CPU |
| Camera / Media / Live TV | `nokhwa 0.10`, external `mpv` (JSON IPC / `--wid`), Windows `wry 0.57.3` + `tao 0.37.3` (WebView2) |
| Networking / Serialization | `ureq 2` (TLS + native-certs + cookies), `serde` / `serde_json`, `sha2 0.10`, `url 2`, `semver 1` |
| System Integration | `tray-icon 0.26`, `global-hotkey 0.6`, `rfd 0.14`, `windows 0.62` / `winreg 0.52`, `objc 0.2`, `gtk 0.18` |
| Mobile | `winit 0.30` (`android-native-activity`), `jni 0.22`, `android_logger`, `ios/` (XcodeGen) |

<details>
<summary><b>🧩 Expand 17-Crate build rationale, dependency graph, and directory layout</b></summary>

#### Why Split by Crate — Cargo Workspace Parallelism

Cargo parallelizes and incrementally caches at the **crate** boundary, not per `.rs` file. Inside a single crate, type-checking, borrow-checking, and proc-macro expansion run single-threaded, and changing one line invalidates the entire crate. With a wide, flat DAG workspace, once thin foundation crates emit `.rmeta` (without waiting for LLVM codegen), Cargo builds independent downstream crates across all CPU cores. Combined with `default-members`, `[target.'cfg(...)'.dependencies]`, optional features, and tiered profiles (`[profile.dev]` with `debug = "line-tables-only"` and pre-optimized hot deps, `[profile.release-fast]` for rapid validation, `[profile.release]` with `lto = "thin"`), both daily iteration and full builds become dramatically faster.

**Why `wallpaper-rs` is split into these 17 crates:** It eliminates the legacy ~1.98 MB monolith (including a ~700 KB `application.rs` mixing five heavy domains) and avoids re-linking the Android `cdylib` on every desktop `bin` build.

```mermaid
flowchart BT
    subgraph L0["L0: Thin Foundation (1–2s .rmeta)"]
        wp_domain["wp-domain (domain models)"]
        wp_ui_kit["wp-ui-kit (theme widgets)"]
        aurora_proto["aurora-proto (protocol)"]
        aurora_client_core["aurora-client-core (client core)"]
    end

    subgraph L1["L1: Parallel Engines (heavy deps isolated)"]
        wp_infra_platform["wp-infra-platform (windows/gtk/objc)"]
        wp_engine_wallpaper["wp-engine-wallpaper (ureq/image)"]
        wp_engine_sense["wp-engine-sense (tract-onnx/ort/nokhwa)"]
        wp_engine_peripherals["wp-engine-peripherals (Aura/ATK/EM915)"]
        wp_engine_live["wp-engine-live (wry/tao WebView2)"]

        subgraph L1R["L1R: Aurora Remote Desktop Stack (feature: remote)"]
            aurora_p2p["aurora-p2p (quinn)"]
            aurora_video["aurora-video (wgpu/mozjpeg)"]
            aurora_viewer["aurora-viewer (remote viewer)"]
            aurora_host["aurora-host (xcap/enigo)"]
            wp_engine_remote["wp-engine-remote (remote bridge)"]
        end
    end

    subgraph L2["L2: Pure UI Pages & Target-Specific Shells"]
        wp_ui_pages["wp-ui-pages (pure egui pages)"]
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

| Layer / Crate | Isolated Heavy Deps or Decoupling Boundary | Build & Maintenance Benefit |
| --- | --- | --- |
| **Thin L0 Base**: `wp-domain`, `wp-ui-kit`, `aurora-proto`, `aurora-client-core` | Zero heavy OS/network deps (models, theme widgets, protocol, client core) | Emits `.rmeta` in 1–2 s; breaks reverse deps from config to services and Android JNI |
| **Parallel L1**: `wp-infra-platform` | `windows` / `gtk` / `objc` / tray / global hotkeys / power & window materials | Keeps platform-conditional deps in one crate with zero cross-OS pollution |
| `wp-engine-wallpaper` | `ureq` / `image` / static & live wallpaper host, albums, thumbnails | Core wallpaper pipeline compiles incrementally, decoupled from other heavy engines |
| `wp-engine-sense` | `tract-onnx` / `ort` DirectML / `nokhwa` camera inference | Isolates the heaviest ML stack; removable via the `sense` feature |
| `wp-engine-peripherals` | Aura COM / ATK & EM915 HID / local & online music and video | Hardware drivers and media compile in parallel; removable via `peripherals` |
| `wp-engine-live` | `wry` / `tao` WebView2 & live TV auth host | WebView2 stack pulled in only for Windows live TV; removable via `live` |
| Aurora stack: `aurora-p2p`, `aurora-video`, `aurora-viewer`, `aurora-host`, `wp-engine-remote` | `quinn` / `wgpu` / `mozjpeg` / `xcap` / `enigo` | 7 remote-desktop crates (incl. L0 proto/core) isolated by role; removable via `remote` |
| `wp-ui-pages` | Depends only on `wp-domain`, `wp-ui-kit`, optional `wp-engine-remote`, and `eframe`/`egui` | Pure `egui` pages completely decoupled from the other 5 backend engines |
| **Target Shells**: `wallpaper-app` | Pure desktop `bin` (`wallpaper-rs`, lib: `wallpaper_app`), no `cdylib` | Optional features: `sense` / `peripherals` / `live` / `remote` (all enabled by default) |
| `wallpaper-android` | Standalone `cdylib` (exports `libwallpaper_rs.so`) & JNI bridge | Enables `sense` / `peripherals` / `live`; automatically skips `remote` |

**Incremental & cross-platform benefits:**
- Editing UI pages (`wp-ui-pages`) never forces recompilation of backend engine crates.
- `--no-default-features` skips ONNX, WebView2, HID, and the entire `remote` stack.
- Default desktop builds (`default-members = ["crates/wallpaper-app"]`) skip the Android `cdylib`.
- Android APK builds automatically omit the `remote` remote-desktop sub-stack.

#### Directory Structure

```text
wallpaper-rs/
├─ Cargo.toml                     # Workspace root manifest (default-members: crates/wallpaper-app)
├─ Cargo.lock
├─ README.md                      # Simplified Chinese README (plus en / zh-TW / ja / ko / ru / es / fr / de / pt-BR)
├─ crates/
│  ├─ wp-domain/                  # L0 domain: config, contracts, domain models, paths, diagnostics
│  ├─ wp-ui-kit/                  # L0 shared UI kit: theme tokens, Aurora Glass widgets, screenshot helper
│  ├─ aurora-proto/               # L0 remote-desktop protocol definitions (zero heavy OS/network deps)
│  ├─ aurora-client-core/         # L0 remote-desktop client core state & logic
│  ├─ wp-infra-platform/          # L1 platform infra: autostart, elevation, hotkeys, permissions, power, tray, Mica, URL open
│  ├─ wp-engine-wallpaper/        # L1 wallpaper engine: static/live apply, albums, disk scan, thumbnails & online providers
│  ├─ wp-engine-sense/            # L1 smart sensing (feature: sense): YuNet + SFace/ArcFace, camera, ONNX/tract, away-blur
│  ├─ wp-engine-peripherals/      # L1 peripherals & media (feature: peripherals): Aura COM, ATK, EM915, music/video & reports
│  ├─ wp-engine-live/             # L1 live TV engine (feature: live): channel catalog, EPG, WebView2 auth host & mpv player
│  ├─ aurora-p2p/                 # L1 Aurora remote-desktop P2P transport (quinn)
│  ├─ aurora-video/               # L1 Aurora remote-desktop video codec (mozjpeg)
│  ├─ aurora-viewer/              # L1 Aurora remote-desktop viewer (wgpu rendering)
│  ├─ aurora-host/                # L1 Aurora remote-desktop host (xcap capture / enigo input)
│  ├─ wp-engine-remote/           # L1 remote-desktop bridge (feature: remote), integrates aurora-* stack
│  ├─ wp-ui-pages/                # L2 pages: depends on wp-domain / wp-ui-kit / optional wp-engine-remote
│  ├─ wallpaper-app/              # L2 desktop entry (bin: wallpaper-rs, lib: wallpaper_app), single-instance & CLI
│  └─ wallpaper-android/          # L2 standalone Android cdylib (libwallpaper_rs.so) & JNI bridge (no remote)
├─ ios/                           # iOS XcodeGen project & Windows sideloading guide
├─ packaging/                     # windows / macos / linux / android packaging scripts & assets
├─ assets/                        # Screenshots & branding assets
├─ tests/                         # Integration tests
├─ docs/                          # User manuals (zh/en), feedback guide & docs index
├─ Dockerfile                     # Container build (runs --selftest by default)
├─ .github/workflows/release.yml  # Unified multi-platform release workflow (Release Build)
└─ CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md / MOBILE.md / LICENSE
```

</details>

---

<a id="quick-start"></a>

## 🚀 Quick Start

### Prebuilt Downloads (Recommended)

Visit the [latest Release](https://github.com/shuying-code/wallpaper-rs/releases/latest) for your platform:

| Platform | Portable | Installer / Add-on Packs |
| --- | --- | --- |
| Windows (x64) | [.zip](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-windows-x64.zip) · [standalone exe](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-windows-x64.exe) | [setup.exe](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-windows-x64-setup.exe) · [Offline Face Model Pack](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-face-model-pack.zip) · [Optional DirectML Runtime](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-directml-runtime.zip) |
| macOS (Universal, Intel + Apple Silicon) | [.tar.gz](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-macos-universal.tar.gz) | [.dmg](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-macos-universal.dmg) |
| Linux / Ubuntu (x64) | [.tar.gz](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-linux-x64.tar.gz) | [.deb](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-linux-x64.deb) · [.AppImage](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-linux-x64.AppImage) |
| Android | — | [.apk](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-android-universal.apk) (arm64 / armv7 / x86_64) |
| iOS | — | `WallpaperStudio-unsigned.ipa` (unsigned, requires self-signing / sideloading) |

### Build from Source & Container Self-Test

Requires Rust **1.85+** (`wry` / `tao` require 1.85+). `default-members = ["crates/wallpaper-app"]`, with `["sense", "peripherals", "live", "remote"]` enabled by default.

```bash
# Full-featured desktop build (output: target/release/wallpaper-rs[.exe])
cargo build --release

# Minimal build (skip face sensing / peripherals / live TV / remote desktop)
cargo build --release --no-default-features

# Docker image (runs --selftest by default)
docker pull ghcr.io/shuying-code/wallpaper-rs:latest
docker run --rm ghcr.io/shuying-code/wallpaper-rs:latest --selftest
```

> Linux build dependencies: `libxkbcommon-dev libgtk-3-dev libgl1-mesa-dev libayatana-appindicator3-dev libx11-dev libxi-dev libxrandr-dev libxcursor-dev libxinerama-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev`.  
> Mobile build instructions: see [MOBILE.md](MOBILE.md), [ios/README.md](ios/README.md), and [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md).

### Getting Started

1. The app opens on the **Online Wallpaper Library**. Switch between **Static** and **Live** wallpapers; a keyword searches every site in the active category at once. Click a preview to set as desktop / lock screen / download original (or download MP4 / **Set as Live Wallpaper**).
2. Local library: open **Local Library**, pick a folder (auto-grouped into albums by subfolder), and click any thumbnail to apply (videos become live wallpapers).
3. Slideshow: open **Slideshow**, choose interval and order, then click Start (starts automatically on launch and swaps immediately). Supports mixing in local videos.
4. Shortcuts: <kbd>←</kbd> / <kbd>→</kbd> for previous / next wallpaper; global hotkey <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>W</kbd> to toggle window visibility; <kbd>Esc</kbd> or <kbd>Ctrl</kbd>+<kbd>Q</kbd> to exit live TV playback.

---

<a id="platforms"></a>

## 💻 Supported Platforms

| Platform | Status | Wallpaper Backend |
| --- | --- | --- |
| Windows x64 | ✅ Built & verified | `SystemParametersInfoW` + `Control Panel\Desktop` registry; **Live wallpaper**: custom host window behind desktop icons + `mpv` looping MP4 (downloaded on demand if missing) |
| macOS (Intel / Apple Silicon) | ✅ Source & CI builds | `osascript` via System Events; **Live wallpaper**: borderless desktop-level (`kCGDesktopWindowLevel`) window + `mpv` |
| Linux / Ubuntu (x64) | ✅ Source & CI builds | GNOME/Ubuntu `gsettings` (incl. `picture-options`), fallback `feh`; **Live wallpaper**: X11 `_NET_WM_WINDOW_TYPE_DESKTOP` + `mpv` (Wayland sessions not yet supported) |
| Android | ✅ Device-verified | Static via `WallpaperManager`; live via `VideoWallpaperService` + OpenGL aspect-fit; boot restore via `BootReceiver` |
| iOS / iPadOS | 🧩 Unsigned IPA (self-sign) | CI builds unsigned `WallpaperStudio-unsigned.ipa` (requires macOS + Xcode + signing/sideloading); OS restrictions require exporting to Photos and setting manually |

> [!NOTE]
> **Windows Compatibility & Standalone Executable**  
> Release binaries target x64 and require **Windows 10** minimum (1803+ recommended; auto-extracting mpv uses built-in `tar.exe`, older builds need manual install with `WALLPAPER_MPV`). The **standalone `.exe`** does not bundle mpv, WebView2 Runtime, ONNX Runtime, DirectML, or VC++ runtimes: missing mpv is benchmarked and downloaded into `%LOCALAPPDATA%\wallpaper-rs\mpv-runtime\<version>`; missing ONNX Runtime + DirectML is fetched on demand (with CPU fallback). Portable `.zip` and `setup.exe` additionally bundle `vcruntime140*.dll`. mpv is a third-party GPL component; see `THIRD-PARTY-NOTICES.md`.

- **Unified release workflow**: [`.github/workflows/release.yml`](.github/workflows/release.yml) (`Release Build`) supports `workflow_dispatch` and `vXX.XX.XX` tags, syncing `Cargo.toml` versions, building all platform packages and the GHCR image in parallel, and attaching `SHA256SUMS.txt`.

---

<a id="features"></a>

## 📖 Feature Deep Dive

<details>
<summary><b>Expand all five domains and detailed capabilities (Wallpapers / Music / Video &amp; Live TV / Peripherals / Face Sensing)</b></summary>

- **Aurora Glass Sci-Fi UI**: The v3 skin offers dark "Deep-Space Cockpit" and light "Moon-Mist Glass" themes. Dark mode pairs a deep blue-black canvas with cyan/violet aurora glows, subtle grids, and starfields, topped with translucent glass cards, top specular highlights, cool borders, and soft rim lighting. Header bars show HUD micro-labels like `WALLPAPER //` and `SYS //`, a glowing brand badge, and cockpit corner brackets. All pages share one token set—switch light/dark, skin (Aurora Glass / Classic), glass quality (High / Standard / Off), reduced motion, and Windows system backdrop (Win11 22H2+ Mica, requires restart with automatic fallback) instantly in *General Settings → Appearance*.
- **Online Wallpaper Library (Default Home)**: Aggregates four live sources split into **Static** and **Live** categories—static merges **Bing Daily 4K** (`bing.ioliu.cn`, 3840×2160) and **Netbian** (`pic.netbian.com`, 4K/5K/8K); live merges **MoeWalls** (`moewalls.com`) and **MotionBGs** (`motionbgs.com`). Source pickers are hidden so a single keyword searches every site in the active category with unified browsing and pagination. Supports lazy thumbnails, favorites filtering, cache clearing, original download, desktop/lock-screen apply, **Download Live Wallpaper MP4** (to `Pictures/网上壁纸库/<site>`), **Set as Live Wallpaper**, open source page, slideshow (originals), and prev/next navigation.
- **Live Wallpapers (Windows / macOS / Linux-X11 / Android)**: Click **Set as Live Wallpaper** on any MoeWalls / MotionBGs preview. Desktop hosts spawn behind the icon layer (`WorkerW`/`Progman` on Windows, desktop-level `NSWindow` on macOS, `_NET_WM_WINDOW_TYPE_DESKTOP` on Linux X11) and loop MP4s via **mpv** (`--wid`) preserving full aspect ratio. Android uses `VideoWallpaperService` with OpenGL aspect-fit letterboxing (confirm once in system preview). **Lid close / sleep**: never blocks sleep; after wake, lid open, or resolution change, the host and mpv rebuild automatically to avoid black or frozen frames. Click **Stop Live Wallpaper** or exit to restore. On Windows missing mpv downloads automatically; macOS/Linux require system mpv (`brew install mpv` / `apt install mpv`).
- **Local Wallpaper Library (Folder Albums)**: Scans local folders (including subfolders) for images and videos, grouping by folder into collapsible albums with Expand/Collapse All and filename filtering. Video cards support **Set as Live Wallpaper**, Set as Lock Screen, and slideshow inclusion.
- **Five Top-Level Domains**: Parallel workbench for **Wallpapers / Music / Video / Hardware / Face Recognition**, each with dedicated sub-pages and isolated settings (*Wallpapers*: Online / Local / Slideshow / Daily / Settings; *Music*: Player / Library / Settings; *Video*: Player / Live TV / Settings; *Hardware*: Dashboard / Devices / Keyboard / Mouse / Lighting & Aura Sync / Fan Xpert / Settings; *Face Recognition*: Live Sensing / Lock Policy / Settings), plus pinned *General Settings / About*. Two-tier floating sidebar on desktop, collapsing to a compact mobile layout below `900pt` width.
- **Music Player**: Background folder scanner for local audio (`mp3 / flac / wav / m4a / aac / ogg / opus / wma / aiff / ape / wv / mka`, up to 4,000 tracks/scan). Supports click-to-play, prev/next, scrubbing, volume/mute, and repeat via mpv JSON IPC without interrupting playback across page switches.
- **Music Library (Migu · Mitu · Gequbao)**: Merges three free online sources—`music.migu.cn/v5/#/musicLibrary`, `www.qqmp3.vip`, and `www.gequbao.com`—into one unified list with cross-source search per song. Native UI filters out banners, albums, radio, promos, and VIP/paid/preview tracks; includes cover art and responsive **Card (2–7 columns) / List** views. Plays via an **independent built-in mpv instance** with separate playback state, volume, and repeat so it never collides with the local Music Player.
- **Video Player**: Independent local video library (`mp4 / webm / mkv / mov / m4v / avi / wmv / flv / ts / mpg / mpeg / ogv / 3gp`) with click-to-play, seek/volume, and **standalone fullscreen window**.
- **Live TV (Windows)**: 64-channel directory displaying 51 free channels, filterable by All / CCTV / Satellite. Hidden WebView2 authenticates official Yangshipin pages and hands native decodable streams to an isolated mpv window; encrypted, non-HTTPS, or unavailable-mpv streams fall back to the official player. Moving the mouse or pressing a key reveals a **floating overlay panel** (channel switcher, **today's EPG** with current highlight, quality selector, fullscreen/exit) that auto-hides after ~5 s. Channel switches show a fullscreen loading screen until the new stream is ready. Press <kbd>Esc</kbd> or <kbd>Ctrl</kbd>+<kbd>Q</kbd> to stop. Requires Edge WebView2 Runtime (built into Windows 11). Data defaults to `%LOCALAPPDATA%\wallpaper-rs\webview2`; override with `WALLPAPER_WEBVIEW_DATA_DIR` (e.g., RAM disk).
- **Hardware Domain (Windows)**: Uses ASUS Aura COM (`AsRogAuraService.ServiceMediator.1`) to inspect RGB devices, LED counts, and modes; supports zone toggles, color/brightness/speed, and **per-device independent LED off** (Group S0) where supported. Fan Xpert is **read-only** in this release because `AsusFanControlService` returns `E_ACCESSDENIED` for standard sessions; *Hardware Settings / Fan Xpert* provides a UAC elevation relaunch button for Administrator-only channels. Non-Windows or missing Aura service shows a clear empty state.
- **ATK Keyboard (Windows)**: *Hardware › Keyboard* controls **ATK YOGO75 PRO** (VID `373B` / PID `119B`) via Evision V2 private HID without ATK HUB running. Real 75% layout with 8 tabs: Lighting (21 modes + full-color), Keymap (base + Fn, bind M1–M16 macros), Advanced Keys (rapid-fire & combos only—no fake TGL/MT/SOCD/DKS), Matrix Screen, Performance (Win lock / WASD swap / Win-Mac / 6KRO / low-latency / sleep), Macros (16 slots flashed via `0x2D` packets), Profiles, and Key Test. Auto-backs up matrices/macros to `%APPDATA%\wallpaper-rs\armoury\keyboard\*.json` before every explicit write. Custom matrix animations, modes 253/254, and firmware updates defer to ATK HUB v3.
- **EM915 Mouse (Windows)**: *Hardware › Mouse* controls **Dareu EM915** (VID `260D` / PID `1010`, `FF00` / `MI_02`) via private HID with no vendor suite required. Shows HID version, VID/PID, active profile, polling rate, and 7-key diagram. Tabs: **DPI** (6 stages, 100–9800 DPI), **Lighting** (Steady / Breathing / Neon / Reactive + 0% off), **Performance** (125–1000 Hz, X/Y sensitivity, Windows pointer/double-click/wheel), **Buttons** (remaps first 7 buttons across the full 16-item matrix), and **Profiles** (6 onboard + local save/apply/delete). Background HID I/O with explicit apply and dirty/synced status.
- **Smart Sensing (Local Face Recognition)**: Embedded **YuNet** detector + dual **SFace 128-d** (~36.9 MB) and **ArcFace 512-d** (~249 MB, Apache-2.0) models downloaded on demand with concurrent mirror speed-testing and SHA-256 verification (auto-retry every 10 min). Routine stranger checks run lightweight SFace; periodic checks and unlock use both. Windows prefers **ONNX Runtime DirectML GPU** (NVIDIA/AMD/Intel DX12), checking exe dir, cache, or `ORT_DYLIB_PATH`, and falls back automatically to pure-Rust `tract-onnx` CPU. Prefers **1280×720 MJPEG** capture (downgrading to 960×540 / 640×480). Enrolling guides **5 poses** (front, left, right, up, down) storing embeddings/thumbnails strictly locally in `%APPDATA%\wallpaper-rs\faces\gallery.json` and `faces/thumbs/`. Unlocked mode patrols ~1 fps (locks within 2–3 s on confirmed unauthorized face); periodic check defaults to **3 min**; multi-frame fusion over **3–4 s** requires ≥2 matching frames weighted by size, score, and sharpness (SFace default **45%**, ArcFace **36%**; 5 consecutive failures lock immediately). Supports **in-app fullscreen lock** (auto-unlocks on owner return) or **system lock / Win+L**. **Without a camera, sensing never runs and never falls back to keyboard/mouse idle lock.** Master kill switch immediately stops capture, cancels downloads, unblurs wallpapers, and halts all auto-lock checks.
- **Core Desktop Utilities**: Folder-grouped albums, paginated lazy loading (48/page), video poster caching in slideshows, `Fill / Fit / Stretch / Center / Tile` scaling, autostart (Windows `Run` / macOS `LaunchAgent` / Linux `.desktop` / Android `BootReceiver`), minimize to tray, global hotkey <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>W</kbd> (fallbacks <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Shift</kbd>+<kbd>W</kbd> / <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>F9</kbd>), <kbd>←</kbd> / <kbd>→</kbd> switching, Bing Daily (`cn.bing.com`), Windows `PersonalizationCSP` lock screen, and a tokenless watchdog (opens pre-filled GitHub Issue unless `WALLPAPER_REPORT_TOKEN` is explicitly set).

</details>

---

<a id="config"></a>

## ⚙️ Configuration &amp; Directories

<details>
<summary><b>Expand environment variables, data directories, CLI diagnostics, and data sources</b></summary>

### Common Environment Variables

| Variable | Description |
| --- | --- |
| `WALLPAPER_MPV` | Custom path to the `mpv` executable |
| `WALLPAPER_MPV_LOG` / `WP_MPV_LOG` | Output file path for `mpv` debug logs |
| `ORT_DYLIB_PATH` | Existing `onnxruntime.dll` path (for DirectML GPU inference) |
| `WALLPAPER_WEBVIEW_DATA_DIR` | Custom Windows live TV WebView2 data dir (supports RAM disks) |
| `WALLPAPER_UI_STYLE` | Override UI skin style |
| `WALLPAPER_REPORT_TOKEN` | Explicitly enables silent GitHub Issue submission by the watchdog (none built in by default) |
| `WALLPAPER_REPORT_NO_SUBMIT` | Disable automatic issue report submission |
| `WALLPAPER_RS_AUTOSTART` | Autostart launch marker |
| `WP_SHOT_DIR` / `WP_SHOT_SIZES` / `WP_SHOT_TABS` / `WP_SHOT_SCROLL_Y` / `WP_SHOT_SETTLE_FRAMES` | Multi-viewport UI screenshot controls |
| `WP_FACE_TEST_IMAGE` | Face recognition test image path |

### Config &amp; Local Data Directories

| Platform | Config File Path |
| --- | --- |
| Windows | `%APPDATA%\wallpaper-rs\config.json` |
| macOS | `~/Library/Application Support/wallpaper-rs/config.json` |
| Linux | `$XDG_CONFIG_HOME/wallpaper-rs/config.json` (default `~/.config/wallpaper-rs/config.json`) |

Additional runtime directories (Windows):
- On-demand `mpv` runtime: `%LOCALAPPDATA%\wallpaper-rs\mpv-runtime\<version>`
- ONNX Runtime + DirectML: `%LOCALAPPDATA%\wallpaper-rs\runtimes\onnxruntime-directml\1.22.0-dml1.15.4`
- WebView2 live TV cache: `%LOCALAPPDATA%\wallpaper-rs\webview2`
- Face gallery & thumbnails: `%APPDATA%\wallpaper-rs\faces\gallery.json`, `faces/thumbs/` (optional stranger snapshots: `faces/strangers/`)
- Keyboard backups: `%APPDATA%\wallpaper-rs\armoury\keyboard\*.json`
- Live/lock video posters: `%APPDATA%\wallpaper-rs\live_posters\`, `lock_posters\`
- Watchdog logs: `%APPDATA%\wallpaper-rs\logs\report.log`

### CLI Diagnostic Flags (`crates/wallpaper-app/src/main.rs`)

| Flag | Description |
| --- | --- |
| `--selftest` | Runs config roundtrip + image decoder self-test and prints config dir, platform, and monitor info |
| `--version` / `-V` | Prints application version |
| `--getwp` | Prints current system desktop wallpaper path |
| `--managers` | Detects conflicting third-party wallpaper managers |
| `--apply <PATH>` | Applies the given image as desktop wallpaper in `Fill` mode and verifies readback |
| `--shots <DIR>` | Exports responsive UI screenshots across phone/tablet/laptop/desktop viewports to `<DIR>` |

### Online Sources &amp; Hardware Protocols

| Domain | Integrated Sites / Protocols |
| --- | --- |
| Static wallpapers | Bing Daily 4K (`bing.ioliu.cn` / `cn.bing.com`), Netbian (`pic.netbian.com`) |
| Live wallpapers | MoeWalls (`moewalls.com`), MotionBGs (`motionbgs.com`) |
| Online music | Migu (`music.migu.cn`), Mitu (`qqmp3.vip`), Gequbao (`gequbao.com`); isolated mpv instance |
| Live TV (Windows) | 64-channel Yangshipin directory (51 free), hidden WebView2 official auth + mpv / official player fallback |
| Hardware (Windows) | ASUS Aura COM (`AsRogAuraService.ServiceMediator.1`), Fan Xpert (read-only), ATK YOGO75 PRO HID (`373B:119B`), Dareu EM915 HID (`260D:1010`) |

### Verification

- `wallpaper-rs --selftest` prints `[PASS] config serialize + roundtrip` and `[PASS] image decoder available`, exiting with code `0`.
- Docker image runs `--selftest` by default for headless smoke testing.
- `cargo run --release -- --shots ./shots` captures responsive layouts across phone / tablet / laptop / desktop viewports.
- `.github/workflows/release.yml` builds Windows / macOS / Linux / Android / iOS (unsigned IPA) and GHCR images with checksums.

</details>

---

<a id="faq"></a>

## ❓ FAQ

<details>
<summary><b>What if the standalone Windows exe is missing <code>mpv</code> or <code>onnxruntime.dll</code>?</b></summary>
No manual install required. On first live wallpaper / video / live TV launch, mpv downloads automatically from the fastest mirror; when GPU face sensing is enabled, ONNX Runtime + DirectML downloads on demand (with automatic pure-Rust CPU fallback).
</details>

<details>
<summary><b>Will a missing camera trigger face lock or keyboard/mouse idle lock?</b></summary>
No. Without a camera, smart sensing stays completely inactive and never falls back to idle-input locking.
</details>

<details>
<summary><b>Why are some live TV channels unavailable or asking to sign in?</b></summary>
The directory exposes only 51 free channels. Streams authenticate via official pages in a hidden WebView2 without hosting content or bypassing DRM/memberships; some resolutions require an official account login.
</details>

<details>
<summary><b>How do I fully exit instead of minimizing to the tray?</b></summary>
Closing the window (`×`) minimizes to the system tray by default. Right-click the tray icon and choose "Exit wallpaper-rs" to terminate all local instances cleanly.
</details>

<details>
<summary><b>Does issue reporting silently upload data or ship a hardcoded GitHub token?</b></summary>
No. Zero tokens are built in. Logs are written locally to `report.log` and a pre-filled GitHub Issue opens for your confirmation. Silent submission happens only if you explicitly set `WALLPAPER_REPORT_TOKEN`.
</details>

---

<a id="docs"></a>

## 📚 Docs &amp; Release Summary

- **17-Crate Parallel Cargo Workspace**: Integrates 7 Aurora remote-desktop crates behind the optional `remote` feature (enabled on desktop, skipped on Android).
- **Unified Release Workflow**: [`.github/workflows/release.yml`](.github/workflows/release.yml) (`Release Build`) auto-increments `vXX.XX.XX` tags and ships all desktop bundles, offline face models, optional DirectML runtime, Android APK, unsigned iOS IPA, GHCR image, and `SHA256SUMS.txt`.
- **Line-by-Line Chinese Source Comments**: Workspace Rust sources carry detailed inline Chinese comments to ease reading and extension.

<details>
<summary><b>Expand complete documentation index</b></summary>

| File | Description |
| --- | --- |
| [docs/用户操作手册.md](docs/用户操作手册.md) | Chinese user manual (install, UI, online/local library, slideshow, settings, FAQ) |
| [docs/用户操作手册.en.md](docs/用户操作手册.en.md) | English user manual |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | User feedback guide |
| [docs/README.md](docs/README.md) | Documentation index |
| [MOBILE.md](MOBILE.md) | Android / mobile build guide |
| [ios/README.md](ios/README.md) | iOS project notes |
| [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) | Sideloading iOS IPA from Windows |
| [CHANGELOG.md](CHANGELOG.md) | Version changelog |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Contributing guide |
| [SECURITY.md](SECURITY.md) | Security policy |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | Code of conduct |

</details>

---

<a id="community"></a>

## 🤝 Contributing &amp; Feedback

Found a bug or have an idea? Open an issue via [GitHub Issues](https://github.com/shuying-code/wallpaper-rs/issues/new/choose) after reading the [Feedback Guide](docs/FEEDBACK.md). The built-in issue watchdog logs exceptions to `%APPDATA%\wallpaper-rs\logs\report.log` and can be toggled in *General Settings → Issue Reporting*.

- 🐞 **Bug Reports** · 💡 **Feature Requests** · ❓ **Questions** (maintainers typically triage weekly)
- 📜 [Changelog](CHANGELOG.md) · 🤝 [Contributing](CONTRIBUTING.md) · 🔐 [Security Policy](SECURITY.md) · ⚖️ [Code of Conduct](CODE_OF_CONDUCT.md) · 📄 [MIT License](LICENSE)

---

<a id="contributors-trends"></a>

## 👥 Contributors & Trends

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
  <p>⭐ If <b>wallpaper-rs</b> helps you, please give it a Star to support open-source development!</p>
  <p>
    <a href="https://github.com/shuying-code/wallpaper-rs/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/wallpaper-rs/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">More Open-Source Projects (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ Back to top</a>)</p>
