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
- **Paralleler 10-Crate Cargo Workspace**: optionale Features `sense`, `peripherals`, `live`.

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
    DOM["wp-domain"] --> KIT["wp-ui-kit"]
    DOM --> INF["wp-infra-platform"]
    DOM --> EW["wp-engine-wallpaper"]
    DOM --> ES["wp-engine-sense (opt)"]
    DOM --> EP["wp-engine-peripherals (opt)"]
    DOM --> EL["wp-engine-live (opt)"]
    KIT --> PAGES["wp-ui-pages"]
    EW --> PAGES
    ES -.-> PAGES
    EP -.-> PAGES
    EL -.-> PAGES
    PAGES --> APP["wallpaper-app (wallpaper-rs)"]
    INF --> APP
    PAGES --> AND["wallpaper-android (cdylib)"]
    INF --> AND
```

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
├─ Cargo.toml                     # 10-Crate Workspace
├─ README.md                      # + 9 Übersetzungen
├─ crates/                        # wp-domain / ui-kit / infra-platform / engine-wallpaper / sense / peripherals / live / ui-pages / wallpaper-app / wallpaper-android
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

- **Paralleler 10-Crate Cargo Workspace** mit optionalen Features.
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
