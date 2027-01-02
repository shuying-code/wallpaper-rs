<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="wallpaper-rs" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <h1>wallpaper-rs</h1>

  <p><b>Papéis de parede multiplataforma e estação multidomínio · Rust + egui/eframe · Zero Electron</b><br />
  Uma única interface nativa reunindo papéis de parede estáticos/animados, música online, TV ao vivo, iluminação de periféricos e reconhecimento facial local.</p>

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
    <a href="#highlights"><b>Destaques</b></a> ·
    <a href="#preview"><b>Prévia</b></a> ·
    <a href="#architecture"><b>Arquitetura</b></a> ·
    <a href="#quick-start"><b>Início rápido</b></a> ·
    <a href="#features"><b>Recursos</b></a> ·
    <a href="#config"><b>Configuração</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#community"><b>Feedback</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/wallpaper-rs/releases/latest">📥 Baixar</a> ·
    <a href="https://github.com/shuying-code/wallpaper-rs/issues/new/choose">🐛 Abrir Issue</a> ·
    <a href="docs/用户操作手册.md">📖 Manual</a> ·
    <a href="CHANGELOG.md">📜 Changelog</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 Sumário</kbd></summary>
  <ul>
  <li><a href="#highlights">Destaques</a></li>
  <li><a href="#preview">Prévia</a></li>
  <li><a href="#architecture">Arquitetura</a></li>
  <li><a href="#quick-start">Início rápido</a></li>
  <li><a href="#features">Recursos</a></li>
  <li><a href="#config">Configuração</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#community">Feedback</a></li>
  <li><a href="#contributors-trends">Contribuidores e tendências</a></li>
  </ul>
</details>

---

> [!TIP]
> **Local-First · Sem conta · Sem assinatura · Zero telemetria**  
> Abre na biblioteca online de papéis de parede por padrão. Embeddings faciais e miniaturas ficam apenas localmente; sem câmera, o bloqueio por inatividade nunca é ativado. O watchdog não inclui token embutido. A TV ao vivo carrega páginas oficiais que podem exigir login.

---

<a id="highlights"></a>

## ✨ Destaques

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>🌌 Interface Aurora Glass v3</h3>
      <p>Temas escuro “Cockpit Espacial” e claro “Vidro Lunar”, com Win11 Mica, níveis de vidro e redução de movimento. Rust puro + <code>egui</code>, zero Electron.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🖼️ Papéis de parede estáticos &amp; animados</h3>
      <p>Agrega Bing Daily 4K, Netbian, MoeWalls e MotionBGs com busca unificada. Vídeos em loop sob os ícones via host próprio + <code>mpv</code> (Win / macOS / Linux-X11) e <code>VideoWallpaperService</code> no Android.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🎵 Música · Vídeo · 51 canais de TV</h3>
      <p>Biblioteca local + música online grátis (Migu, Mitu, Gequbao) em instância <code>mpv</code> isolada. No Windows: 51 canais gratuitos com WebView2 oculto + <code>mpv</code> nativo.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🎮 Iluminação e periféricos (Windows)</h3>
      <p>ASUS Aura COM e Fan Xpert (somente leitura + elevação UAC). Controle HID direto para teclado <b>ATK YOGO75 PRO</b> (8 abas + macros) e mouse <b>Dareu EM915</b> (6 estágios DPI / LED / 7 botões).</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🧠 Reconhecimento facial dual local</h3>
      <p>Detector <b>YuNet</b> embutido + fusão multi-frame <b>SFace 128-d</b> e <b>ArcFace 512-d</b>. Windows prioriza ONNX Runtime DirectML GPU com fallback automático para <code>tract-onnx</code> CPU.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🧱 Workspace paralelo de 17 crates</h3>
      <p>DAG plano dividido entre base, plataforma, wallpaper, detecção, periféricos, TV e 7 crates de área de trabalho remota Aurora. Features <code>sense</code> / <code>peripherals</code> / <code>live</code> / <code>remote</code> aceleram os builds.</p>
    </td>
  </tr>
</table>

---

<a id="preview"></a>

## 🖼️ Prévia da interface

<div align="center">
  <img src="assets/screenshot-online.png" width="100%" alt="Biblioteca online — Aurora Glass" />
  <br /><sub><b>Biblioteca online (tela inicial)</b> · Busca unificada, prévia e aplicação em um clique</sub>
</div>

<br />

