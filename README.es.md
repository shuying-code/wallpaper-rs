# wallpaper-rs

<p align="center">🌐 <b>语言 / Language</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

Aplicación multiplataforma de **fondos de pantalla y estación integrada** escrita en **Rust + egui/eframe** (Windows / macOS / Linux / Android). Una sola interfaz reúne **fondo fijo**, **presentación**, **fondos en vivo (vídeo)**, **biblioteca musical local y en línea**, **vídeo local y TV en directo**, **control de periféricos LED/HID** y **reconocimiento facial local**. Abre la **Biblioteca en línea** por defecto; **sin cuenta, suscripción ni telemetría.** La TV en directo utiliza páginas oficiales y puede requerir inicio de sesión.

<p>
  <img alt="Release Build" src="https://github.com/shuying-code/wallpaper-rs/actions/workflows/release.yml/badge.svg">
  <img alt="Rust" src="https://img.shields.io/badge/rust-1.85%2B-orange">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux%20%7C%20Android%20%7C%20iOS-2f6fed">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green">
  <img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/wallpaper-rs?display_name=tag">
  <img alt="Downloads" src="https://img.shields.io/github/downloads/shuying-code/wallpaper-rs/total?color=green">
</p>

<p align="center"><img src="assets/screenshot-online.png" width="100%" alt="Biblioteca en línea"></p>
<p align="center"><img src="assets/screenshot-library.png" width="49%" alt="Biblioteca"> <img src="assets/screenshot-slideshow.png" width="49%" alt="Presentación"></p>

---

## Por qué elegir wallpaper-rs

- **Nativo y ligero, sin Electron**: Rust + egui/eframe con fuentes CJK integradas; WebView2/mpv solo bajo demanda en Windows.
- **5 secciones integradas**: Fondos, Música, Vídeo, Hardware y Reconocimiento facial con diseño adaptable.
- **Privacidad local**: sin cuentas ni telemetría; vectores faciales solo en el equipo; sin cámara no se bloquea por inactividad.
- **Cargo Workspace paralelo de 10 crates**: features opcionales `sense`, `peripherals`, `live`.

---

## Funciones

- **Aurora Glass v3**: temas oscuro/claro, intensidad de cristal, movimiento reducido y Mica en Windows 11 22H2+.
- **Biblioteca en línea**: Bing 4K (`bing.ioliu.cn`), Netbian, MoeWalls y MotionBGs — búsqueda unificada, favoritos, descarga original/MP4 y aplicación directa.
- **Fondos en vivo (Windows / macOS / Linux-X11 / Android)**: ventana anfitriona bajo los iconos + `mpv` (Android usa `VideoWallpaperService` + OpenGL). **mpv no está incluido** (Windows lo descarga automáticamente).
- **Biblioteca local y presentación**: álbumes por carpeta, paginación de 48, vídeos mezclados en presentación, Fill/Fit/Stretch/Center/Tile.
- **Música, vídeo y TV en directo**: música local (hasta 4000 pistas) + biblioteca en línea independiente (Migu/QQMP3/Gequbao); vídeo local; catálogo TV de 64 canales (51 gratuitos) sin evadir DRM.
- **Hardware (Windows)**: ASUS Aura COM, Fan Xpert (solo lectura + UAC), ATK YOGO75 PRO HID (`373B:119B`, respaldo automático), Dareu EM915 HID (`260D:1010`).
- **Reconocimiento facial local**: YuNet integrado + SFace 128D / ArcFace 512D; ONNX Runtime DirectML con respaldo `tract-onnx` CPU; 5 poses, fusión multiframe e interruptor maestro.
- **Integración y watchdog**: inicio automático, bandeja del sistema, `Ctrl+Alt+W`, `←`/`→`, Bing diario, pantalla de bloqueo y watchdog sin token integrado.

---

## Stack tecnológico y arquitectura

