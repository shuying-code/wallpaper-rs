# wallpaper-rs

<p align="center">🌐 <b>语言 / Language</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

Plattformübergreifende **Desktop-Wallpaper- und Workbench-App** in **Rust + egui/eframe** (Windows / macOS / Linux / Android). Eine Oberfläche für **statische Wallpaper**, **Diashow**, **Live-Videowallpaper**, **lokale & Online-Musikbibliothek**, **lokale Videos & Live-TV**, **LED-/HID-Peripheriesteuerung** und **lokale Gesichtserkennung**. Startet standardmäßig in der **Online-Bibliothek**; **kein Konto, kein Abo, keine Telemetrie.** Live-TV lädt offizielle Seiten und erfordert ggf. einen offiziellen Login.

<p>
  <img alt="Release Build" src="https://github.com/shuying-code/wallpaper-rs/actions/workflows/release.yml/badge.svg">
  <img alt="Rust" src="https://img.shields.io/badge/rust-1.85%2B-orange">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux%20%7C%20Android%20%7C%20iOS-2f6fed">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green">
  <img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/wallpaper-rs?display_name=tag">
  <img alt="Downloads" src="https://img.shields.io/github/downloads/shuying-code/wallpaper-rs/total?color=green">
</p>

<p align="center"><img src="assets/screenshot-online.png" width="100%" alt="Online-Bibliothek"></p>
<p align="center"><img src="assets/screenshot-library.png" width="49%" alt="Bibliothek"> <img src="assets/screenshot-slideshow.png" width="49%" alt="Diashow"></p>

---

## Warum wallpaper-rs

- **Nativ & leichtgewichtig, ohne Electron**: Rust + egui/eframe mit eingebetteten CJK-Fonts; WebView2/mpv unter Windows nur bei Bedarf.
- **5 integrierte Bereiche**: Wallpaper, Musik, Video, Hardware und Gesichtserkennung mit responsivem Layout.
- **Lokaler Datenschutz**: kein Konto, keine Telemetrie; Gesichtsmerkmale bleiben lokal; ohne Kamera keine Inaktivitätssperre.
- **Paralleler 17-Crate Cargo Workspace**: Basis, Plattform, 4 Domänen-Engines, 7 integrierte Aurora-Remote-Desktop-Crates (`aurora-proto`, `aurora-p2p`, `aurora-client-core`, `aurora-video`, `aurora-viewer`, `aurora-host`, `wp-engine-remote`) sowie `wp-ui-pages`, `wallpaper-app` und `wallpaper-android` mit optionalen Features `sense`, `peripherals`, `live`, `remote`.

---

## Funktionen

- **Aurora Glass v3**: dunkles/helles Design, Glasintensität, reduzierte Bewegung und Mica unter Windows 11 22H2+.
- **Online-Bibliothek**: Bing 4K (`bing.ioliu.cn`), Netbian, MoeWalls und MotionBGs — Suche, Favoriten, Original-/MP4-Download und direkte Anwendung.
- **Live-Wallpaper (Windows / macOS / Linux-X11 / Android)**: Host-Fenster hinter den Icons + `mpv` (Android `VideoWallpaperService` + OpenGL). **mpv nicht enthalten** (wird unter Windows bei Bedarf geladen).
- **Lokale Bibliothek & Diashow**: Ordner-Alben, 48er-Paginierung, gemischte Bild-/Video-Diashow, Fill/Fit/Stretch/Center/Tile.
- **Musik, Video & Live-TV**: lokale Musik (bis 4000 Titel) + unabhängige Online-Bibliothek (Migu/QQMP3/Gequbao); lokales Video; 64 TV-Kanäle (51 frei) ohne DRM-Umgehung.
- **Hardware (Windows)**: ASUS Aura COM, Fan Xpert (schreibgeschützt + UAC), ATK YOGO75 PRO HID (`373B:119B`, Auto-Backup), Dareu EM915 HID (`260D:1010`).
- **Lokale Gesichtserkennung**: eingebettetes YuNet + SFace 128D / ArcFace 512D; ONNX Runtime DirectML mit `tract-onnx`-CPU-Fallback; 5 Posen, Multi-Frame-Fusion und Hauptschalter.
- **Integration & Watchdog**: Autostart, System-Tray, `Ctrl+Alt+W`, `←`/`→`, Bing des Tages, Sperrbildschirm und Watchdog ohne eingebautes Token.