<table>
  <tr>
    <td width="50%" align="center">
      <img src="assets/screenshot-library.png" width="100%" alt="Biblioteca local" />
      <br /><sub><b>Biblioteca local</b> · Álbuns por pasta e paginação sob demanda</sub>
    </td>
    <td width="50%" align="center">
      <img src="assets/screenshot-slideshow.png" width="100%" alt="Apresentação e live wallpaper" />
      <br /><sub><b>Apresentação · Live Wallpaper</b> · Vídeos com cache de pôster sem piscar</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="assets/screenshot-lighting.png" width="100%" alt="Iluminação e Aura Sync" />
      <br /><sub><b>Hardware</b> · Iluminação &amp; Aura Sync / periféricos</sub>
    </td>
    <td width="50%" align="center">
      <img src="assets/screenshot-sense.png" width="100%" alt="Reconhecimento facial local" />
      <br /><sub><b>Detecção inteligente</b> · Reconhecimento dual local e bloqueio</sub>
    </td>
  </tr>
</table>

<details>
<summary><b>📸 Ver mais capturas (Música / Vídeo / Configurações / Mobile)</b></summary>

<br />

| Player de música | Player de vídeo |
| :---: | :---: |
| ![Música](assets/screenshot-music.png) | ![Vídeo](assets/screenshot-video.png) |

| Configurações gerais | Configurações de wallpaper |
| :---: | :---: |
| ![Configurações gerais](assets/screenshot-settings.png) | ![Configurações de wallpaper](assets/screenshot-settings-wallpaper.png) |

| Mobile · Galeria | Mobile · Música | Mobile · Config |
| :---: | :---: | :---: |
| ![Mobile galeria](assets/screenshot-mobile-library.png) | ![Mobile música](assets/screenshot-mobile-music.png) | ![Mobile config](assets/screenshot-mobile-settings.png) |

</details>

---

<a id="architecture"></a>

## 🏗️ Arquitetura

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

    subgraph L1["L1 Plataforma e motores paralelos"]
        INF["wp-infra-platform"]
        EW["wp-engine-wallpaper"]
        ES["wp-engine-sense (opt)"]
        EP["wp-engine-peripherals (opt)"]
        EL["wp-engine-live (opt)"]
        subgraph Aurora["Pilha Aurora (feature: remote)"]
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

    subgraph L2["L2 Páginas e pontos de entrada"]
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
        AND -.->|"live (sem remote)"| EL
    end