| Capa | Tecnología |
| --- | --- |
| GUI / imagen | `eframe 0.29` / `egui 0.29`, `image 0.25`, `zune-jpeg`, `moxcms` |
| ML / detección | YuNet + SFace/ArcFace, `ort 2.0.0-rc.10` (DirectML), `tract-onnx 0.23`, `nokhwa 0.10` |
| Media / TV / red | `mpv`, `wry 0.57.3` + `tao 0.37.3` (WebView2), `ureq 2`, `serde`, `sha2` |
| SO / móvil | `tray-icon 0.26`, `global-hotkey 0.6`, `rfd 0.14`, `windows 0.62`, `winit 0.30`, `jni 0.22` |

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

## Interfaz gráfica (GUI)

Barra lateral de dos niveles en escritorio; en ventanas `< 900pt` cambia a barra inferior.

| Biblioteca | Presentación |
| --- | --- |
| ![Biblioteca](assets/screenshot-library.png) | ![Presentación](assets/screenshot-slideshow.png) |

| Música | Vídeo |
| --- | --- |
| ![Música](assets/screenshot-music.png) | ![Vídeo](assets/screenshot-video.png) |

| Detección facial | Iluminación Aura Sync |
| --- | --- |
| ![Detección](assets/screenshot-sense.png) | ![Iluminación](assets/screenshot-lighting.png) |

| Ajustes generales | Ajustes de fondo |
| --- | --- |
| ![Ajustes](assets/screenshot-settings.png) | ![Ajustes de fondo](assets/screenshot-settings-wallpaper.png) |

---

## Plataformas soportadas

| Plataforma | Estado | Implementación |
| --- | --- | --- |
| Windows x64 | ✅ Verificado | `SystemParametersInfoW` + registro; host + `mpv` bajo demanda |
| macOS (Universal) | ✅ Código y CI | `osascript`; `kCGDesktopWindowLevel` + `mpv` del sistema |
| Linux / Ubuntu (x64) | ✅ Código y CI | `gsettings` / `feh`; X11 + `mpv` (sin Wayland) |
| Android | ✅ Verificado | `WallpaperManager` + `VideoWallpaperService` + `BootReceiver` |
| iOS / iPadOS | 🧩 IPA sin firmar | `WallpaperStudio-unsigned.ipa` (requiere firma) |

> El exe portátil único de Windows no incluye mpv, WebView2, ONNX Runtime, DirectML ni VC++. Véase `THIRD-PARTY-NOTICES.md`.

---

## Compilación

Requiere Rust **1.85+** (`edition = "2021"`).

```bash
cargo build --release                        # Completa
cargo build --release --no-default-features  # Mínima
```

Android: [MOBILE.md](MOBILE.md); iOS: [ios/README.md](ios/README.md) y [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md).

---

## Artefactos precompilados / multiplataforma