---

## Tech-Stack und Architektur

| Schicht | Technologie |
| --- | --- |
| GUI / Bild | `eframe 0.29` / `egui 0.29`, `image 0.25`, `zune-jpeg`, `moxcms` |
| ML / Sensorik | YuNet + SFace/ArcFace, `ort 2.0.0-rc.10` (DirectML), `tract-onnx 0.23`, `nokhwa 0.10` |
| Medien / TV / Netz | `mpv`, `wry 0.57.3` + `tao 0.37.3` (WebView2), `ureq 2`, `serde`, `sha2` |
| OS / Mobil | `tray-icon 0.26`, `global-hotkey 0.6`, `rfd 0.14`, `windows 0.62`, `winit 0.30`, `jni 0.22` |

```mermaid
flowchart TB
    subgraph L0["L0 Basis (schlank, schnelles .rmeta)"]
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
        subgraph Aurora["Aurora-Remote-Stack (feature: remote)"]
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

    subgraph L2["L2 UI-Seiten & Ziel-Shells"]
        PAGES["wp-ui-pages (reine egui-Seiten)"]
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

### Warum in Crates aufteilen — Cargo Workspace Multi-Crate-Parallelität

**Warum Cargo Workspace Multi-Crate-Parallelität (gängigster Ansatz, höchster ROI):** Die Parallelisierungs- und Inkremental-Cache-Einheit von Cargo ist das **Crate**, nicht die einzelne `.rs`-Datei. Innerhalb eines Crates laufen Type-Checking, Borrow-Checking und Proc-Macro-Expansion single-threaded, und eine einzige geänderte Zeile invalidiert das gesamte Crate. Mit einem breiten, flachen DAG-Workspace kompiliert Cargo alle unabhängigen nachgelagerten Crates parallel auf allen CPU-Kernen, sobald ein schlankes Basis-Crate sein `.rmeta` ausgibt (ohne auf LLVM-Codegen zu warten). Zusammen mit `default-members`, `[target.'cfg(...)'.dependencies]`, optionalen Features und abgestuften Profilen (`[profile.dev]` mit `debug = "line-tables-only"` + voroptimierten Dependencies, `[profile.release-fast]`, `[profile.release]` mit `lto = "thin"` / thin LTO) beschleunigt dies sowohl inkrementelle als auch vollständige Builds erheblich.

**Warum `wallpaper-rs` in genau diese 17 Crates aufgeteilt ist:** Beseitigt den früheren ~1,98 MB-Monolithen (`application.rs` ~700 KB mit 5 schweren Domänen) und verhindert das doppelte Linken der Android-`cdylib` bei jedem Desktop-`bin`-Build.

```mermaid
flowchart BT
    subgraph L0["L0: Schlanke Basis (.rmeta in 1–2s)"]
        wp_domain["wp-domain<br/>Domänenmodelle"]
        wp_ui_kit["wp-ui-kit<br/>Theme-Widgets"]
        aurora_proto["aurora-proto<br/>Protokoll"]
        aurora_client_core["aurora-client-core<br/>Client-Kern"]
    end

    subgraph L1["L1: Parallele Engines (schwere Deps isoliert)"]
        wp_infra_platform["wp-infra-platform<br/>windows / gtk / objc"]
        wp_engine_wallpaper["wp-engine-wallpaper<br/>ureq / image"]
        wp_engine_sense["wp-engine-sense<br/>tract-onnx / ort / nokhwa<br/>opt: sense"]
        wp_engine_peripherals["wp-engine-peripherals<br/>Aura / ATK / EM915 HID<br/>opt: peripherals"]
        wp_engine_live["wp-engine-live<br/>wry / tao WebView2<br/>opt: live"]

        subgraph L1R["L1R: Paralleler Aurora-Stack (opt feature: remote)"]
            aurora_p2p["aurora-p2p<br/>quinn"]
            aurora_video["aurora-video<br/>wgpu / mozjpeg"]
            aurora_viewer["aurora-viewer<br/>Remote-Viewer"]
            aurora_host["aurora-host<br/>xcap / enigo"]
            wp_engine_remote["wp-engine-remote<br/>Remote-Engine"]
        end
    end

    subgraph L2["L2: Reine UI und Ziel-Shells"]
        wp_ui_pages["wp-ui-pages<br/>reine egui-Seiten"]
        wallpaper_app["wallpaper-app<br/>bin: wallpaper-rs<br/>default-members / ohne cdylib"]
        wallpaper_android["wallpaper-android<br/>cdylib: libwallpaper_rs.so<br/>ohne remote"]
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

