<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="wallpaper-rs" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <h1>wallpaper-rs</h1>

  <p><b>Plattformübergreifende Wallpaper- &amp; Multi-Domain-Workbench · Rust + egui/eframe · Ohne Electron</b><br />
  Eine native Oberfläche für statische/animierte Wallpaper, Online-Musik, Live-TV, Peripherie-Beleuchtung und lokale Gesichtserkennung.</p>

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
    <a href="#preview"><b>Vorschau</b></a> ·
    <a href="#architecture"><b>Architektur</b></a> ·
    <a href="#quick-start"><b>Schnellstart</b></a> ·
    <a href="#features"><b>Funktionen</b></a> ·
    <a href="#config"><b>Konfiguration</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#community"><b>Feedback</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/wallpaper-rs/releases/latest">📥 Download</a> ·
    <a href="https://github.com/shuying-code/wallpaper-rs/issues/new/choose">🐛 Issue melden</a> ·
    <a href="docs/用户操作手册.md">📖 Handbuch</a> ·
    <a href="CHANGELOG.md">📜 Changelog</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 Inhaltsverzeichnis</kbd></summary>
  <ul>
  <li><a href="#highlights">Highlights</a></li>
  <li><a href="#preview">Vorschau</a></li>
  <li><a href="#architecture">Architektur</a></li>
  <li><a href="#quick-start">Schnellstart</a></li>
  <li><a href="#features">Funktionen</a></li>
  <li><a href="#config">Konfiguration</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#community">Feedback</a></li>
  <li><a href="#contributors-trends">Mitwirkende & Trends</a></li>
  </ul>
</details>

---

> [!TIP]
> **Local-First · Kein Konto · Kein Abo · Null Telemetrie**  
> Startet standardmäßig in der Online-Wallpaper-Bibliothek. Gesichtsmerkmale und Vorschaubilder bleiben strikt lokal; ohne Kamera wird niemals eine Inaktivitätssperre aktiviert. Der Fehler-Watchdog enthält keinen eingebetteten Token. Live-TV lädt offizielle Webseiten, die ggf. eine Anmeldung verlangen.

---

<a id="highlights"></a>

## ✨ Highlights

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>🌌 Aurora Glass v3 Oberfläche</h3>
      <p>Dunkles „Deep-Space Cockpit“ und helles „Moon-Mist Glass“, mit Win11 Mica, Glasstufen und reduzierter Bewegung. Reines Rust + <code>egui</code> ohne Electron.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🖼️ Statische &amp; animierte Wallpaper</h3>
      <p>Aggregiert Bing Daily 4K, Netbian, MoeWalls und MotionBGs mit einheitlicher Suche. Video-Wallpaper laufen per eigenem Host + <code>mpv</code> hinter den Desktop-Icons (Win / macOS / Linux-X11) bzw. <code>VideoWallpaperService</code> unter Android.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🎵 Musik · Video · 51 Live-TV-Sender</h3>
      <p>Lokale Mediathek + kostenlose Online-Musik (Migu, Mitu, Gequbao) mit separater <code>mpv</code>-Instanz. Unter Windows 51 kostenlose Sender per verstecktem WebView2 + nativem <code>mpv</code>.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🎮 Hardware-Beleuchtung &amp; Peripherie (Windows)</h3>
      <p>ASUS Aura COM und Fan Xpert (nur lesen + UAC-Button). Direkte HID-Steuerung für <b>ATK YOGO75 PRO</b> Tastatur (8 Tabs + Makros) und <b>Dareu EM915</b> Maus (6 DPI-Stufen / LED / 7 Tasten).</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🧠 Lokale Dual-Modell-Gesichtserkennung</h3>
      <p>Integrierter <b>YuNet</b>-Detektor + <b>SFace 128-d</b> &amp; <b>ArcFace 512-d</b> Multi-Frame-Fusion. Windows nutzt bevorzugt ONNX Runtime DirectML GPU mit Fallback auf <code>tract-onnx</code> CPU.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🧱 Paralleler 17-Crate-Workspace</h3>
      <p>Flacher DAG aus Basis, Plattform, Wallpaper, Erkennung, Peripherie, Live-TV und 7 Aurora-Remote-Desktop-Crates. Optionale Features <code>sense</code> / <code>peripherals</code> / <code>live</code> / <code>remote</code> beschleunigen Builds.</p>
    </td>
  </tr>