[Último Release](https://github.com/shuying-code/wallpaper-rs/releases/latest): Windows, macOS, Linux, Android `.apk` e iOS IPA sin firmar. Workflow unificado: [`.github/workflows/release.yml`](.github/workflows/release.yml) (`Release Build`).

```bash
docker pull ghcr.io/shuying-code/wallpaper-rs:latest
docker run --rm ghcr.io/shuying-code/wallpaper-rs:latest --selftest
```

---

## Uso

1. En **Biblioteca en línea**, busca, descarga o aplica fondos estáticos/en vivo.
2. En **Biblioteca local**, elige una carpeta y pulsa una miniatura.
3. En **Presentación**, mezcla imágenes y vídeos. Atajos: `←`/`→`, `Ctrl+Alt+W`, salir de TV `Esc`/`Ctrl+Q`. Véase [docs/用户操作手册.en.md](docs/用户操作手册.en.md).

---

## Configuración

Variables: `WALLPAPER_MPV`, `WALLPAPER_MPV_LOG` / `WP_MPV_LOG`, `ORT_DYLIB_PATH`, `WALLPAPER_WEBVIEW_DATA_DIR`, `WALLPAPER_UI_STYLE`, `WALLPAPER_REPORT_TOKEN`, `WALLPAPER_REPORT_NO_SUBMIT`, `WALLPAPER_RS_AUTOSTART`, `WP_SHOT_*`, `WP_FACE_TEST_IMAGE`.

---

## Directorios de datos

| Plataforma | Ruta de configuración |
| --- | --- |
| Windows | `%APPDATA%\wallpaper-rs\config.json` |
| macOS | `~/Library/Application Support/wallpaper-rs/config.json` |
| Linux | `$XDG_CONFIG_HOME/wallpaper-rs/config.json` |

Rutas adicionales en Windows: `%LOCALAPPDATA%\wallpaper-rs\mpv-runtime\<versión>`, `runtimes\onnxruntime-directml\1.22.0-dml1.15.4`, `webview2`, `%APPDATA%\wallpaper-rs\faces\`, `armoury\keyboard\*.json`, `live_posters\`, `lock_posters\`, `logs\report.log`.

---

## Resumen de API (CLI y fuentes)

CLI: `--selftest`, `--version`/`-V`, `--getwp`, `--managers`, `--apply <PATH>`, `--shots <DIR>`.
Fuentes: Bing 4K, Netbian, MoeWalls, MotionBGs, Migu/QQMP3/Gequbao, TV (64 canales, 51 gratis), Aura COM / Fan Xpert, ATK YOGO75 PRO HID, Dareu EM915 HID.

---

## Estructura del proyecto

```text
wallpaper-rs/
├─ Cargo.toml                     # Workspace de 10 crates
├─ README.md                      # + 9 traducciones
├─ crates/                        # wp-domain / ui-kit / infra-platform / engine-wallpaper / sense / peripherals / live / ui-pages / wallpaper-app / wallpaper-android
├─ ios/  packaging/  assets/  tests/  docs/
├─ Dockerfile  .github/workflows/release.yml
└─ CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md / MOBILE.md / LICENSE
```

---

## Verificación

- `wallpaper-rs --selftest` valida serialización y decodificador (código `0`).
- Docker ejecuta `--selftest` por defecto.
- `--shots ./shots` comprueba la adaptación en múltiples resoluciones.

---

## Preguntas frecuentes (FAQ)

- **¿Falta `mpv` u `onnxruntime.dll`?** En Windows se descargan automáticamente al primer uso (con respaldo CPU).
- **¿Sin cámara se bloquea?** No; la detección no se activa ni usa inactividad.
- **¿Cómo salir completamente?** Clic derecho en el icono de bandeja → Salir.

---

## Incidencias y feedback (Issues)

<https://github.com/shuying-code/wallpaper-rs/issues/new/choose> (lee [docs/FEEDBACK.md](docs/FEEDBACK.md)).

---

## Resumen de cambios

- **Cargo Workspace paralelo de 10 crates** con features opcionales.
- **Workflow unificado** [`.github/workflows/release.yml`](.github/workflows/release.yml) (`Release Build`) y `SHA256SUMS.txt`.
- **Comentarios en chino** en Rust y tema Aurora Glass v3. Véase [CHANGELOG.md](CHANGELOG.md).

---

## Documentación

| Archivo | Descripción |
| --- | --- |
| [docs/用户操作手册.md](docs/用户操作手册.md) | Manual (ZH) |
| [docs/用户操作手册.en.md](docs/用户操作手册.en.md) | Manual (EN) |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | Guía de feedback |
| [docs/README.md](docs/README.md) | Índice |
| [MOBILE.md](MOBILE.md) | Compilación Android |
| [ios/README.md](ios/README.md) | Proyecto iOS |
| [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) | Sideload desde Windows |
| [CHANGELOG.md](CHANGELOG.md) | Historial |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Contribuir |
| [SECURITY.md](SECURITY.md) | Seguridad |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | Conducta |

---

## Licencia

[MIT](LICENSE) © shuying-code