| Schicht / Crates | Isolierte schwere Deps / Entkopplungsgrenze | Build- & Wartungsvorteil |
| --- | --- | --- |
| **Schlanke L0-Basis**: `wp-domain`, `wp-ui-kit`, `aurora-proto`, `aurora-client-core` | Keine schweren OS-/Netzwerk-Deps | Emittiert `.rmeta` in 1–2 s; bricht umgekehrte Config→Service-/Android-JNI-Deps |
| **Parallele L1**: `wp-infra-platform` | `windows` / `gtk` / `objc` / Tray / Hotkey | Plattform-Deps auf ein Crate begrenzt |
| `wp-engine-wallpaper` | `ureq` / `image` / statische & Live-Wallpaper | Unabhängiges inkrementelles Bauen |
| `wp-engine-sense` | `tract-onnx` / `ort` DirectML / `nokhwa` | Schwerer ML-Stack hinter Feature `sense` |
| `wp-engine-peripherals` | Aura COM / ATK / EM915 HID / Medien | Peripherie & Medien hinter Feature `peripherals` |
| `wp-engine-live` | `wry` / `tao` WebView2 | WebView2 hinter Feature `live` |
| Aurora-Remote-Stack: `aurora-p2p`, `aurora-video`, `aurora-viewer`, `aurora-host`, `wp-engine-remote` | `quinn` / `wgpu` / `mozjpeg` / `xcap` / `enigo` | Alle 7 Remote-Crates (inkl. L0) über `remote` abschaltbar |
| `wp-ui-pages` | Nur `wp-domain`, `wp-ui-kit`, opt. `wp-engine-remote` und `eframe`/`egui` | Reine `egui`-Seiten, entkoppelt von den 5 übrigen Backend-Engines |
| **Ziel-Shells**: `wallpaper-app` / `wallpaper-android` | Reines Desktop-`bin` (ohne `cdylib`) / eigenständige `cdylib` (`libwallpaper_rs.so`) | Desktop nutzt `sense`/`peripherals`/`live`/`remote`; Android ohne `remote` |

**Inkrementelle & Cross-Target-Vorteile:**
- Änderungen an UI/Seiten kompilieren die Backend-Engines nicht neu.
- `--no-default-features` überspringt ONNX, WebView2, HID und den `remote`-Stack.
- Der Standard-Desktop-Build (`default-members`) überspringt die Android-`cdylib`.
- Android-APK-Builds überspringen den `remote`-Stack vollständig.

---

## GUI-Übersicht

Zweistufige Seitenleiste auf dem Desktop; unter `900pt` Wechsel auf untere Navigationsleiste.

| Bibliothek | Diashow |
| --- | --- |
| ![Bibliothek](assets/screenshot-library.png) | ![Diashow](assets/screenshot-slideshow.png) |