</table>

---

<a id="preview"></a>

## 🖼️ Vorschau

<div align="center">
  <img src="assets/screenshot-online.png" width="100%" alt="Online-Wallpaper-Bibliothek — Aurora Glass" />
  <br /><sub><b>Online-Bibliothek (Startseite)</b> · Übergreifende Suche, Vorschau und Ein-Klick-Übernahme</sub>
</div>

<br />

<table>
  <tr>
    <td width="50%" align="center">
      <img src="assets/screenshot-library.png" width="100%" alt="Lokale Bibliothek" />
      <br /><sub><b>Lokale Bibliothek</b> · Ordner-Alben und verzögertes Laden</sub>
    </td>
    <td width="50%" align="center">
      <img src="assets/screenshot-slideshow.png" width="100%" alt="Diashow und Live-Wallpaper" />
      <br /><sub><b>Diashow · Live-Wallpaper</b> · Videos mit Poster-Cache gegen Flackern</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="assets/screenshot-lighting.png" width="100%" alt="Beleuchtung und Aura Sync" />
      <br /><sub><b>Hardware</b> · Beleuchtung &amp; Aura Sync / Peripherie</sub>
    </td>
    <td width="50%" align="center">
      <img src="assets/screenshot-sense.png" width="100%" alt="Lokale Gesichtserkennung" />
      <br /><sub><b>Smart Sensing</b> · Dual-Modell-Erkennung und Sperrregeln</sub>
    </td>
  </tr>
</table>

<details>
<summary><b>📸 Weitere Screenshots anzeigen (Musik / Video / Einstellungen / Mobil)</b></summary>

<br />

| Musikplayer | Videoplayer |
| :---: | :---: |
| ![Musik](assets/screenshot-music.png) | ![Video](assets/screenshot-video.png) |

| Allgemeine Einstellungen | Wallpaper-Einstellungen |
| :---: | :---: |
| ![Allgemeine Einstellungen](assets/screenshot-settings.png) | ![Wallpaper-Einstellungen](assets/screenshot-settings-wallpaper.png) |

| Mobil · Galerie | Mobil · Musik | Mobil · Einstellungen |
| :---: | :---: | :---: |
| ![Mobil Galerie](assets/screenshot-mobile-library.png) | ![Mobil Musik](assets/screenshot-mobile-music.png) | ![Mobil Einstellungen](assets/screenshot-mobile-settings.png) |

</details>

---

<a id="architecture"></a>

## 🏗️ Architektur

**Paralleler 17-Crate-Workspace**

```mermaid
flowchart TB
    subgraph L0["L0 Basis (schnelles .rmeta)"]
        DOM["wp-domain"]
        KIT["wp-ui-kit"]
        APROTO["aurora-proto"]
        ACCORE["aurora-client-core"]
        KIT --> DOM
    end

    subgraph L1["L1 Plattform & parallele Engines"]
        INF["wp-infra-platform"]
        EW["wp-engine-wallpaper"]
        ES["wp-engine-sense (opt)"]
        EP["wp-engine-peripherals (opt)"]
        EL["wp-engine-live (opt)"]
        subgraph Aurora["Aurora-Stack (feature: remote)"]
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

    subgraph L2["L2 Seiten & Einstiegspunkte"]
        PAGES["wp-ui-pages (reines egui)"]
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
        AND -.->|"live (ohne remote)"| EL
    end
```

### Tech-Stack

| Schicht | Technologie |
| --- | --- |
| GUI | `eframe 0.29` / `egui 0.29` (`glow` + eingebettete CJK-Schriften, Aurora Glass v3) |
| Bildverarbeitung | `image 0.25`, `zune-jpeg`, `moxcms` (`opt-level = 3` in release) |
| Inferenz | YuNet + SFace / ArcFace; Windows `ort 2.0.0-rc.10` (DirectML), Fallback `tract-onnx 0.23` CPU |
| Kamera / Medien / TV | `nokhwa 0.10`, externes `mpv` (JSON IPC / `--wid`), Windows `wry 0.57.3` + `tao 0.37.3` |
| Netzwerk / Daten | `ureq 2`, `serde` / `serde_json`, `sha2 0.10`, `url 2`, `semver 1` |
| System | `tray-icon 0.26`, `global-hotkey 0.6`, `rfd 0.14`, `windows 0.62` / `winreg 0.52`, `objc 0.2`, `gtk 0.18` |
| Mobil | `winit 0.30` (`android-native-activity`), `jni 0.22`, `android_logger`, `ios/` (XcodeGen) |

