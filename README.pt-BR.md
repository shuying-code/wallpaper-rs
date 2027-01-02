# wallpaper-rs

<p align="center">🌐 <b>语言 / Language</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

Aplicativo multiplataforma de **papéis de parede e estação integrada** em **Rust + egui/eframe** (Windows / macOS / Linux / Android). Uma única interface reúne **papel de parede fixo**, **apresentação**, **papéis de parede animados (vídeo)**, **biblioteca musical local e online**, **vídeo local e TV ao vivo**, **controle LED/HID de periféricos** e **reconhecimento facial local**. Abre na **Biblioteca online** por padrão; **sem conta, assinatura ou telemetria.** A TV ao vivo carrega páginas oficiais e pode exigir login.

<p>
  <img alt="Release Build" src="https://github.com/shuying-code/wallpaper-rs/actions/workflows/release.yml/badge.svg">
  <img alt="Rust" src="https://img.shields.io/badge/rust-1.85%2B-orange">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux%20%7C%20Android%20%7C%20iOS-2f6fed">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green">
  <img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/wallpaper-rs?display_name=tag">
  <img alt="Downloads" src="https://img.shields.io/github/downloads/shuying-code/wallpaper-rs/total?color=green">
</p>

<p align="center"><img src="assets/screenshot-online.png" width="100%" alt="Biblioteca online"></p>
<p align="center"><img src="assets/screenshot-library.png" width="49%" alt="Biblioteca"> <img src="assets/screenshot-slideshow.png" width="49%" alt="Apresentação"></p>

---

## Por que escolher o wallpaper-rs

- **Nativo e leve, sem Electron**: Rust + egui/eframe com fontes CJK embutidas; WebView2/mpv sob demanda apenas no Windows.
- **5 seções integradas**: Papéis de parede, Música, Vídeo, Hardware e Reconhecimento facial com layout responsivo.
- **Privacidade local**: sem contas ou telemetria; vetores faciais ficam no dispositivo; sem câmera não há bloqueio por inatividade.
- **Cargo Workspace paralelo de 17 crates**: base, plataforma, 4 motores de domínio, 7 crates integrados de área de trabalho remota Aurora (`aurora-proto`, `aurora-p2p`, `aurora-client-core`, `aurora-video`, `aurora-viewer`, `aurora-host`, `wp-engine-remote`), além de `wp-ui-pages`, `wallpaper-app` e `wallpaper-android`, com features opcionais `sense`, `peripherals`, `live`, `remote`.

---

## Recursos

- **Aurora Glass v3**: temas escuro/claro, intensidade do vidro, movimento reduzido e Mica no Windows 11 22H2+.
- **Biblioteca online**: Bing 4K (`bing.ioliu.cn`), Netbian, MoeWalls e MotionBGs — busca unificada, favoritos, download original/MP4 e aplicação direta.
- **Papéis de parede animados (Windows / macOS / Linux-X11 / Android)**: janela host atrás dos ícones + `mpv` (Android `VideoWallpaperService` + OpenGL). **mpv não incluído** (Windows baixa sob demanda).
- **Biblioteca local e apresentação**: álbuns por pasta, paginação de 48, mistura de imagens/vídeos, Fill/Fit/Stretch/Center/Tile.
- **Música, vídeo e TV ao vivo**: música local (até 4000 faixas) + biblioteca online independente (Migu/QQMP3/Gequbao); vídeo local; 64 canais de TV (51 gratuitos) sem burlar DRM.
- **Hardware (Windows)**: ASUS Aura COM, Fan Xpert (somente leitura + UAC), ATK YOGO75 PRO HID (`373B:119B`, backup automático), Dareu EM915 HID (`260D:1010`).
- **Reconhecimento facial local**: YuNet integrado + SFace 128D / ArcFace 512D; ONNX Runtime DirectML com fallback `tract-onnx` CPU; 5 poses, fusão multiframe e chave geral.
- **Integração e watchdog**: inicialização automática, bandeja do sistema, `Ctrl+Alt+W`, `←`/`→`, Bing diário, tela de bloqueio e watchdog sem token embutido.

---

## Stack tecnológica e arquitetura