| Musik | Video |
| --- | --- |
| ![Musik](assets/screenshot-music.png) | ![Video](assets/screenshot-video.png) |

| Gesichtserkennung | Beleuchtung Aura Sync |
| --- | --- |
| ![Erkennung](assets/screenshot-sense.png) | ![Beleuchtung](assets/screenshot-lighting.png) |

| Allgemeine Einstellungen | Wallpaper-Einstellungen |
| --- | --- |
| ![Einstellungen](assets/screenshot-settings.png) | ![Wallpaper-Einstellungen](assets/screenshot-settings-wallpaper.png) |

---

## Unterstützte Plattformen

| Plattform | Status | Umsetzung |
| --- | --- | --- |
| Windows x64 | ✅ Verifiziert | `SystemParametersInfoW` + Registry; Host + `mpv` bei Bedarf |
| macOS (Universal) | ✅ Quellcode & CI | `osascript`; `kCGDesktopWindowLevel` + System-`mpv` |
| Linux / Ubuntu (x64) | ✅ Quellcode & CI | `gsettings` / `feh`; X11 + `mpv` (kein Wayland) |
| Android | ✅ Verifiziert | `WallpaperManager` + `VideoWallpaperService` + `BootReceiver` |
| iOS / iPadOS | 🧩 Unsigniertes IPA | `WallpaperStudio-unsigned.ipa` (Signierung nötig) |

> Die Windows-Einzel-EXE enthält kein mpv, WebView2, ONNX Runtime, DirectML oder VC++. Siehe `THIRD-PARTY-NOTICES.md`.

---

## Kompilieren

Erfordert Rust **1.85+** (`edition = "2021"`).

```bash
cargo build --release                        # Vollständig
cargo build --release --no-default-features  # Minimal
```

Android: [MOBILE.md](MOBILE.md); iOS: [ios/README.md](ios/README.md) & [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md).

---

## Vorgefertigte Artefakte / Multi-Plattform