<details>
<summary><b>🧩 Details zur 17-Crate-Struktur und Verzeichnisbaum</b></summary>

Cargo parallelisiert und cacht auf **Crate**-Ebene. Der flache DAG lässt unabhängige L1-Engines auf allen Kernen bauen, sobald L0 `.rmeta` liefert. Desktop-Builds überspringen die Android-`cdylib`; Android überspringt den `remote`-Stack.

```mermaid
flowchart BT
    subgraph L0["L0: Schlanke Basis (1–2s .rmeta)"]
        wp_domain["wp-domain"]
        wp_ui_kit["wp-ui-kit"]
        aurora_proto["aurora-proto"]
        aurora_client_core["aurora-client-core"]
    end

    subgraph L1["L1: Parallele Engines"]
        wp_infra_platform["wp-infra-platform (windows/gtk/objc)"]
        wp_engine_wallpaper["wp-engine-wallpaper (ureq/image)"]
        wp_engine_sense["wp-engine-sense (tract-onnx/ort/nokhwa)"]
        wp_engine_peripherals["wp-engine-peripherals (Aura/ATK/EM915)"]
        wp_engine_live["wp-engine-live (wry/tao WebView2)"]

        subgraph L1R["L1R: Aurora (feature: remote)"]
            aurora_p2p["aurora-p2p (quinn)"]
            aurora_video["aurora-video (wgpu/mozjpeg)"]
            aurora_viewer["aurora-viewer"]
            aurora_host["aurora-host (xcap/enigo)"]
            wp_engine_remote["wp-engine-remote"]
        end
    end

    subgraph L2["L2: UI & Ziel-Shells"]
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

```text
wallpaper-rs/
├─ Cargo.toml                     # Workspace (default-members: crates/wallpaper-app)
├─ Cargo.lock
├─ README.md                      # Chinesisch (plus en / zh-TW / ja / ko / ru / es / fr / de / pt-BR)
├─ crates/
│  ├─ wp-domain/                  # L0: Config, Verträge, Modelle, Pfade, Diagnose
│  ├─ wp-ui-kit/                  # L0: Theme-Tokens, Aurora Glass Widgets, Screenshots
│  ├─ aurora-proto/               # L0: Remote-Protokoll
│  ├─ aurora-client-core/         # L0: Remote-Client-Kern
│  ├─ wp-infra-platform/          # L1: Autostart, UAC, Hotkeys, Tray, Mica
│  ├─ wp-engine-wallpaper/        # L1: Statische/Live-Wallpaper, Alben, Quellen
│  ├─ wp-engine-sense/            # L1: Gesichtserkennung (feature: sense)
│  ├─ wp-engine-peripherals/      # L1: Peripherie & Medien (feature: peripherals)
│  ├─ wp-engine-live/             # L1: Live-TV (feature: live)
│  ├─ aurora-p2p/                 # L1: P2P-Transport (quinn)
│  ├─ aurora-video/               # L1: Videocodec (mozjpeg)
│  ├─ aurora-viewer/              # L1: Viewer (wgpu)
│  ├─ aurora-host/                # L1: Host (xcap / enigo)
│  ├─ wp-engine-remote/           # L1: Remote-Bridge (feature: remote)
│  ├─ wp-ui-pages/                # L2: Reine egui-Seiten
│  ├─ wallpaper-app/              # L2: Desktop-Binary & CLI
│  └─ wallpaper-android/          # L2: Android cdylib & JNI (ohne remote)
├─ ios/ packaging/ assets/ tests/ docs/
├─ Dockerfile                     # Führt standardmäßig --selftest aus
├─ .github/workflows/release.yml  # Einheitlicher Release-Workflow
└─ CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md / MOBILE.md / LICENSE
```

</details>

---

<a id="quick-start"></a>

## 🚀 Schnellstart

### Vorkompilierte Downloads (empfohlen)

Siehe [neuestes Release](https://github.com/shuying-code/wallpaper-rs/releases/latest):

| Plattform | Portabel | Installer / Zusatzpakete |
| --- | --- | --- |
| Windows (x64) | [.zip](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-windows-x64.zip) · [einzelne exe](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-windows-x64.exe) | [setup.exe](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-windows-x64-setup.exe) · [Offline-Gesichtsmodelle](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-face-model-pack.zip) · [DirectML Runtime](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-directml-runtime.zip) |
| macOS (Universal) | [.tar.gz](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-macos-universal.tar.gz) | [.dmg](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-macos-universal.dmg) |
| Linux / Ubuntu (x64) | [.tar.gz](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-linux-x64.tar.gz) | [.deb](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-linux-x64.deb) · [.AppImage](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-linux-x64.AppImage) |
| Android | — | [.apk](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-android-universal.apk) (arm64 / armv7 / x86_64) |
| iOS | — | `WallpaperStudio-unsigned.ipa` (unsigniert, Sideloading nötig) |

### Aus dem Quellcode &amp; Docker

Benötigt Rust **1.85+**. Standard-Features: `["sense", "peripherals", "live", "remote"]`.

```bash
# Vollständiger Desktop-Build (target/release/wallpaper-rs[.exe])
cargo build --release

