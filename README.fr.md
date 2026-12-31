# wallpaper-rs

<p align="center">🌐 <b>语言 / Language</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

Application multiplateforme de **fonds d'écran et station de travail unifiée** écrite en **Rust + egui/eframe** (Windows / macOS / Linux / Android). Une seule interface réunit **fond fixe**, **diaporama**, **fonds vidéo animés**, **musique locale et en ligne**, **vidéo locale et TV en direct**, **contrôle LED/HID de périphériques** et **reconnaissance faciale locale**. Ouvre la **Bibliothèque en ligne** par défaut ; **sans compte, abonnement ni télémétrie.** La TV en direct s'appuie sur les pages officielles et peut demander une connexion.

<p>
  <img alt="Release Build" src="https://github.com/shuying-code/wallpaper-rs/actions/workflows/release.yml/badge.svg">
  <img alt="Rust" src="https://img.shields.io/badge/rust-1.85%2B-orange">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux%20%7C%20Android%20%7C%20iOS-2f6fed">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green">
  <img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/wallpaper-rs?display_name=tag">
  <img alt="Downloads" src="https://img.shields.io/github/downloads/shuying-code/wallpaper-rs/total?color=green">
</p>

<p align="center"><img src="assets/screenshot-online.png" width="100%" alt="Bibliothèque en ligne"></p>
<p align="center"><img src="assets/screenshot-library.png" width="49%" alt="Bibliothèque"> <img src="assets/screenshot-slideshow.png" width="49%" alt="Diaporama"></p>

---

## Pourquoi choisir wallpaper-rs

- **Natif et léger, sans Electron** : Rust + egui/eframe avec polices CJK intégrées ; WebView2/mpv utilisés uniquement à la demande sous Windows.
- **5 sections intégrées** : Fonds, Musique, Vidéo, Matériel et Reconnaissance faciale avec mise en page responsive.
- **Vie privée locale** : ni compte ni télémétrie ; empreintes faciales stockées localement ; sans caméra aucun verrouillage par inactivité.
- **Cargo Workspace parallèle de 10 crates** : features optionnelles `sense`, `peripherals`, `live`.

---

## Fonctionnalités

- **Aurora Glass v3** : thèmes sombre/clair, effet verre, mouvement réduit et Mica sous Windows 11 22H2+.
- **Bibliothèque en ligne** : Bing 4K (`bing.ioliu.cn`), Netbian, MoeWalls et MotionBGs — recherche unifiée, favoris, téléchargement original/MP4 et application directe.
- **Fonds animés (Windows / macOS / Linux-X11 / Android)** : fenêtre hôte derrière les icônes + `mpv` (Android `VideoWallpaperService` + OpenGL). **mpv non inclus** (téléchargé à la demande sous Windows).
- **Bibliothèque locale & diaporama** : albums par dossier, pagination par 48, mélange images/vidéos, Fill/Fit/Stretch/Center/Tile.
- **Musique, vidéo et TV en direct** : musique locale (max 4000 titres) + bibliothèque en ligne indépendante (Migu/QQMP3/Gequbao) ; vidéo locale ; catalogue TV 64 chaînes (51 gratuites) sans contournement DRM.
- **Matériel (Windows)** : ASUS Aura COM, Fan Xpert (lecture seule + UAC), ATK YOGO75 PRO HID (`373B:119B`, sauvegarde auto), Dareu EM915 HID (`260D:1010`).
- **Reconnaissance faciale locale** : YuNet intégré + SFace 128D / ArcFace 512D ; ONNX Runtime DirectML avec repli `tract-onnx` CPU ; 5 poses, fusion multi-images et interrupteur général.
- **Intégration & watchdog** : démarrage auto, zone de notification, `Ctrl+Alt+W`, `←`/`→`, Bing quotidien, écran de verrouillage et watchdog sans jeton intégré.

---

## Pile technique et architecture

