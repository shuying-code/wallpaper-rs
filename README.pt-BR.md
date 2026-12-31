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
- **Cargo Workspace paralelo de 10 crates**: features opcionais `sense`, `peripherals`, `live`.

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
├─ Cargo.toml                     # Workspace de 10 crates
├─ README.md                      # + 9 traduções
├─ crates/                        # wp-domain / ui-kit / infra-platform / engine-wallpaper / sense / peripherals / live / ui-pages / wallpaper-app / wallpaper-android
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

- **Cargo Workspace paralelo de 10 crates** com features opcionais.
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
