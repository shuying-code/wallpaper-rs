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
- **Cargo Workspace paralelo de 17 crates**: base, plataforma, 4 motores de dominio, 7 crates integrados de escritorio remoto Aurora (`aurora-proto`, `aurora-p2p`, `aurora-client-core`, `aurora-video`, `aurora-viewer`, `aurora-host`, `wp-engine-remote`), más `wp-ui-pages`, `wallpaper-app` y `wallpaper-android`, con features opcionales `sense`, `peripherals`, `live`, `remote`.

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
    subgraph L0["L0 Base (ligero, .rmeta rápido)"]
        DOM["wp-domain"]
        KIT["wp-ui-kit"]
        APROTO["aurora-proto"]
        ACCORE["aurora-client-core"]
        KIT --> DOM
    end

    subgraph L1["L1 Plataforma y motores paralelos"]
        INF["wp-infra-platform"]
        EW["wp-engine-wallpaper"]
        ES["wp-engine-sense (opt)"]
        EP["wp-engine-peripherals (opt)"]
        EL["wp-engine-live (opt)"]
        subgraph Aurora["Substack remoto Aurora (feature: remote)"]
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

    subgraph L2["L2 Páginas UI y shells destino"]
        PAGES["wp-ui-pages (páginas egui puras)"]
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
        AND -.->|"live (sin remote)"| EL
    end
```

### Por qué dividir por Crate — paralelismo multi-crate con Cargo Workspace

**Por qué paralelismo multi-crate en Cargo Workspace (más común y mayor ROI):** La unidad de paralelismo y caché incremental en Cargo es el **Crate**, no el archivo `.rs`. Dentro de un único crate, la verificación de tipos, el borrow checker y la expansión de proc-macros son monohilo, y cambiar una línea invalida todo el crate. En un Workspace DAG ancho y plano, en cuanto un crate base ligero emite `.rmeta` (sin esperar a LLVM codegen), Cargo compila todos los crates dependientes independientes en paralelo usando todos los núcleos de la CPU. Junto con `default-members`, `[target.'cfg(...)'.dependencies]`, features opcionales y perfiles escalonados (`[profile.dev]` con `debug = "line-tables-only"` y deps optimizadas, `[profile.release-fast]`, `[profile.release]` con `lto = "thin"` / thin LTO), el tiempo de compilación cae drásticamente.

**Por qué `wallpaper-rs` se divide en estos 17 crates:** Elimina el antiguo monolito de ~1.98 MB (`application.rs` ~700 KB con 5 dominios pesados) y evita enlazar `cdylib` dos veces en cada compilación `bin` de escritorio.

```mermaid
flowchart BT
    subgraph L0["L0: Base ligera (.rmeta en 1–2s)"]
        wp_domain["wp-domain<br/>modelos de dominio"]
        wp_ui_kit["wp-ui-kit<br/>widgets de tema"]
        aurora_proto["aurora-proto<br/>protocolo"]
        aurora_client_core["aurora-client-core<br/>núcleo cliente"]
    end

    subgraph L1["L1: Motores paralelos (deps pesadas aisladas)"]
        wp_infra_platform["wp-infra-platform<br/>windows / gtk / objc"]
        wp_engine_wallpaper["wp-engine-wallpaper<br/>ureq / image"]
        wp_engine_sense["wp-engine-sense<br/>tract-onnx / ort / nokhwa<br/>opt: sense"]
        wp_engine_peripherals["wp-engine-peripherals<br/>Aura / ATK / EM915 HID<br/>opt: peripherals"]
        wp_engine_live["wp-engine-live<br/>wry / tao WebView2<br/>opt: live"]

        subgraph L1R["L1R: Stack paralelo Aurora (opt feature: remote)"]
            aurora_p2p["aurora-p2p<br/>quinn"]
            aurora_video["aurora-video<br/>wgpu / mozjpeg"]
            aurora_viewer["aurora-viewer<br/>visor remoto"]
            aurora_host["aurora-host<br/>xcap / enigo"]
            wp_engine_remote["wp-engine-remote<br/>motor remoto"]
        end
    end

    subgraph L2["L2: UI pura y shells por destino"]
        wp_ui_pages["wp-ui-pages<br/>páginas egui puras"]
        wallpaper_app["wallpaper-app<br/>bin: wallpaper-rs<br/>default-members / sin cdylib"]
        wallpaper_android["wallpaper-android<br/>cdylib: libwallpaper_rs.so<br/>omite remote"]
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

| Capa / Crates | Dependencias pesadas aisladas o frontera de desacoplamiento | Beneficio de compilación y mantenimiento |
| --- | --- | --- |
| **L0 ligero**: `wp-domain`, `wp-ui-kit`, `aurora-proto`, `aurora-client-core` | Cero deps pesadas de SO/red | Emite `.rmeta` en 1–2 s; rompe dependencias inversas config → servicio / Android JNI |
| **L1 paralelo**: `wp-infra-platform` | `windows` / `gtk` / `objc` / bandeja / atajos | Deps de plataforma contenidas en un solo crate |
| `wp-engine-wallpaper` | `ureq` / `image` / fondos estáticos y en vivo | Compilación incremental independiente |
| `wp-engine-sense` | `tract-onnx` / `ort` DirectML / `nokhwa` | ML pesado aislado bajo la feature `sense` |
| `wp-engine-peripherals` | Aura COM / ATK / EM915 HID / multimedia | Periféricos y media aislados bajo `peripherals` |
| `wp-engine-live` | `wry` / `tao` WebView2 | WebView2 aislado bajo la feature `live` |
| Substack Aurora: `aurora-p2p`, `aurora-video`, `aurora-viewer`, `aurora-host`, `wp-engine-remote` | `quinn` / `wgpu` / `mozjpeg` / `xcap` / `enigo` | Los 7 crates remotos (incl. L0) se controlan con `remote` |
| `wp-ui-pages` | Solo depende de `wp-domain`, `wp-ui-kit`, `wp-engine-remote` opcional y `eframe`/`egui` | Páginas `egui` puras, desacopladas de los otros 5 motores |
| **Shells por destino**: `wallpaper-app` / `wallpaper-android` | `bin` puro de escritorio (sin `cdylib`) / `cdylib` independiente (`libwallpaper_rs.so`) | Escritorio habilita `sense`/`peripherals`/`live`/`remote`; Android omite `remote` |

**Ventajas incrementales y multiplataforma:**
- Editar UI/páginas no recompila los motores de backend.
- `--no-default-features` omite ONNX, WebView2, HID y el stack `remote`.
- La compilación predeterminada de escritorio (`default-members`) omite el `cdylib` de Android.
- La compilación del APK Android omite el stack remoto `remote`.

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
├─ Cargo.toml                     # Workspace de 17 crates (default-members: crates/wallpaper-app)
├─ README.md                      # + 9 traducciones
├─ crates/                        # wp-domain / wp-ui-kit / aurora-proto / aurora-client-core / wp-infra-platform / wp-engine-wallpaper / wp-engine-sense / wp-engine-peripherals / wp-engine-live / aurora-p2p / aurora-video / aurora-viewer / aurora-host / wp-engine-remote / wp-ui-pages / wallpaper-app / wallpaper-android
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

- **Cargo Workspace paralelo de 17 crates** con los 7 crates remotos Aurora (`aurora-proto`, `aurora-p2p`, `aurora-client-core`, `aurora-video`, `aurora-viewer`, `aurora-host`, `wp-engine-remote`) y features opcionales `sense`, `peripherals`, `live`, `remote`.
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