[Neuestes Release](https://github.com/shuying-code/wallpaper-rs/releases/latest): Windows, macOS, Linux, Android `.apk` und unsigniertes iOS-IPA. Einheitlicher Workflow: [`.github/workflows/release.yml`](.github/workflows/release.yml) (`Release Build`).

```bash
docker pull ghcr.io/shuying-code/wallpaper-rs:latest
docker run --rm ghcr.io/shuying-code/wallpaper-rs:latest --selftest
```

---

## Nutzung

1. In der **Online-Bibliothek** suchen, herunterladen oder anwenden.
2. In der **lokalen Bibliothek** Ordner wählen und Vorschaubild klicken.
3. **Diashow** unterstützt Videos. Tasten: `←`/`→`, `Ctrl+Alt+W`, Live-TV beenden `Esc`/`Ctrl+Q`. Siehe [docs/用户操作手册.en.md](docs/用户操作手册.en.md).

---

## Konfiguration

Umgebungsvariablen: `WALLPAPER_MPV`, `WALLPAPER_MPV_LOG` / `WP_MPV_LOG`, `ORT_DYLIB_PATH`, `WALLPAPER_WEBVIEW_DATA_DIR`, `WALLPAPER_UI_STYLE`, `WALLPAPER_REPORT_TOKEN`, `WALLPAPER_REPORT_NO_SUBMIT`, `WALLPAPER_RS_AUTOSTART`, `WP_SHOT_*`, `WP_FACE_TEST_IMAGE`.

---

## Arbeits- und Datenverzeichnisse

| Plattform | Konfigurationspfad |
| --- | --- |
| Windows | `%APPDATA%\wallpaper-rs\config.json` |
| macOS | `~/Library/Application Support/wallpaper-rs/config.json` |
| Linux | `$XDG_CONFIG_HOME/wallpaper-rs/config.json` |

Weitere Windows-Pfade: `%LOCALAPPDATA%\wallpaper-rs\mpv-runtime\<Version>`, `runtimes\onnxruntime-directml\1.22.0-dml1.15.4`, `webview2`, `%APPDATA%\wallpaper-rs\faces\`, `armoury\keyboard\*.json`, `live_posters\`, `lock_posters\`, `logs\report.log`.

---

## API-Übersicht (CLI & Datenquellen)

CLI: `--selftest`, `--version`/`-V`, `--getwp`, `--managers`, `--apply <PATH>`, `--shots <DIR>`.
Quellen: Bing 4K, Netbian, MoeWalls, MotionBGs, Migu/QQMP3/Gequbao, TV (64 Kanäle, 51 frei), Aura COM / Fan Xpert, ATK YOGO75 PRO HID, Dareu EM915 HID.

---

## Projektstruktur

```text
wallpaper-rs/
├─ Cargo.toml                     # 17-Crate Workspace (default-members: crates/wallpaper-app)
├─ README.md                      # + 9 Übersetzungen
├─ crates/                        # wp-domain / wp-ui-kit / aurora-proto / aurora-client-core / wp-infra-platform / wp-engine-wallpaper / wp-engine-sense / wp-engine-peripherals / wp-engine-live / aurora-p2p / aurora-video / aurora-viewer / aurora-host / wp-engine-remote / wp-ui-pages / wallpaper-app / wallpaper-android
├─ ios/  packaging/  assets/  tests/  docs/
├─ Dockerfile  .github/workflows/release.yml
└─ CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md / MOBILE.md / LICENSE
```

---

## Verifizierung

- `wallpaper-rs --selftest` prüft Konfiguration und Bilddecoder (Exit-Code `0`).
- Docker führt standardmäßig `--selftest` aus.
- `--shots ./shots` prüft das Layout auf verschiedenen Auflösungen.

---

## FAQ

- **Fehlt `mpv` oder `onnxruntime.dll`?** Unter Windows erfolgt automatischer Download bei Erstnutzung (CPU-Fallback).
- **Keine Kamera angeschlossen?** Keine Erkennung und keine Inaktivitätssperre.
- **Vollständig beenden?** Rechtsklick auf Tray-Symbol → Beenden.

---

## Probleme melden (Issues)

<https://github.com/shuying-code/wallpaper-rs/issues/new/choose> (siehe [docs/FEEDBACK.md](docs/FEEDBACK.md)).

---

## Änderungsübersicht

- **Paralleler 17-Crate Cargo Workspace** mit den 7 Aurora-Remote-Crates (`aurora-proto`, `aurora-p2p`, `aurora-client-core`, `aurora-video`, `aurora-viewer`, `aurora-host`, `wp-engine-remote`) und optionalen Features `sense`, `peripherals`, `live`, `remote`.
- **Einheitlicher Workflow** [`.github/workflows/release.yml`](.github/workflows/release.yml) (`Release Build`) und `SHA256SUMS.txt`.
- **Chinesische Zeilenkommentare** im Rust-Code und Aurora Glass v3. Siehe [CHANGELOG.md](CHANGELOG.md).

---

## Dokumentation

| Datei | Inhalt |
| --- | --- |
| [docs/用户操作手册.md](docs/用户操作手册.md) | Handbuch (ZH) |
| [docs/用户操作手册.en.md](docs/用户操作手册.en.md) | Handbuch (EN) |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | Feedback-Leitfaden |
| [docs/README.md](docs/README.md) | Index |
| [MOBILE.md](MOBILE.md) | Android-Build |
| [ios/README.md](ios/README.md) | iOS-Projekt |
| [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) | Windows-Sideload |
| [CHANGELOG.md](CHANGELOG.md) | Änderungsprotokoll |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Mitwirken |
| [SECURITY.md](SECURITY.md) | Sicherheit |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | Verhaltenskodex |

---

## Lizenz

[MIT](LICENSE) © shuying-code
