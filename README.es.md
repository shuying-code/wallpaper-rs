<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="wallpaper-rs" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <h1>wallpaper-rs</h1>

  <p><b>Fondos de escritorio multiplataforma y entorno multidominio · Rust + egui/eframe · Cero Electron</b><br />
  Una sola interfaz nativa con fondos estáticos/dinámicos, música en línea, TV en vivo, iluminación de periféricos y detección facial local.</p>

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
    <a href="#highlights"><b>Destacados</b></a> ·
    <a href="#preview"><b>Vista previa</b></a> ·
    <a href="#architecture"><b>Arquitectura</b></a> ·
    <a href="#quick-start"><b>Inicio rápido</b></a> ·
    <a href="#features"><b>Funciones</b></a> ·
    <a href="#config"><b>Configuración</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#community"><b>Comentarios</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/wallpaper-rs/releases/latest">📥 Descargar</a> ·
    <a href="https://github.com/shuying-code/wallpaper-rs/issues/new/choose">🐛 Reportar error</a> ·
    <a href="docs/用户操作手册.md">📖 Manual</a> ·
    <a href="CHANGELOG.md">📜 Cambios</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 Tabla de contenidos</kbd></summary>
  <ul>
  <li><a href="#highlights">Destacados</a></li>
  <li><a href="#preview">Vista previa</a></li>
  <li><a href="#architecture">Arquitectura</a></li>
  <li><a href="#quick-start">Inicio rápido</a></li>
  <li><a href="#features">Funciones</a></li>
  <li><a href="#config">Configuración</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#community">Comentarios</a></li>
  <li><a href="#contributors-trends">Colaboradores y tendencias</a></li>
  </ul>
</details>

---

> [!TIP]
> **Local-First · Sin cuenta · Sin suscripción · Cero telemetría**  
> Se abre en la biblioteca en línea de fondos por defecto. Los vectores faciales y miniaturas se guardan solo localmente; sin cámara nunca se activa el bloqueo por inactividad. El supervisor de errores no incluye tokens integrados. La TV en vivo carga páginas oficiales que pueden pedir inicio de sesión.

---

<a id="highlights"></a>

## ✨ Puntos destacados

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>🌌 Interfaz Aurora Glass v3</h3>
      <p>Temas oscuro «Cabina espacial» y claro «Cristal lunar», con Mica en Win11, niveles de vidrio y movimiento reducido. Navegación adaptativa en Rust puro + <code>egui</code>, cero Electron.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🖼️ Fondos estáticos y dinámicos</h3>
      <p>Agrupa Bing Daily 4K, Netbian, MoeWalls y MotionBGs con búsqueda unificada. Reproduce fondos de vídeo bajo los iconos con host propio + <code>mpv</code> (Win / macOS / Linux-X11) y <code>VideoWallpaperService</code> en Android.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🎵 Música · Vídeo · 51 canales de TV</h3>
      <p>Biblioteca local + música gratuita en línea (Migu, Mitu y Gequbao) con instancia <code>mpv</code> aislada. En Windows ofrece 51 canales gratuitos mediante WebView2 oculto + <code>mpv</code> nativo.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🎮 Iluminación y periféricos (Windows)</h3>
      <p>ASUS Aura COM y Fan Xpert (solo lectura + elevación UAC). Control HID directo para teclado <b>ATK YOGO75 PRO</b> (8 pestañas + macros) y ratón <b>Dareu EM915</b> (6 niveles DPI / luz / 7 teclas).</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🧠 Reconocimiento facial dual local</h3>
      <p>Detector <b>YuNet</b> integrado + fusión multifotograma con <b>SFace 128-d</b> y <b>ArcFace 512-d</b>. Windows prioriza ONNX Runtime DirectML GPU y cae a <code>tract-onnx</code> CPU puro.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🧱 Workspace paralelo de 17 crates</h3>
      <p>DAG plano dividido en base, plataforma, fondos, detección, periféricos, TV y 7 crates de escritorio remoto Aurora. Features opcionales <code>sense</code> / <code>peripherals</code> / <code>live</code> / <code>remote</code> para compilar rápido.</p>
    </td>
  </tr>
</table>

---

<a id="preview"></a>

## 🖼️ Vista previa

<div align="center">
  <img src="assets/screenshot-online.png" width="100%" alt="Biblioteca de fondos en línea — Aurora Glass" />
  <br /><sub><b>Biblioteca en línea (inicio)</b> · Búsqueda unificada, vista previa y aplicación de fondos estáticos y en vivo</sub>
</div>