```

### Stack tecnológica

| Camada | Tecnologia |
| --- | --- |
| GUI | `eframe 0.29` / `egui 0.29` (`glow` + fontes CJK embutidas, Aurora Glass v3) |
| Imagem | `image 0.25`, `zune-jpeg`, `moxcms` (`opt-level = 3` em release) |
| Inferência | YuNet + SFace / ArcFace; Windows `ort 2.0.0-rc.10` (DirectML), fallback `tract-onnx 0.23` CPU |
| Câmera / Mídia / TV | `nokhwa 0.10`, `mpv` externo (JSON IPC / `--wid`), Windows `wry 0.57.3` + `tao 0.37.3` |
| Rede / Dados | `ureq 2`, `serde` / `serde_json`, `sha2 0.10`, `url 2`, `semver 1` |
| Sistema | `tray-icon 0.26`, `global-hotkey 0.6`, `rfd 0.14`, `windows 0.62` / `winreg 0.52`, `objc 0.2`, `gtk 0.18` |
| Mobile | `winit 0.30` (`android-native-activity`), `jni 0.22`, `android_logger`, `ios/` (XcodeGen) |

<details>
<summary><b>🧩 Detalhes da divisão em 17 crates e estrutura de pastas</b></summary>

O Cargo paraleliza e faz cache por **crate**. O DAG plano permite que todos os núcleos compilem os motores em paralelo assim que a camada L0 gera `.rmeta`, ignorando o `cdylib` Android no desktop e o stack `remote` no Android.

```mermaid
flowchart BT
    subgraph L0["L0: Base leve (1–2s .rmeta)"]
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

    subgraph L2["L2: UI e binários"]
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
├─ README.md                      # Chinês simplificado (e en / zh-TW / ja / ko / ru / es / fr / de / pt-BR)
├─ crates/
│  ├─ wp-domain/                  # L0: config, contratos, modelos, caminhos, diagnóstico
│  ├─ wp-ui-kit/                  # L0: tema, widgets Aurora Glass, capturas
│  ├─ aurora-proto/               # L0: protocolo remoto
│  ├─ aurora-client-core/         # L0: núcleo cliente remoto
│  ├─ wp-infra-platform/          # L1: autostart, UAC, atalhos, bandeja, Mica
│  ├─ wp-engine-wallpaper/        # L1: estático/dinâmico, álbuns, provedores
│  ├─ wp-engine-sense/            # L1: reconhecimento facial (feature: sense)
│  ├─ wp-engine-peripherals/      # L1: periféricos e mídia (feature: peripherals)
│  ├─ wp-engine-live/             # L1: TV ao vivo (feature: live)
│  ├─ aurora-p2p/                 # L1: transporte P2P (quinn)
│  ├─ aurora-video/               # L1: codec de vídeo (mozjpeg)
│  ├─ aurora-viewer/              # L1: visualizador (wgpu)
│  ├─ aurora-host/                # L1: host (xcap / enigo)
│  ├─ wp-engine-remote/           # L1: ponte remota (feature: remote)
│  ├─ wp-ui-pages/                # L2: páginas egui puras
│  ├─ wallpaper-app/              # L2: binário desktop e CLI
│  └─ wallpaper-android/          # L2: cdylib Android e JNI (sem remote)
├─ ios/ packaging/ assets/ tests/ docs/
├─ Dockerfile                     # Executa --selftest por padrão
├─ .github/workflows/release.yml  # Workflow unificado de release
└─ CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md / MOBILE.md / LICENSE
```

</details>

---

<a id="quick-start"></a>

## 🚀 Início rápido

### Downloads pré-compilados (recomendado)

Acesse a [última Release](https://github.com/shuying-code/wallpaper-rs/releases/latest):

| Plataforma | Portátil | Instalador / Extras |
| --- | --- | --- |
| Windows (x64) | [.zip](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-windows-x64.zip) · [exe único](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-windows-x64.exe) | [setup.exe](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-windows-x64-setup.exe) · [modelos faciais offline](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-face-model-pack.zip) · [DirectML runtime](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-directml-runtime.zip) |
| macOS (Universal) | [.tar.gz](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-macos-universal.tar.gz) | [.dmg](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-macos-universal.dmg) |
| Linux / Ubuntu (x64) | [.tar.gz](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-linux-x64.tar.gz) | [.deb](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-linux-x64.deb) · [.AppImage](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-linux-x64.AppImage) |
| Android | — | [.apk](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-android-universal.apk) (arm64 / armv7 / x86_64) |
| iOS | — | `WallpaperStudio-unsigned.ipa` (não assinado, requer sideloading) |

### Compilação do código-fonte &amp; Docker

Requer Rust **1.85+**. Features padrão: `["sense", "peripherals", "live", "remote"]`.

```bash
# Build completo (target/release/wallpaper-rs[.exe])
cargo build --release

# Build enxuto (sem detecção facial / periféricos / TV / remoto)
cargo build --release --no-default-features