| Camada | Tecnologia |
| --- | --- |
| GUI / imagem | `eframe 0.29` / `egui 0.29`, `image 0.25`, `zune-jpeg`, `moxcms` |
| ML / detecção | YuNet + SFace/ArcFace, `ort 2.0.0-rc.10` (DirectML), `tract-onnx 0.23`, `nokhwa 0.10` |
| Mídia / TV / rede | `mpv`, `wry 0.57.3` + `tao 0.37.3` (WebView2), `ureq 2`, `serde`, `sha2` |
| SO / mobile | `tray-icon 0.26`, `global-hotkey 0.6`, `rfd 0.14`, `windows 0.62`, `winit 0.30`, `jni 0.22` |

```mermaid
flowchart TB
    subgraph L0["L0 Base (leve, .rmeta rápido)"]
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

    subgraph L2["L2 Páginas UI e shells de destino"]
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
        AND -.->|"live (sem remote)"| EL
    end
```

### Por que dividir por Crate — paralelismo multi-crate no Cargo Workspace

**Por que paralelismo multi-crate no Cargo Workspace (mais comum, maior ROI):** A unidade de paralelismo e cache incremental do Cargo é o **Crate**, não o arquivo `.rs`. Dentro de um único crate, checagem de tipos, borrow-checking e expansão de proc-macros rodam em thread única, e editar uma linha invalida o crate inteiro. Com um Workspace DAG largo e plano, assim que um crate base fino emite `.rmeta` (sem aguardar codegen do LLVM), o Cargo compila em paralelo todos os crates dependentes independentes em todos os núcleos da CPU. Combinado com `default-members`, `[target.'cfg(...)'.dependencies]`, features opcionais e perfis escalonados (`[profile.dev]` com `debug = "line-tables-only"` + deps otimizadas, `[profile.release-fast]`, `[profile.release]` com `lto = "thin"` / thin LTO), os builds ficam muito mais rápidos.

**Por que o `wallpaper-rs` é dividido exatamente nestes 17 crates:** Elimina o antigo monólito de ~1,98 MB (`application.rs` ~700 KB misturando 5 domínios pesados) e evita o duplo link da `cdylib` Android em cada build `bin` desktop.