<br />

<table>
  <tr>
    <td width="50%" align="center">
      <img src="assets/screenshot-library.png" width="100%" alt="Biblioteca local" />
      <br /><sub><b>Biblioteca local</b> · Álbumes por carpeta y paginación diferida</sub>
    </td>
    <td width="50%" align="center">
      <img src="assets/screenshot-slideshow.png" width="100%" alt="Presentación y fondos en vivo" />
      <br /><sub><b>Presentación · Fondos en vivo</b> · Vídeos con caché de pósters sin parpadeo</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="assets/screenshot-lighting.png" width="100%" alt="Iluminación y Aura Sync" />
      <br /><sub><b>Hardware</b> · Iluminación &amp; Aura Sync / periféricos</sub>
    </td>
    <td width="50%" align="center">
      <img src="assets/screenshot-sense.png" width="100%" alt="Detección facial local" />
      <br /><sub><b>Detección inteligente</b> · Reconocimiento dual local y políticas de bloqueo</sub>
    </td>
  </tr>
</table>

<details>
<summary><b>📸 Ver más capturas (Música / Vídeo / Ajustes / Móvil)</b></summary>

<br />

| Reproductor de música | Reproductor de vídeo |
| :---: | :---: |
| ![Música](assets/screenshot-music.png) | ![Vídeo](assets/screenshot-video.png) |

| Ajustes generales | Ajustes de fondo |
| :---: | :---: |
| ![Ajustes generales](assets/screenshot-settings.png) | ![Ajustes de fondo](assets/screenshot-settings-wallpaper.png) |

| Móvil · Biblioteca | Móvil · Música | Móvil · Ajustes |
| :---: | :---: | :---: |
| ![Móvil biblioteca](assets/screenshot-mobile-library.png) | ![Móvil música](assets/screenshot-mobile-music.png) | ![Móvil ajustes](assets/screenshot-mobile-settings.png) |

</details>

---

<a id="architecture"></a>

## 🏗️ Arquitectura

**Workspace paralelo de 17 crates**

