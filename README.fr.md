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
- **Cargo Workspace parallèle de 17 crates** : base, plateforme, 4 moteurs de domaine, 7 crates intégrés de bureau à distance Aurora (`aurora-proto`, `aurora-p2p`, `aurora-client-core`, `aurora-video`, `aurora-viewer`, `aurora-host`, `wp-engine-remote`), plus `wp-ui-pages`, `wallpaper-app` et `wallpaper-android`, avec features optionnelles `sense`, `peripherals`, `live`, `remote`.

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
    subgraph L0["L0 Base (léger, .rmeta rapide)"]
        DOM["wp-domain"]
        KIT["wp-ui-kit"]
        APROTO["aurora-proto"]
        ACCORE["aurora-client-core"]
        KIT --> DOM
    end

    subgraph L1["L1 Plateforme et moteurs parallèles"]
        INF["wp-infra-platform"]
        EW["wp-engine-wallpaper"]
        ES["wp-engine-sense (opt)"]
        EP["wp-engine-peripherals (opt)"]
        EL["wp-engine-live (opt)"]
        subgraph Aurora["Sous-pile Aurora distant (feature: remote)"]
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

    subgraph L2["L2 Pages UI et points d'entrée"]
        PAGES["wp-ui-pages (pages egui pures)"]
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
        AND -.->|"live (sans remote)"| EL
    end
```

### Pourquoi découper en Crates — parallélisme multi-crate Cargo Workspace

**Pourquoi le parallélisme multi-crate Cargo Workspace (le plus courant, meilleur ROI) :** L'unité de parallélisme et de cache incrémental de Cargo est le **Crate**, pas le fichier `.rs`. Dans un seul crate, le typage, le borrow-checking et l'expansion de proc-macros sont monothreads, et modifier une ligne invalide tout le crate. Avec un Workspace DAG large et plat, dès qu'un crate de base léger émet `.rmeta` (sans attendre la génération de code LLVM), Cargo compile en parallèle tous les crates aval indépendants sur tous les cœurs CPU. Associé à `default-members`, `[target.'cfg(...)'.dependencies]`, des features optionnelles et des profils hiérarchisés (`[profile.dev]` avec `debug = "line-tables-only"` + deps optimisées, `[profile.release-fast]`, `[profile.release]` avec `lto = "thin"` / thin LTO), les builds restent très rapides.

**Pourquoi `wallpaper-rs` est découpé en ces 17 crates :** Élimine l'ancien monolithe de ~1,98 Mo (`application.rs` ~700 Ko mêlant 5 domaines lourds) et évite de lier deux fois la `cdylib` Android à chaque build `bin` desktop.

```mermaid
flowchart BT
    subgraph L0["L0: Base légère (.rmeta en 1–2s)"]
        wp_domain["wp-domain<br/>modèles métier"]
        wp_ui_kit["wp-ui-kit<br/>widgets de thème"]
        aurora_proto["aurora-proto<br/>protocole"]
        aurora_client_core["aurora-client-core<br/>cœur client"]
    end

    subgraph L1["L1: Moteurs parallèles (deps lourdes isolées)"]
        wp_infra_platform["wp-infra-platform<br/>windows / gtk / objc"]
        wp_engine_wallpaper["wp-engine-wallpaper<br/>ureq / image"]
        wp_engine_sense["wp-engine-sense<br/>tract-onnx / ort / nokhwa<br/>opt: sense"]
        wp_engine_peripherals["wp-engine-peripherals<br/>Aura / ATK / EM915 HID<br/>opt: peripherals"]
        wp_engine_live["wp-engine-live<br/>wry / tao WebView2<br/>opt: live"]

        subgraph L1R["L1R: Pile parallèle Aurora (opt feature: remote)"]
            aurora_p2p["aurora-p2p<br/>quinn"]
            aurora_video["aurora-video<br/>wgpu / mozjpeg"]
            aurora_viewer["aurora-viewer<br/>visionneuse distante"]
            aurora_host["aurora-host<br/>xcap / enigo"]
            wp_engine_remote["wp-engine-remote<br/>moteur distant"]
        end
    end

    subgraph L2["L2: UI pure et cibles séparées"]
        wp_ui_pages["wp-ui-pages<br/>pages egui pures"]
        wallpaper_app["wallpaper-app<br/>bin: wallpaper-rs<br/>default-members / sans cdylib"]
        wallpaper_android["wallpaper-android<br/>cdylib: libwallpaper_rs.so<br/>exclut remote"]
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

| Couche / Crates | Dépendances lourdes isolées ou découplage | Gain direct de build & maintenance |
| --- | --- | --- |
| **L0 léger** : `wp-domain`, `wp-ui-kit`, `aurora-proto`, `aurora-client-core` | Zéro dépendance OS/réseau lourde | Émet `.rmeta` en 1–2 s ; casse les dépendances inverses config → service / Android JNI |
| **L1 parallèle** : `wp-infra-platform` | `windows` / `gtk` / `objc` / tray / raccourcis | Dépendances système confinées à un crate |
| `wp-engine-wallpaper` | `ureq` / `image` / fonds statiques & animés | Compilation incrémentale indépendante |
| `wp-engine-sense` | `tract-onnx` / `ort` DirectML / `nokhwa` | ML lourd isolé derrière la feature `sense` |
| `wp-engine-peripherals` | Aura COM / ATK / EM915 HID / média | Périphériques & média isolés derrière `peripherals` |
| `wp-engine-live` | `wry` / `tao` WebView2 | WebView2 isolé derrière la feature `live` |
| Sous-pile Aurora : `aurora-p2p`, `aurora-video`, `aurora-viewer`, `aurora-host`, `wp-engine-remote` | `quinn` / `wgpu` / `mozjpeg` / `xcap` / `enigo` | Les 7 crates distants (L0 inclus) se pilotent via `remote` |
| `wp-ui-pages` | Dépend uniquement de `wp-domain`, `wp-ui-kit`, `wp-engine-remote` optionnel et `eframe`/`egui` | Pages `egui` pures, découplées des 5 autres moteurs |
| **Cibles** : `wallpaper-app` / `wallpaper-android` | `bin` desktop pur (sans `cdylib`) / `cdylib` autonome (`libwallpaper_rs.so`) | Desktop active `sense`/`peripherals`/`live`/`remote` ; Android exclut `remote` |

**Gains incrémentaux et multi-cibles :**
- Modifier l'UI/les pages évite de recompiler les moteurs backend.
- `--no-default-features` ignore ONNX, WebView2, HID et la pile `remote`.
- Le build desktop par défaut (`default-members`) ignore la `cdylib` Android.
- Le build APK Android ignore la pile distante `remote`.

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
├─ Cargo.toml                     # Workspace de 17 crates (default-members: crates/wallpaper-app)
├─ README.md                      # + 9 traductions
├─ crates/                        # wp-domain / wp-ui-kit / aurora-proto / aurora-client-core / wp-infra-platform / wp-engine-wallpaper / wp-engine-sense / wp-engine-peripherals / wp-engine-live / aurora-p2p / aurora-video / aurora-viewer / aurora-host / wp-engine-remote / wp-ui-pages / wallpaper-app / wallpaper-android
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

- **Cargo Workspace parallèle de 17 crates** intégrant les 7 crates Aurora (`aurora-proto`, `aurora-p2p`, `aurora-client-core`, `aurora-video`, `aurora-viewer`, `aurora-host`, `wp-engine-remote`) avec features optionnelles `sense`, `peripherals`, `live`, `remote`.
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