# Minimal-Build (ohne Sensorik / Peripherie / Live-TV / Remote)
cargo build --release --no-default-features

# Docker (--selftest als Standard)
docker pull ghcr.io/shuying-code/wallpaper-rs:latest
docker run --rm ghcr.io/shuying-code/wallpaper-rs:latest --selftest
```

> Linux-Pakete: `libxkbcommon-dev libgtk-3-dev libgl1-mesa-dev libayatana-appindicator3-dev libx11-dev libxi-dev libxrandr-dev libxcursor-dev libxinerama-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev`.  
> Mobil-Builds: [MOBILE.md](MOBILE.md), [ios/README.md](ios/README.md), [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md).

### Erste Schritte

1. In der **Online-Bibliothek** zwischen statischen und animierten Wallpapern wechseln und alle Quellen gleichzeitig durchsuchen.
2. In der **Lokalen Bibliothek** einen Ordner wählen (automatische Alben) und per Klick anwenden.
3. In der **Diashow** Intervall und Reihenfolge festlegen (lokale Videos werden unterstützt).
4. Tastenkürzel: <kbd>←</kbd> / <kbd>→</kbd> wechseln, <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>W</kbd> Fenster ein-/ausblenden, <kbd>Esc</kbd> / <kbd>Ctrl</kbd>+<kbd>Q</kbd> Live-TV beenden.

---

<a id="platforms"></a>

## 💻 Unterstützte Plattformen

| Plattform | Status | Umsetzung |
| --- | --- | --- |
| Windows x64 | ✅ Verifiziert | `SystemParametersInfoW` + `Control Panel\Desktop`; **Live**: Host hinter Icons + `mpv` (Auto-Download) |
| macOS (Intel / Apple Silicon) | ✅ Quellcode & CI | `osascript` (System Events); **Live**: `kCGDesktopWindowLevel`-Fenster + `mpv` |
| Linux / Ubuntu (x64) | ✅ Quellcode & CI | GNOME `gsettings` (Fallback `feh`); **Live**: X11 `_NET_WM_WINDOW_TYPE_DESKTOP` + `mpv` (kein Wayland) |
| Android | ✅ Getestet | `WallpaperManager` & `VideoWallpaperService` + OpenGL; `BootReceiver` |
| iOS / iPadOS | 🧩 Unsignierte IPA | CI-Build (Sideloading nötig); Export in Fotos und manuell setzen |

> [!NOTE]
> **Windows-Kompatibilität & Standalone-EXE**  
> Erfordert **Windows 10** x64 (1803+ empfohlen). Die einzelne `.exe` enthält weder mpv, WebView2, ONNX Runtime, DirectML noch VC++ — fehlende Laufzeiten werden automatisch nachgeladen (mit CPU-Fallback). `.zip` und `setup.exe` bündeln `vcruntime140*.dll`.

- **Einheitlicher Release-Workflow**: [`.github/workflows/release.yml`](.github/workflows/release.yml) (`Release Build`).

---

<a id="features"></a>

## 📖 Funktionen im Detail

<details>
<summary><b>Alle 5 Domänen aufklappen (Wallpaper / Musik / Video &amp; TV / Peripherie / Gesicht)</b></summary>

- **Aurora Glass v3**: dunkles/helles Design, Skin, Glasqualität, reduzierte Bewegung und Win11 Mica unter *Allgemeine Einstellungen → Darstellung*.
- **Online-Bibliothek**: **Bing Daily 4K** (`bing.ioliu.cn`), **Netbian** (`pic.netbian.com`), **MoeWalls** (`moewalls.com`) und **MotionBGs** (`motionbgs.com`). Einheitliche Suche, Favoriten, MP4-Download und Live-Wallpaper.
- **Live-Wallpaper**: Host unter den Desktop-Icons + **mpv**-Schleife (`--wid`) im Originalverhältnis, automatische Wiederherstellung nach Standby.
- **Lokale Bibliothek &amp; 5 Domänen**: klappbare Ordner-Alben; getrennte Einstellungen für **Wallpaper / Musik / Video / Hardware / Gesicht**. Unter `900pt` Breite mobiloptimiert.
- **Musik**: lokaler Player (bis 4.000 Titel) + kostenlose Online-Quellen **Migu / Mitu / Gequbao** (eigene `mpv`-Instanz).
- **Video &amp; TV (Windows)**: Vollbild-Videoplayer und 51 kostenlose Sender per verstecktem WebView2 + `mpv` mit Overlay-EPG.
- **Hardware (Windows)**: ASUS Aura COM mit Einzel-LED-Abschaltung (Group S0) und schreibgeschütztem Fan Xpert (+ UAC-Button).
- **ATK-Tastatur &amp; EM915-Maus (Windows)**: direkte HID-Steuerung für **ATK YOGO75 PRO** (`373B:119B`, 8 Tabs &amp; `0x2D`-Makros) und **Dareu EM915** (`260D:1010`, 6 DPI, Beleuchtung, 125–1000 Hz, 7 Tasten, 6 Profile).
- **Lokale Gesichtserkennung**: **YuNet** + **SFace 128-d** &amp; **ArcFace 512-d**, **DirectML GPU** unter Windows und `tract-onnx` CPU-Fallback. 5-Winkel-Registrierung in `gallery.json`, **3–4 s** Multi-Frame-Fusion (SFace **45 %**, ArcFace **36 %**). **Ohne Kamera komplett inaktiv — niemals Inaktivitätssperre.**
- **Sonstiges**: 48/Seite Lazy Loading, Poster-Cache, `Fill / Fit / Stretch / Center / Tile`, Autostart, Tray, <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>W</kbd>, Bing des Tages, Sperrbildschirm und Watchdog ohne Token.

</details>

---

<a id="config"></a>

## ⚙️ Konfiguration &amp; Verzeichnisse

<details>
<summary><b>Umgebungsvariablen, Pfade und CLI-Parameter anzeigen</b></summary>

| Variable | Beschreibung |
| --- | --- |
| `WALLPAPER_MPV` | Eigener Pfad zu `mpv` |
| `WALLPAPER_MPV_LOG` / `WP_MPV_LOG` | Debug-Logdatei für `mpv` |
| `ORT_DYLIB_PATH` | Pfad zu `onnxruntime.dll` (DirectML GPU) |
| `WALLPAPER_WEBVIEW_DATA_DIR` | WebView2-Datenpfad für Live-TV |
| `WALLPAPER_UI_STYLE` | UI-Stil überschreiben |
| `WALLPAPER_REPORT_TOKEN` | Aktiviert stilles Issue-Senden (standardmäßig leer) |
| `WALLPAPER_REPORT_NO_SUBMIT` | Automatisches Melden deaktivieren |
| `WALLPAPER_RS_AUTOSTART` | Autostart-Markierung |
| `WP_SHOT_DIR` / `WP_SHOT_SIZES` / `WP_SHOT_TABS` / `WP_SHOT_SCROLL_Y` / `WP_SHOT_SETTLE_FRAMES` | Screenshot-Parameter |
| `WP_FACE_TEST_IMAGE` | Testbild für Gesichtserkennung |

Konfigurationsdatei: Windows `%APPDATA%\wallpaper-rs\config.json` · macOS `~/Library/Application Support/wallpaper-rs/config.json` · Linux `$XDG_CONFIG_HOME/wallpaper-rs/config.json`.

CLI-Optionen (`crates/wallpaper-app/src/main.rs`): `--selftest`, `--version` / `-V`, `--getwp`, `--managers`, `--apply <PATH>`, `--shots <DIR>`.

</details>

---

<a id="faq"></a>

## ❓ Häufige Fragen

<details>
<summary><b>Was tun, wenn in der Windows-EXE <code>mpv</code> oder <code>onnxruntime.dll</code> fehlt?</b></summary>
Beides wird bei der ersten Nutzung automatisch heruntergeladen (mit reinem Rust-CPU-Fallback).
</details>

<details>
<summary><b>Sperrt die App ohne Kamera automatisch den Bildschirm?</b></summary>
Nein. Ohne Kamera bleibt die Sensorik vollständig deaktiviert.
</details>

<details>
<summary><b>Warum verlangen manche TV-Sender eine Anmeldung?</b></summary>
Es werden nur 51 kostenlose Sender über verstecktes WebView2 eingebunden; DRM oder Abos werden nicht umgangen.
</details>

<details>
<summary><b>Wie beende ich das Programm vollständig?</b></summary>
Rechtsklick auf das Tray-Symbol und „Exit / Beenden“ für `wallpaper-rs` wählen.
</details>

<details>
<summary><b>Sendet die Fehler-Meldung heimlich Daten?</b></summary>
Nein. Es ist kein Token eingebaut; nur `report.log` wird lokal erstellt und ein vorausgefülltes Issue zur Bestätigung geöffnet.
</details>

---

<a id="docs"></a>

## 📚 Dokumentation &amp; Zusammenfassung

- **Paralleler 17-Crate-Workspace**: 7 Aurora-Crates über das optionale Feature `remote` integriert (auf Android übersprungen).
- **Release-Workflow**: [`.github/workflows/release.yml`](.github/workflows/release.yml) (`Release Build`).

<details>
<summary><b>Vollständige Dokumentationsliste</b></summary>

| Datei | Inhalt |
| --- | --- |
| [docs/用户操作手册.md](docs/用户操作手册.md) | Chinesisches Benutzerhandbuch |
| [docs/用户操作手册.en.md](docs/用户操作手册.en.md) | Englisches Benutzerhandbuch |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | Feedback-Leitfaden |
| [docs/README.md](docs/README.md) | Dokumentationsindex |
| [MOBILE.md](MOBILE.md) | Android- / Mobil-Build |
| [ios/README.md](ios/README.md) | iOS-Hinweise |
| [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) | IPA-Sideloading unter Windows |
| [CHANGELOG.md](CHANGELOG.md) | Änderungsprotokoll |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Mitwirken |
| [SECURITY.md](SECURITY.md) | Sicherheitsrichtlinie |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | Verhaltenskodex |

</details>

---

<a id="community"></a>

## 🤝 Mitwirken &amp; Feedback

Erstelle ein [GitHub Issue](https://github.com/shuying-code/wallpaper-rs/issues/new/choose) nach Lektüre von [FEEDBACK.md](docs/FEEDBACK.md). Logs liegen in `%APPDATA%\wallpaper-rs\logs\report.log`.

- 🐞 **Bugs** · 💡 **Ideen** · ❓ **Fragen**
- 📜 [Changelog](CHANGELOG.md) · 🤝 [Mitwirken](CONTRIBUTING.md) · 🔐 [Sicherheit](SECURITY.md) · ⚖️ [Verhaltenskodex](CODE_OF_CONDUCT.md) · 📄 [MIT License](LICENSE)

---

<a id="contributors-trends"></a>

## 👥 Mitwirkende & Trends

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
  <p>⭐ Wenn dir <b>wallpaper-rs</b> gefällt, gib dem Projekt gerne einen Star!</p>
  <p>
    <a href="https://github.com/shuying-code/wallpaper-rs/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/wallpaper-rs/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">Weitere Projekte (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ Nach oben</a>)</p>