# Docker (--selftest por padrão)
docker pull ghcr.io/shuying-code/wallpaper-rs:latest
docker run --rm ghcr.io/shuying-code/wallpaper-rs:latest --selftest
```

> Dependências Linux: `libxkbcommon-dev libgtk-3-dev libgl1-mesa-dev libayatana-appindicator3-dev libx11-dev libxi-dev libxrandr-dev libxcursor-dev libxinerama-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev`.  
> Mobile: [MOBILE.md](MOBILE.md), [ios/README.md](ios/README.md), [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md).

### Primeiros passos

1. Na **Biblioteca online**, alterne entre estáticos e animados; uma palavra busca em todos os sites de uma vez.
2. Na **Biblioteca local**, escolha uma pasta (álbuns automáticos) e clique em uma miniatura para aplicar.
3. Em **Apresentação**, escolha intervalo e ordem (suporta vídeos locais).
4. Atalhos: <kbd>←</kbd> / <kbd>→</kbd> anterior/próximo, <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>W</kbd> mostrar/ocultar janela, <kbd>Esc</kbd> / <kbd>Ctrl</kbd>+<kbd>Q</kbd> sair da TV.

---

<a id="platforms"></a>

## 💻 Plataformas suportadas

| Plataforma | Status | Implementação |
| --- | --- | --- |
| Windows x64 | ✅ Verificado | `SystemParametersInfoW` + `Control Panel\Desktop`; **animado**: host sob ícones + `mpv` (download sob demanda) |
| macOS (Intel / Apple Silicon) | ✅ Código & CI | `osascript` (System Events); **animado**: janela `kCGDesktopWindowLevel` + `mpv` |
| Linux / Ubuntu (x64) | ✅ Código & CI | GNOME `gsettings` (fallback `feh`); **animado**: X11 `_NET_WM_WINDOW_TYPE_DESKTOP` + `mpv` (sem Wayland) |
| Android | ✅ Verificado | `WallpaperManager` e `VideoWallpaperService` + OpenGL; restauração via `BootReceiver` |
| iOS / iPadOS | 🧩 IPA não assinado | Build CI (requer sideloading); exportar para Fotos e definir manualmente |

> [!NOTE]
> **Compatibilidade Windows & executável único**  
> Requer **Windows 10** x64 (1803+ recomendado). O `.exe` único não embute mpv, WebView2, ONNX Runtime, DirectML nem VC++; mpv e DirectML são baixados automaticamente quando ausentes (fallback CPU). `.zip` e `setup.exe` incluem `vcruntime140*.dll`.

- **Workflow unificado**: [`.github/workflows/release.yml`](.github/workflows/release.yml) (`Release Build`) compila todas as plataformas e gera `SHA256SUMS.txt`.

---

<a id="features"></a>

## 📖 Recursos em detalhes

<details>
<summary><b>Expandir os 5 domínios (Wallpaper / Música / Vídeo &amp; TV / Periféricos / Rosto)</b></summary>

- **Aurora Glass v3**: temas escuro/claro, skin, qualidade do vidro, movimento reduzido e Win11 Mica em *Configurações gerais → Aparência*.
- **Biblioteca online**: **Bing Daily 4K** (`bing.ioliu.cn`), **Netbian** (`pic.netbian.com`), **MoeWalls** (`moewalls.com`) e **MotionBGs** (`motionbgs.com`). Busca unificada, favoritos, download MP4 e live wallpaper.
- **Papéis de parede animados**: host sob os ícones + loop **mpv** (`--wid`) mantendo a proporção, com recuperação automática após suspensão.
- **Biblioteca local &amp; 5 domínios**: álbuns recolhíveis por pasta; ajustes separados para **Wallpaper / Música / Vídeo / Hardware / Rosto**. Abaixo de `900pt` muda para layout mobile.
- **Música**: player local (até 4.000 faixas) + biblioteca grátis **Migu / Mitu / Gequbao** (instância `mpv` independente).
- **Vídeo &amp; TV (Windows)**: player local em tela cheia e 51 canais grátis via WebView2 oculto + `mpv` com painel flutuante (EPG e qualidade).
- **Hardware (Windows)**: ASUS Aura COM com desligamento LED independente (Group S0) e Fan Xpert somente leitura + botão UAC.
- **Teclado ATK &amp; mouse EM915 (Windows)**: controle HID direto para **ATK YOGO75 PRO** (`373B:119B`, 8 abas e macros `0x2D`) e **Dareu EM915** (`260D:1010`, 6 DPI, LED, 125–1000 Hz, 7 botões e 6 perfis).
- **Detecção facial local**: **YuNet** + **SFace 128-d** e **ArcFace 512-d**, **DirectML GPU** no Windows e fallback `tract-onnx` CPU. Cadastro em 5 ângulos em `gallery.json`, fusão multi-frame de **3–4 s** (SFace **45%**, ArcFace **36%**). **Sem câmera, permanece totalmente inativo e nunca usa bloqueio por inatividade.**
- **Extras**: paginação de 48 itens, cache de pôsteres, `Fill / Fit / Stretch / Center / Tile`, inicialização automática, bandeja, <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>W</kbd>, Bing diário, tela de bloqueio Windows e watchdog sem token embutido.

</details>

---

<a id="config"></a>

## ⚙️ Configuração e diretórios

<details>
<summary><b>Expandir variáveis de ambiente, caminhos e flags CLI</b></summary>

| Variável | Descrição |
| --- | --- |
| `WALLPAPER_MPV` | Caminho personalizado do `mpv` |
| `WALLPAPER_MPV_LOG` / `WP_MPV_LOG` | Arquivo de log do `mpv` |
| `ORT_DYLIB_PATH` | Caminho do `onnxruntime.dll` (DirectML GPU) |
| `WALLPAPER_WEBVIEW_DATA_DIR` | Diretório WebView2 da TV ao vivo |
| `WALLPAPER_UI_STYLE` | Sobrescreve o estilo visual |
| `WALLPAPER_REPORT_TOKEN` | Habilita envio silencioso de Issues (sem token padrão) |
| `WALLPAPER_REPORT_NO_SUBMIT` | Desativa envio automático |
| `WALLPAPER_RS_AUTOSTART` | Marcador de inicialização automática |
| `WP_SHOT_DIR` / `WP_SHOT_SIZES` / `WP_SHOT_TABS` / `WP_SHOT_SCROLL_Y` / `WP_SHOT_SETTLE_FRAMES` | Parâmetros de capturas UI |
| `WP_FACE_TEST_IMAGE` | Imagem de teste facial |

Configuração: Windows `%APPDATA%\wallpaper-rs\config.json` · macOS `~/Library/Application Support/wallpaper-rs/config.json` · Linux `$XDG_CONFIG_HOME/wallpaper-rs/config.json`.

Flags CLI (`crates/wallpaper-app/src/main.rs`): `--selftest`, `--version` / `-V`, `--getwp`, `--managers`, `--apply <PATH>`, `--shots <DIR>`.

</details>

---

<a id="faq"></a>

## ❓ Perguntas frequentes

<details>
<summary><b>O que fazer se faltarem <code>mpv</code> ou <code>onnxruntime.dll</code> no exe único do Windows?</b></summary>
Eles são baixados automaticamente no primeiro uso (com fallback para CPU em Rust puro).
</details>

<details>
<summary><b>Sem câmera haverá bloqueio automático?</b></summary>
Não. Sem câmera a detecção permanece completamente desativada.
</details>

<details>
<summary><b>Por que alguns canais de TV pedem login?</b></summary>
Apenas 51 canais grátis são exibidos via WebView2 oficial oculto; não há contorno de DRM ou assinaturas.
</details>

<details>
<summary><b>Como sair completamente do aplicativo?</b></summary>
Clique com o botão direito no ícone da bandeja e escolha sair do `wallpaper-rs`.
</details>

<details>
<summary><b>O relatório de erros envia dados escondido?</b></summary>
Não. Nenhum token é embutido; apenas `report.log` é gravado localmente e uma Issue preenchida é aberta para confirmação.
</details>

---

<a id="docs"></a>

## 📚 Documentação e resumo

- **Workspace paralelo de 17 crates**: integra 7 crates Aurora atrás da feature `remote` (ignorada no Android).
- **Workflow unificado**: [`.github/workflows/release.yml`](.github/workflows/release.yml) (`Release Build`).

<details>
<summary><b>Índice completo da documentação</b></summary>

| Arquivo | Descrição |
| --- | --- |
| [docs/用户操作手册.md](docs/用户操作手册.md) | Manual em chinês |
| [docs/用户操作手册.en.md](docs/用户操作手册.en.md) | Manual em inglês |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | Guia de feedback |
| [docs/README.md](docs/README.md) | Índice de documentos |
| [MOBILE.md](MOBILE.md) | Build Android / mobile |
| [ios/README.md](ios/README.md) | Notas iOS |
| [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) | Sideloading IPA no Windows |
| [CHANGELOG.md](CHANGELOG.md) | Registro de alterações |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Guia de contribuição |
| [SECURITY.md](SECURITY.md) | Política de segurança |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | Código de conduta |

</details>

---

<a id="community"></a>

## 🤝 Contribuição e feedback

Abra uma [GitHub Issue](https://github.com/shuying-code/wallpaper-rs/issues/new/choose) após ler [FEEDBACK.md](docs/FEEDBACK.md). Os logs ficam em `%APPDATA%\wallpaper-rs\logs\report.log`.

- 🐞 **Bugs** · 💡 **Ideias** · ❓ **Dúvidas**
- 📜 [Changelog](CHANGELOG.md) · 🤝 [Contribuir](CONTRIBUTING.md) · 🔐 [Segurança](SECURITY.md) · ⚖️ [Código de conduta](CODE_OF_CONDUCT.md) · 📄 [MIT License](LICENSE)

---

<a id="contributors-trends"></a>

## 👥 Contribuidores e tendências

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
  <p>⭐ Se o <b>wallpaper-rs</b> ajudou você, deixe uma Star no GitHub!</p>
  <p>
    <a href="https://github.com/shuying-code/wallpaper-rs/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/wallpaper-rs/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">Mais projetos (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ Voltar ao topo</a>)</p>