```mermaid
flowchart BT
    subgraph L0["L0: Base fina (.rmeta em 1–2s)"]
        wp_domain["wp-domain<br/>modelos de domínio"]
        wp_ui_kit["wp-ui-kit<br/>widgets de tema"]
        aurora_proto["aurora-proto<br/>protocolo"]
        aurora_client_core["aurora-client-core<br/>núcleo cliente"]
    end

    subgraph L1["L1: Motores paralelos (deps pesadas isoladas)"]
        wp_infra_platform["wp-infra-platform<br/>windows / gtk / objc"]
        wp_engine_wallpaper["wp-engine-wallpaper<br/>ureq / image"]
        wp_engine_sense["wp-engine-sense<br/>tract-onnx / ort / nokhwa<br/>opt: sense"]
        wp_engine_peripherals["wp-engine-peripherals<br/>Aura / ATK / EM915 HID<br/>opt: peripherals"]
        wp_engine_live["wp-engine-live<br/>wry / tao WebView2<br/>opt: live"]

        subgraph L1R["L1R: Stack paralelo Aurora (opt feature: remote)"]
            aurora_p2p["aurora-p2p<br/>quinn"]
            aurora_video["aurora-video<br/>wgpu / mozjpeg"]
            aurora_viewer["aurora-viewer<br/>visualizador remoto"]
            aurora_host["aurora-host<br/>xcap / enigo"]
            wp_engine_remote["wp-engine-remote<br/>motor remoto"]
        end
    end

    subgraph L2["L2: UI pura e shells por alvo"]
        wp_ui_pages["wp-ui-pages<br/>páginas egui puras"]
        wallpaper_app["wallpaper-app<br/>bin: wallpaper-rs<br/>default-members / sem cdylib"]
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

| Camada / Crates | Dependências pesadas isoladas ou desacoplamento | Ganho de build e manutenção |
| --- | --- | --- |
| **L0 fino**: `wp-domain`, `wp-ui-kit`, `aurora-proto`, `aurora-client-core` | Zero deps pesadas de SO/rede | Emite `.rmeta` em 1–2 s; quebra dependências reversas config → serviço / Android JNI |
| **L1 paralelo**: `wp-infra-platform` | `windows` / `gtk` / `objc` / bandeja / atalhos | Deps de plataforma isoladas em um crate |
| `wp-engine-wallpaper` | `ureq` / `image` / papéis estáticos e animados | Compilação incremental independente |
| `wp-engine-sense` | `tract-onnx` / `ort` DirectML / `nokhwa` | ML pesado isolado atrás da feature `sense` |
| `wp-engine-peripherals` | Aura COM / ATK / EM915 HID / mídia | Periféricos e mídia atrás de `peripherals` |
| `wp-engine-live` | `wry` / `tao` WebView2 | WebView2 isolado atrás da feature `live` |
| Substack Aurora: `aurora-p2p`, `aurora-video`, `aurora-viewer`, `aurora-host`, `wp-engine-remote` | `quinn` / `wgpu` / `mozjpeg` / `xcap` / `enigo` | Os 7 crates remotos (incl. L0) alternam via `remote` |
| `wp-ui-pages` | Depende apenas de `wp-domain`, `wp-ui-kit`, `wp-engine-remote` opcional e `eframe`/`egui` | Páginas `egui` puras, desacopladas dos outros 5 motores |
| **Shells por alvo**: `wallpaper-app` / `wallpaper-android` | `bin` desktop puro (sem `cdylib`) / `cdylib` independente (`libwallpaper_rs.so`) | Desktop habilita `sense`/`peripherals`/`live`/`remote`; Android omite `remote` |

**Ganhos incrementais e cross-target:**
- Editar UI/páginas evita recompilar os motores de backend.
- `--no-default-features` ignora ONNX, WebView2, HID e o stack `remote`.
- O build desktop padrão (`default-members`) ignora a `cdylib` Android.
- O build do APK Android ignora o stack remoto `remote`.

---

## Interface gráfica (GUI)

Barra lateral em dois níveis no desktop; abaixo de `900pt` alterna para barra inferior.

| Biblioteca | Apresentação |
| --- | --- |
| ![Biblioteca](assets/screenshot-library.png) | ![Apresentação](assets/screenshot-slideshow.png) |

| Música | Vídeo |
| --- | --- |
| ![Música](assets/screenshot-music.png) | ![Vídeo](assets/screenshot-video.png) |

| Detecção facial | Iluminação Aura Sync |
| --- | --- |
| ![Detecção](assets/screenshot-sense.png) | ![Iluminação](assets/screenshot-lighting.png) |

| Configurações gerais | Configurações de papel |
| --- | --- |
| ![Configurações](assets/screenshot-settings.png) | ![Configurações de papel](assets/screenshot-settings-wallpaper.png) |

---

## Plataformas suportadas

| Plataforma | Status | Implementação |
| --- | --- | --- |
| Windows x64 | ✅ Verificado | `SystemParametersInfoW` + registro; host + `mpv` sob demanda |
| macOS (Universal) | ✅ Código & CI | `osascript`; `kCGDesktopWindowLevel` + `mpv` do sistema |
| Linux / Ubuntu (x64) | ✅ Código & CI | `gsettings` / `feh`; X11 + `mpv` (sem Wayland) |
| Android | ✅ Verificado | `WallpaperManager` + `VideoWallpaperService` + `BootReceiver` |
| iOS / iPadOS | 🧩 IPA não assinado | `WallpaperStudio-unsigned.ipa` (requer assinatura) |

> O exe único do Windows não inclui mpv, WebView2, ONNX Runtime, DirectML ou VC++. Veja `THIRD-PARTY-NOTICES.md`.

---

## Compilação

Requer Rust **1.85+** (`edition = "2021"`).

```bash
cargo build --release                        # Completa
cargo build --release --no-default-features  # Mínima
```

Android: [MOBILE.md](MOBILE.md); iOS: [ios/README.md](ios/README.md) e [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md).

---

## Artefatos pré-compilados / multiplataforma

[Último Release](https://github.com/shuying-code/wallpaper-rs/releases/latest): Windows, macOS, Linux, Android `.apk` e IPA iOS não assinado. Workflow unificado: [`.github/workflows/release.yml`](.github/workflows/release.yml) (`Release Build`).

```bash
docker pull ghcr.io/shuying-code/wallpaper-rs:latest
docker run --rm ghcr.io/shuying-code/wallpaper-rs:latest --selftest
```

---

## Uso

1. Na **Biblioteca online**, pesquise, baixe ou aplique.
2. Na **Biblioteca local**, selecione uma pasta e clique na miniatura.
3. Na **Apresentação**, misture imagens e vídeos. Atalhos: `←`/`→`, `Ctrl+Alt+W`, sair da TV `Esc`/`Ctrl+Q`. Veja [docs/用户操作手册.en.md](docs/用户操作手册.en.md).

---

## Configuração

Variáveis: `WALLPAPER_MPV`, `WALLPAPER_MPV_LOG` / `WP_MPV_LOG`, `ORT_DYLIB_PATH`, `WALLPAPER_WEBVIEW_DATA_DIR`, `WALLPAPER_UI_STYLE`, `WALLPAPER_REPORT_TOKEN`, `WALLPAPER_REPORT_NO_SUBMIT`, `WALLPAPER_RS_AUTOSTART`, `WP_SHOT_*`, `WP_FACE_TEST_IMAGE`.

---

## Diretórios de dados

| Plataforma | Caminho de configuração |
| --- | --- |
| Windows | `%APPDATA%\wallpaper-rs\config.json` |
| macOS | `~/Library/Application Support/wallpaper-rs/config.json` |
| Linux | `$XDG_CONFIG_HOME/wallpaper-rs/config.json` |

Outros caminhos no Windows: `%LOCALAPPDATA%\wallpaper-rs\mpv-runtime\<versão>`, `runtimes\onnxruntime-directml\1.22.0-dml1.15.4`, `webview2`, `%APPDATA%\wallpaper-rs\faces\`, `armoury\keyboard\*.json`, `live_posters\`, `lock_posters\`, `logs\report.log`.

---

## Visão geral da API (CLI e fontes)

CLI: `--selftest`, `--version`/`-V`, `--getwp`, `--managers`, `--apply <PATH>`, `--shots <DIR>`.
Fontes: Bing 4K, Netbian, MoeWalls, MotionBGs, Migu/QQMP3/Gequbao, TV (64 canais, 51 gratuitos), Aura COM / Fan Xpert, ATK YOGO75 PRO HID, Dareu EM915 HID.

---

## Estrutura do projeto

```text
wallpaper-rs/
├─ Cargo.toml                     # Workspace de 17 crates (default-members: crates/wallpaper-app)
├─ README.md                      # + 9 traduções
├─ crates/                        # wp-domain / wp-ui-kit / aurora-proto / aurora-client-core / wp-infra-platform / wp-engine-wallpaper / wp-engine-sense / wp-engine-peripherals / wp-engine-live / aurora-p2p / aurora-video / aurora-viewer / aurora-host / wp-engine-remote / wp-ui-pages / wallpaper-app / wallpaper-android
├─ ios/  packaging/  assets/  tests/  docs/
├─ Dockerfile  .github/workflows/release.yml
└─ CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md / MOBILE.md / LICENSE
```

---

## Verificação

- `wallpaper-rs --selftest` valida configuração e decodificador (código `0`).
- Docker executa `--selftest` por padrão.
- `--shots ./shots` verifica o layout em múltiplas resoluções.

---

## FAQ

- **Faltando `mpv` ou `onnxruntime.dll`?** Download automático sob demanda no Windows (fallback CPU).
- **Sem câmera?** Nenhuma detecção nem bloqueio por inatividade.
- **Como sair completamente?** Clique direito no ícone da bandeja → Sair.

---

## Problemas e feedback (Issues)

<https://github.com/shuying-code/wallpaper-rs/issues/new/choose> (leia [docs/FEEDBACK.md](docs/FEEDBACK.md)).

---

## Resumo de atualizações

- **Cargo Workspace paralelo de 17 crates** com os 7 crates remotos Aurora (`aurora-proto`, `aurora-p2p`, `aurora-client-core`, `aurora-video`, `aurora-viewer`, `aurora-host`, `wp-engine-remote`) e features opcionais `sense`, `peripherals`, `live`, `remote`.
- **Workflow unificado** [`.github/workflows/release.yml`](.github/workflows/release.yml) (`Release Build`) e `SHA256SUMS.txt`.
- **Comentários em chinês** no código Rust e tema Aurora Glass v3. Veja [CHANGELOG.md](CHANGELOG.md).

---

## Documentação

| Arquivo | Descrição |
| --- | --- |
| [docs/用户操作手册.md](docs/用户操作手册.md) | Manual (ZH) |
| [docs/用户操作手册.en.md](docs/用户操作手册.en.md) | Manual (EN) |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | Guia de feedback |
| [docs/README.md](docs/README.md) | Índice |
| [MOBILE.md](MOBILE.md) | Build Android |
| [ios/README.md](ios/README.md) | Projeto iOS |
| [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) | Sideload no Windows |
| [CHANGELOG.md](CHANGELOG.md) | Histórico |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Contribuir |
| [SECURITY.md](SECURITY.md) | Segurança |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | Conduta |

---

## Licença

[MIT](LICENSE) © shuying-code