| Couche | Technologie |
| --- | --- |
| GUI / image | `eframe 0.29` / `egui 0.29`, `image 0.25`, `zune-jpeg`, `moxcms` |
| ML / détection | YuNet + SFace/ArcFace, `ort 2.0.0-rc.10` (DirectML), `tract-onnx 0.23`, `nokhwa 0.10` |
| Média / TV / réseau | `mpv`, `wry 0.57.3` + `tao 0.37.3` (WebView2), `ureq 2`, `serde`, `sha2` |
| OS / mobile | `tray-icon 0.26`, `global-hotkey 0.6`, `rfd 0.14`, `windows 0.62`, `winit 0.30`, `jni 0.22` |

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

## Interface graphique (GUI)

Barre latérale à deux niveaux sur bureau ; sous `900pt`, bascule vers une barre inférieure.

| Bibliothèque | Diaporama |
| --- | --- |
| ![Bibliothèque](assets/screenshot-library.png) | ![Diaporama](assets/screenshot-slideshow.png) |

| Musique | Vidéo |
| --- | --- |
| ![Musique](assets/screenshot-music.png) | ![Vidéo](assets/screenshot-video.png) |

| Détection faciale | Éclairage Aura Sync |
| --- | --- |
| ![Détection](assets/screenshot-sense.png) | ![Éclairage](assets/screenshot-lighting.png) |

| Paramètres généraux | Paramètres fonds |
| --- | --- |
| ![Paramètres](assets/screenshot-settings.png) | ![Paramètres fonds](assets/screenshot-settings-wallpaper.png) |

---

## Plateformes prises en charge

| Plateforme | Statut | Implémentation |
| --- | --- | --- |
| Windows x64 | ✅ Vérifié | `SystemParametersInfoW` + registre ; hôte + `mpv` à la demande |
| macOS (Universal) | ✅ Source & CI | `osascript` ; `kCGDesktopWindowLevel` + `mpv` système |
| Linux / Ubuntu (x64) | ✅ Source & CI | `gsettings` / `feh` ; X11 + `mpv` (sans Wayland) |
| Android | ✅ Vérifié | `WallpaperManager` + `VideoWallpaperService` + `BootReceiver` |
| iOS / iPadOS | 🧩 IPA non signé | `WallpaperStudio-unsigned.ipa` (signature requise) |

> L'exe unique Windows n'embarque pas mpv, WebView2, ONNX Runtime, DirectML ni VC++. Voir `THIRD-PARTY-NOTICES.md`.

---

## Compilation

Nécessite Rust **1.85+** (`edition = "2021"`).

```bash
cargo build --release                        # Complète
cargo build --release --no-default-features  # Minimale
```

Android : [MOBILE.md](MOBILE.md) ; iOS : [ios/README.md](ios/README.md) et [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md).

---

## Artefacts précompilés / multiplateformes