```mermaid
flowchart TB
    subgraph L0["L0 Base (.rmeta rápido)"]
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
        subgraph Aurora["Subpila Aurora (feature: remote)"]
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

    subgraph L2["L2 Páginas y puntos de entrada"]
        PAGES["wp-ui-pages (egui puro)"]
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

### Tecnologías principales

| Capa | Tecnología |
| --- | --- |
| GUI | `eframe 0.29` / `egui 0.29` (`glow` + fuentes CJK integradas, Aurora Glass v3) |
| Imagen | `image 0.25`, `zune-jpeg`, `moxcms` (`opt-level = 3` en release) |
| Inferencia | YuNet integrado + SFace / ArcFace; Windows `ort 2.0.0-rc.10` (DirectML), fallback `tract-onnx 0.23` CPU |
| Cámara / Media / TV | `nokhwa 0.10`, `mpv` externo (JSON IPC / `--wid`), Windows `wry 0.57.3` + `tao 0.37.3` |
| Red / Datos | `ureq 2`, `serde` / `serde_json`, `sha2 0.10`, `url 2`, `semver 1` |
| Sistema | `tray-icon 0.26`, `global-hotkey 0.6`, `rfd 0.14`, `windows 0.62` / `winreg 0.52`, `objc 0.2`, `gtk 0.18` |
| Móvil | `winit 0.30` (`android-native-activity`), `jni 0.22`, `android_logger`, `ios/` (XcodeGen) |

<details>
<summary><b>🧩 Detalles del diseño de 17 crates y estructura de carpetas</b></summary>

Cargo paraleliza y cachea por **crate**. Un DAG plano permite que todos los núcleos compilen los motores en paralelo en cuanto L0 genera `.rmeta`, evitando recompilar el backend al editar la UI y excluyendo `cdylib` de Android en compilaciones de escritorio.

```mermaid
flowchart BT
    subgraph L0["L0: Base ligera (1–2s .rmeta)"]
        wp_domain["wp-domain"]
        wp_ui_kit["wp-ui-kit"]
        aurora_proto["aurora-proto"]
        aurora_client_core["aurora-client-core"]
    end

    subgraph L1["L1: Motores paralelos"]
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

    subgraph L2["L2: UI y ejecutables"]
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
├─ README.md                      # Chino simplificado (y en / zh-TW / ja / ko / ru / es / fr / de / pt-BR)
├─ crates/
│  ├─ wp-domain/                  # L0: config, contratos, modelos, rutas, diagnóstico
│  ├─ wp-ui-kit/                  # L0: tema, widgets Aurora Glass, capturas
│  ├─ aurora-proto/               # L0: protocolo remoto
│  ├─ aurora-client-core/         # L0: núcleo cliente remoto
│  ├─ wp-infra-platform/          # L1: inicio automático, UAC, atajos, bandeja, Mica
│  ├─ wp-engine-wallpaper/        # L1: fondos estáticos/dinámicos, álbumes, proveedores
│  ├─ wp-engine-sense/            # L1: reconocimiento facial (feature: sense)
│  ├─ wp-engine-peripherals/      # L1: periféricos y multimedia (feature: peripherals)
│  ├─ wp-engine-live/             # L1: TV en vivo (feature: live)
│  ├─ aurora-p2p/                 # L1: transporte P2P (quinn)
│  ├─ aurora-video/               # L1: códec de vídeo (mozjpeg)
│  ├─ aurora-viewer/              # L1: visor remoto (wgpu)
│  ├─ aurora-host/                # L1: host remoto (xcap / enigo)
│  ├─ wp-engine-remote/           # L1: puente remoto (feature: remote)
│  ├─ wp-ui-pages/                # L2: páginas egui puras
│  ├─ wallpaper-app/              # L2: binario de escritorio y CLI
│  └─ wallpaper-android/          # L2: cdylib Android y JNI (sin remote)
├─ ios/ packaging/ assets/ tests/ docs/
├─ Dockerfile                     # Ejecuta --selftest por defecto
├─ .github/workflows/release.yml  # Publicación multiplataforma
└─ CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md / MOBILE.md / LICENSE
```

</details>

---

<a id="quick-start"></a>

## 🚀 Inicio rápido

### Descargas precompiladas (recomendado)

Visita el [último Release](https://github.com/shuying-code/wallpaper-rs/releases/latest):

| Plataforma | Portable | Instalador / Extras |
| --- | --- | --- |
| Windows (x64) | [.zip](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-windows-x64.zip) · [exe único](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-windows-x64.exe) | [setup.exe](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-windows-x64-setup.exe) · [modelos faciales offline](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-face-model-pack.zip) · [DirectML runtime](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-directml-runtime.zip) |
| macOS (Universal) | [.tar.gz](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-macos-universal.tar.gz) | [.dmg](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-macos-universal.dmg) |
| Linux / Ubuntu (x64) | [.tar.gz](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-linux-x64.tar.gz) | [.deb](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-linux-x64.deb) · [.AppImage](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-linux-x64.AppImage) |
| Android | — | [.apk](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-android-universal.apk) (arm64 / armv7 / x86_64) |
| iOS | — | `WallpaperStudio-unsigned.ipa` (sin firmar, requiere sideloading) |

### Compilar desde código y Docker

Requiere Rust **1.85+**. Features por defecto: `["sense", "peripherals", "live", "remote"]`.

```bash
# Compilación completa (target/release/wallpaper-rs[.exe])
cargo build --release

# Compilación mínima (sin detección facial / periféricos / TV / escritorio remoto)
cargo build --release --no-default-features