[Dernière Release](https://github.com/shuying-code/wallpaper-rs/releases/latest) : Windows, macOS, Linux, Android `.apk` et IPA iOS non signé. Workflow unifié : [`.github/workflows/release.yml`](.github/workflows/release.yml) (`Release Build`).

```bash
docker pull ghcr.io/shuying-code/wallpaper-rs:latest
docker run --rm ghcr.io/shuying-code/wallpaper-rs:latest --selftest
```

---

## Utilisation

1. Dans la **Bibliothèque en ligne**, recherchez, téléchargez ou appliquez.
2. Dans la **Bibliothèque locale**, choisissez un dossier et cliquez sur une vignette.
3. Le **Diaporama** accepte images et vidéos. Raccourcis : `←`/`→`, `Ctrl+Alt+W`, quitter TV `Esc`/`Ctrl+Q`. Voir [docs/用户操作手册.en.md](docs/用户操作手册.en.md).

---

## Configuration

Variables : `WALLPAPER_MPV`, `WALLPAPER_MPV_LOG` / `WP_MPV_LOG`, `ORT_DYLIB_PATH`, `WALLPAPER_WEBVIEW_DATA_DIR`, `WALLPAPER_UI_STYLE`, `WALLPAPER_REPORT_TOKEN`, `WALLPAPER_REPORT_NO_SUBMIT`, `WALLPAPER_RS_AUTOSTART`, `WP_SHOT_*`, `WP_FACE_TEST_IMAGE`.

---

## Répertoires de données

| Plateforme | Fichier de configuration |
| --- | --- |
| Windows | `%APPDATA%\wallpaper-rs\config.json` |
| macOS | `~/Library/Application Support/wallpaper-rs/config.json` |
| Linux | `$XDG_CONFIG_HOME/wallpaper-rs/config.json` |

Autres chemins Windows : `%LOCALAPPDATA%\wallpaper-rs\mpv-runtime\<version>`, `runtimes\onnxruntime-directml\1.22.0-dml1.15.4`, `webview2`, `%APPDATA%\wallpaper-rs\faces\`, `armoury\keyboard\*.json`, `live_posters\`, `lock_posters\`, `logs\report.log`.

---

## Aperçu de l'API (CLI et sources)

CLI : `--selftest`, `--version`/`-V`, `--getwp`, `--managers`, `--apply <PATH>`, `--shots <DIR>`.
Sources : Bing 4K, Netbian, MoeWalls, MotionBGs, Migu/QQMP3/Gequbao, TV (64 chaînes, 51 gratuites), Aura COM / Fan Xpert, ATK YOGO75 PRO HID, Dareu EM915 HID.

---

## Structure du projet

```text
wallpaper-rs/
├─ Cargo.toml                     # Workspace de 10 crates
├─ README.md                      # + 9 traductions
├─ crates/                        # wp-domain / ui-kit / infra-platform / engine-wallpaper / sense / peripherals / live / ui-pages / wallpaper-app / wallpaper-android
├─ ios/  packaging/  assets/  tests/  docs/
├─ Dockerfile  .github/workflows/release.yml
└─ CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md / MOBILE.md / LICENSE
```

---

## Vérification

- `wallpaper-rs --selftest` vérifie la configuration et le décodeur (code `0`).
- Docker exécute `--selftest` par défaut.
- `--shots ./shots` valide la mise en page multi-résolutions.

---

## FAQ

- **`mpv` ou `onnxruntime.dll` absent ?** Téléchargement automatique à la demande sous Windows (repli CPU).
- **Sans caméra ?** Aucune détection ni verrouillage par inactivité.
- **Quitter complètement ?** Clic droit sur l'icône de notification → Quitter.

---

## Retours et bugs (Issues)

<https://github.com/shuying-code/wallpaper-rs/issues/new/choose> (voir [docs/FEEDBACK.md](docs/FEEDBACK.md)).

---

## Résumé des mises à jour

- **Cargo Workspace parallèle de 10 crates** avec features optionnelles.
- **Workflow unifié** [`.github/workflows/release.yml`](.github/workflows/release.yml) (`Release Build`) et `SHA256SUMS.txt`.
- **Commentaires chinois** dans le code Rust et thème Aurora Glass v3. Voir [CHANGELOG.md](CHANGELOG.md).

---

## Documentation

| Fichier | Description |
| --- | --- |
| [docs/用户操作手册.md](docs/用户操作手册.md) | Manuel (ZH) |
| [docs/用户操作手册.en.md](docs/用户操作手册.en.md) | Manuel (EN) |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | Guide de feedback |
| [docs/README.md](docs/README.md) | Index |
| [MOBILE.md](MOBILE.md) | Build Android |
| [ios/README.md](ios/README.md) | Projet iOS |
| [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) | Sideload Windows |
| [CHANGELOG.md](CHANGELOG.md) | Historique |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Contribuer |
| [SECURITY.md](SECURITY.md) | Sécurité |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | Conduite |

---

## Licence

[MIT](LICENSE) © shuying-code