# Docker (--selftest por defecto)
docker pull ghcr.io/shuying-code/wallpaper-rs:latest
docker run --rm ghcr.io/shuying-code/wallpaper-rs:latest --selftest
```

> Dependencias Linux: `libxkbcommon-dev libgtk-3-dev libgl1-mesa-dev libayatana-appindicator3-dev libx11-dev libxi-dev libxrandr-dev libxcursor-dev libxinerama-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev`.  
> Compilación móvil: [MOBILE.md](MOBILE.md), [ios/README.md](ios/README.md), [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md).

### Primeros pasos

1. En la **Biblioteca en línea**, cambia entre estáticos y dinámicos; una palabra busca en todos los sitios a la vez.
2. En la **Biblioteca local**, elige una carpeta (agrupada en álbumes) y pulsa una miniatura para aplicarla.
3. En **Presentación**, elige intervalo y orden (admite vídeos locales).
4. Atajos: <kbd>←</kbd> / <kbd>→</kbd> anterior/siguiente, <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>W</kbd> mostrar/ocultar ventana, <kbd>Esc</kbd> / <kbd>Ctrl</kbd>+<kbd>Q</kbd> salir de TV.

---

<a id="platforms"></a>

## 💻 Plataformas compatibles

| Plataforma | Estado | Implementación |
| --- | --- | --- |
| Windows x64 | ✅ Verificado | `SystemParametersInfoW` + `Control Panel\Desktop`; **dinámico**: host bajo iconos + `mpv` (descarga bajo demanda) |
| macOS (Intel / Apple Silicon) | ✅ Fuente y CI | `osascript` (System Events); **dinámico**: ventana `kCGDesktopWindowLevel` + `mpv` |
| Linux / Ubuntu (x64) | ✅ Fuente y CI | GNOME `gsettings` (fallback `feh`); **dinámico**: X11 `_NET_WM_WINDOW_TYPE_DESKTOP` + `mpv` (sin Wayland) |
| Android | ✅ Verificado | `WallpaperManager` y `VideoWallpaperService` + OpenGL; `BootReceiver` al iniciar |
| iOS / iPadOS | 🧩 IPA sin firmar | CI genera IPA sin firmar; exportar a Fotos y aplicar manualmente |

> [!NOTE]
> **Windows y ejecutable único**  
> Requiere **Windows 10** x64 (1803+ recomendado). El `.exe` único no incluye mpv, WebView2, ONNX Runtime, DirectML ni VC++; mpv y DirectML se descargan automáticamente cuando faltan (con fallback a CPU). `.zip` y `setup.exe` incluyen `vcruntime140*.dll`.

- **Workflow unificado**: [`.github/workflows/release.yml`](.github/workflows/release.yml) (`Release Build`) compila todas las plataformas y genera `SHA256SUMS.txt`.

---

<a id="features"></a>

## 📖 Funciones en detalle

<details>
<summary><b>Expandir los 5 dominios (Fondos / Música / Vídeo y TV / Periféricos / Reconocimiento facial)</b></summary>

- **Aurora Glass v3**: temas oscuro/claro, piel, calidad de vidrio, movimiento reducido y Win11 Mica desde *Ajustes generales → Apariencia*.
- **Biblioteca en línea**: **Bing Daily 4K** (`bing.ioliu.cn`), **Netbian** (`pic.netbian.com`), **MoeWalls** (`moewalls.com`) y **MotionBGs** (`motionbgs.com`). Búsqueda unificada, favoritos, descarga MP4 y fondos en vivo.
- **Fondos dinámicos**: host bajo iconos + bucle **mpv** (`--wid`) respetando la relación de aspecto, con recuperación automática tras suspensión.
- **Biblioteca local y 5 dominios**: álbumes plegables por carpeta; ajustes independientes para **Fondos / Música / Vídeo / Hardware / Rostros**. Bajo `900pt` de ancho cambia a diseño móvil.
- **Música**: reproductor local (hasta 4.000 pistas) + biblioteca gratuita **Migu / Mitu / Gequbao** (instancia `mpv` independiente).
- **Vídeo y TV (Windows)**: reproductor local a pantalla completa y 51 canales gratuitos con WebView2 oculto + `mpv` y panel flotante con guía de hoy.
- **Hardware (Windows)**: ASUS Aura COM con apagado independiente de LED (Group S0) y Fan Xpert en solo lectura con botón UAC.
- **Teclado ATK y ratón EM915 (Windows)**: control HID directo para **ATK YOGO75 PRO** (`373B:119B`, 8 pestañas y macros `0x2D`) y **Dareu EM915** (`260D:1010`, 6 DPI, iluminación, 125–1000 Hz, 7 teclas y 6 perfiles).
- **Detección facial local**: **YuNet** + **SFace 128-d** y **ArcFace 512-d**, con **DirectML GPU** en Windows y fallback `tract-onnx` CPU. Registro de 5 ángulos en `gallery.json`, fusión multifotograma de **3–4 s** (SFace **45%**, ArcFace **36%**). **Sin cámara nunca se activa ni usa bloqueo por inactividad de teclado/ratón.**
- **Extras**: paginación de 48 elementos, caché de pósters, `Fill / Fit / Stretch / Center / Tile`, autoarranque, bandeja, <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>W</kbd>, Bing diario, pantalla de bloqueo Windows y watchdog sin token integrado.

</details>

---

<a id="config"></a>

## ⚙️ Configuración y directorios

<details>
<summary><b>Expandir variables de entorno, rutas y flags CLI</b></summary>

| Variable | Descripción |
| --- | --- |
| `WALLPAPER_MPV` | Ruta personalizada a `mpv` |
| `WALLPAPER_MPV_LOG` / `WP_MPV_LOG` | Archivo de log de `mpv` |
| `ORT_DYLIB_PATH` | Ruta a `onnxruntime.dll` (DirectML GPU) |
| `WALLPAPER_WEBVIEW_DATA_DIR` | Directorio WebView2 de TV en vivo |
| `WALLPAPER_UI_STYLE` | Sobrescribe el estilo visual |
| `WALLPAPER_REPORT_TOKEN` | Habilita envío silencioso de Issues (sin token por defecto) |
| `WALLPAPER_REPORT_NO_SUBMIT` | Desactiva envío automático |
| `WALLPAPER_RS_AUTOSTART` | Marcador de inicio automático |
| `WP_SHOT_DIR` / `WP_SHOT_SIZES` / `WP_SHOT_TABS` / `WP_SHOT_SCROLL_Y` / `WP_SHOT_SETTLE_FRAMES` | Parámetros de capturas UI |
| `WP_FACE_TEST_IMAGE` | Imagen de prueba facial |

Rutas de configuración: Windows `%APPDATA%\wallpaper-rs\config.json` · macOS `~/Library/Application Support/wallpaper-rs/config.json` · Linux `$XDG_CONFIG_HOME/wallpaper-rs/config.json`.

Flags CLI (`crates/wallpaper-app/src/main.rs`): `--selftest`, `--version` / `-V`, `--getwp`, `--managers`, `--apply <PATH>`, `--shots <DIR>`.

</details>

---

<a id="faq"></a>

## ❓ Preguntas frecuentes

<details>
<summary><b>¿Qué hago si faltan <code>mpv</code> u <code>onnxruntime.dll</code> en el exe único de Windows?</b></summary>
Se descargan automáticamente al primer uso (con fallback automático a CPU en Rust puro).
</details>

<details>
<summary><b>¿Se bloqueará el equipo si no hay cámara?</b></summary>
No. Sin cámara la detección permanece desactivada y nunca se usa el bloqueo por inactividad.
</details>

<details>
<summary><b>¿Por qué algunos canales de TV piden iniciar sesión?</b></summary>
Solo se muestran 51 canales gratuitos mediante WebView2 oficial oculto; no se elude DRM ni suscripciones.
</details>

<details>
<summary><b>¿Cómo cierro la app por completo?</b></summary>
Clic derecho en el icono de la bandeja del sistema y elige salir de `wallpaper-rs`.
</details>

<details>
<summary><b>¿El reporte de errores envía datos en secreto?</b></summary>
No. No hay token integrado; solo se escribe `report.log` localmente y se abre un Issue prellenado para tu confirmación.
</details>

---

<a id="docs"></a>

## 📚 Documentación y resumen

- **Workspace paralelo de 17 crates**: integra 7 crates de Aurora bajo `remote` (omitido en Android).
- **Workflow unificado**: [`.github/workflows/release.yml`](.github/workflows/release.yml) (`Release Build`).

<details>
<summary><b>Ver índice completo de documentación</b></summary>

| Archivo | Descripción |
| --- | --- |
| [docs/用户操作手册.md](docs/用户操作手册.md) | Manual en chino |
| [docs/用户操作手册.en.md](docs/用户操作手册.en.md) | Manual en inglés |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | Guía de comentarios |
| [docs/README.md](docs/README.md) | Índice de documentación |
| [MOBILE.md](MOBILE.md) | Compilación Android / móvil |
| [ios/README.md](ios/README.md) | Notas de iOS |
| [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) | Sideloading IPA desde Windows |
| [CHANGELOG.md](CHANGELOG.md) | Registro de cambios |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Guía de contribución |
| [SECURITY.md](SECURITY.md) | Política de seguridad |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | Código de conducta |

</details>

---

<a id="community"></a>

## 🤝 Contribuir y comentarios

Abre un [GitHub Issue](https://github.com/shuying-code/wallpaper-rs/issues/new/choose) tras leer [FEEDBACK.md](docs/FEEDBACK.md). Los registros se guardan en `%APPDATA%\wallpaper-rs\logs\report.log`.

- 🐞 **Errores** · 💡 **Sugerencias** · ❓ **Dudas**
- 📜 [Changelog](CHANGELOG.md) · 🤝 [Contribuir](CONTRIBUTING.md) · 🔐 [Seguridad](SECURITY.md) · ⚖️ [Conducta](CODE_OF_CONDUCT.md) · 📄 [MIT License](LICENSE)

---

<a id="contributors-trends"></a>

## 👥 Colaboradores y tendencias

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
  <p>⭐ Si <b>wallpaper-rs</b> te resulta útil, ¡dale una estrella en GitHub!</p>
  <p>
    <a href="https://github.com/shuying-code/wallpaper-rs/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/wallpaper-rs/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">Más proyectos (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ Volver arriba</a>)</p>
