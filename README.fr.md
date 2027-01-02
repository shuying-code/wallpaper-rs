<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="wallpaper-rs" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <h1>wallpaper-rs</h1>

  <p><b>Fonds d'écran multiplateformes &amp; station multi-domaines · Rust + egui/eframe · Zéro Electron</b><br />
  Une interface native unique combinant fonds statiques/animés, musique en ligne, TV en direct, éclairage de périphériques et reconnaissance faciale locale.</p>

  <p>🌐 <b>Language</b> : <a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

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
    <a href="#highlights"><b>Points forts</b></a> ·
    <a href="#preview"><b>Aperçu</b></a> ·
    <a href="#architecture"><b>Architecture</b></a> ·
    <a href="#quick-start"><b>Démarrage</b></a> ·
    <a href="#features"><b>Fonctions</b></a> ·
    <a href="#config"><b>Configuration</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#community"><b>Retours</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/wallpaper-rs/releases/latest">📥 Télécharger</a> ·
    <a href="https://github.com/shuying-code/wallpaper-rs/issues/new/choose">🐛 Ouvrir une Issue</a> ·
    <a href="docs/用户操作手册.md">📖 Manuel</a> ·
    <a href="CHANGELOG.md">📜 Changelog</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 Sommaire</kbd></summary>
  <ul>
  <li><a href="#highlights">Points forts</a></li>
  <li><a href="#preview">Aperçu</a></li>
  <li><a href="#architecture">Architecture</a></li>
  <li><a href="#quick-start">Démarrage</a></li>
  <li><a href="#features">Fonctions</a></li>
  <li><a href="#config">Configuration</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#community">Retours</a></li>
  <li><a href="#contributors-trends">Contributeurs et tendances</a></li>
  </ul>
</details>

---

> [!TIP]
> **Local-First · Sans compte · Sans abonnement · Zéro télémétrie**  
> S'ouvre par défaut sur la bibliothèque en ligne. Les empreintes faciales et vignettes restent strictement locales ; sans caméra, le verrouillage d'inactivité n'est jamais activé. Le chien de garde ne contient aucun jeton intégré. La TV en direct charge les pages officielles pouvant demander une connexion.

---

<a id="highlights"></a>

## ✨ Points forts

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>🌌 Interface Aurora Glass v3</h3>
      <p>Thèmes sombre « Cockpit spatial » et clair « Verre lunaire », avec Win11 Mica, qualité de verre réglable et animations réduites. Rendu 100 % Rust + <code>egui</code>, zéro Electron.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🖼️ Fonds d'écran statiques &amp; animés</h3>
      <p>Agrège Bing Daily 4K, Netbian, MoeWalls et MotionBGs avec recherche unifiée. Lecture vidéo en boucle sous les icônes via un hôte dédié + <code>mpv</code> (Win / macOS / Linux-X11) et <code>VideoWallpaperService</code> sous Android.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🎵 Musique · Vidéo · 51 chaînes TV</h3>
      <p>Médiathèque locale + musique gratuite en ligne (Migu, Mitu, Gequbao) sur une instance <code>mpv</code> isolée. Sous Windows : 51 chaînes gratuites via WebView2 masqué + <code>mpv</code> natif avec repli automatique.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🎮 Éclairage matériel &amp; périphériques (Windows)</h3>
      <p>ASUS Aura COM et Fan Xpert (lecture seule + élévation UAC). Contrôle HID direct pour clavier <b>ATK YOGO75 PRO</b> (8 onglets + macros) et souris <b>Dareu EM915</b> (6 niveaux DPI / LED / 7 touches).</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🧠 Reconnaissance faciale locale double modèle</h3>
      <p>Détecteur <b>YuNet</b> intégré + fusion multi-images <b>SFace 128-d</b> &amp; <b>ArcFace 512-d</b>. Windows privilégie ONNX Runtime DirectML GPU avec repli automatique sur <code>tract-onnx</code> CPU.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🧱 Workspace parallèle de 17 crates</h3>
      <p>DAG plat réparti entre socle, plateforme, fonds, détection, périphériques, TV et 7 crates bureau à distance Aurora. Features optionnelles <code>sense</code> / <code>peripherals</code> / <code>live</code> / <code>remote</code> pour des builds rapides.</p>
    </td>
  </tr>
</table>

---

<a id="preview"></a>

## 🖼️ Aperçu de l'interface

<div align="center">
  <img src="assets/screenshot-online.png" width="100%" alt="Bibliothèque en ligne — Aurora Glass" />
  <br /><sub><b>Bibliothèque en ligne (accueil)</b> · Recherche multi-sites, aperçu et application en un clic</sub>
</div>

<br />

<table>
  <tr>
    <td width="50%" align="center">
      <img src="assets/screenshot-library.png" width="100%" alt="Bibliothèque locale" />
      <br /><sub><b>Bibliothèque locale</b> · Albums par dossier et pagination paresseuse</sub>
    </td>
    <td width="50%" align="center">
      <img src="assets/screenshot-slideshow.png" width="100%" alt="Diaporama et fonds animés" />
      <br /><sub><b>Diaporama · Fonds animés</b> · Mix vidéo avec cache d'affiches anti-scintillement</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="assets/screenshot-lighting.png" width="100%" alt="Éclairage et Aura Sync" />
      <br /><sub><b>Matériel</b> · Éclairage &amp; Aura Sync / pilotes périphériques</sub>
    </td>
    <td width="50%" align="center">
      <img src="assets/screenshot-sense.png" width="100%" alt="Détection faciale locale" />
      <br /><sub><b>Détection intelligente</b> · Reconnaissance locale et règles de verrouillage</sub>
    </td>
  </tr>
</table>

<details>
<summary><b>📸 Afficher plus de captures (Musique / Vidéo / Paramètres / Mobile)</b></summary>

<br />

| Lecteur audio | Lecteur vidéo |
| :---: | :---: |
| ![Musique](assets/screenshot-music.png) | ![Vidéo](assets/screenshot-video.png) |

| Paramètres généraux | Paramètres de fond |
| :---: | :---: |
| ![Paramètres généraux](assets/screenshot-settings.png) | ![Paramètres de fond](assets/screenshot-settings-wallpaper.png) |

| Mobile · Galerie | Mobile · Musique | Mobile · Paramètres |
| :---: | :---: | :---: |
| ![Mobile galerie](assets/screenshot-mobile-library.png) | ![Mobile musique](assets/screenshot-mobile-music.png) | ![Mobile paramètres](assets/screenshot-mobile-settings.png) |

</details>

---

<a id="architecture"></a>

## 🏗️ Architecture

**Workspace parallèle de 17 crates**

```mermaid
flowchart TB
    subgraph L0["L0 Socle (.rmeta rapide)"]
        DOM["wp-domain"]
        KIT["wp-ui-kit"]
        APROTO["aurora-proto"]
        ACCORE["aurora-client-core"]
        KIT --> DOM
    end

    subgraph L1["L1 Plateforme & moteurs parallèles"]
        INF["wp-infra-platform"]
        EW["wp-engine-wallpaper"]
        ES["wp-engine-sense (opt)"]
        EP["wp-engine-peripherals (opt)"]
        EL["wp-engine-live (opt)"]
        subgraph Aurora["Pile Aurora (feature: remote)"]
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

    subgraph L2["L2 Pages & points d'entrée"]
        PAGES["wp-ui-pages (egui pur)"]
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

### Pile technique

| Couche | Technologie |
| --- | --- |
| GUI | `eframe 0.29` / `egui 0.29` (`glow` + polices CJK intégrées, Aurora Glass v3) |
| Image | `image 0.25`, `zune-jpeg`, `moxcms` (`opt-level = 3` en release) |
| Inférence | YuNet intégré + SFace / ArcFace ; Windows `ort 2.0.0-rc.10` (DirectML), repli `tract-onnx 0.23` CPU |
| Caméra / Média / TV | `nokhwa 0.10`, `mpv` externe (JSON IPC / `--wid`), Windows `wry 0.57.3` + `tao 0.37.3` |
| Réseau / Données | `ureq 2`, `serde` / `serde_json`, `sha2 0.10`, `url 2`, `semver 1` |
| Système | `tray-icon 0.26`, `global-hotkey 0.6`, `rfd 0.14`, `windows 0.62` / `winreg 0.52`, `objc 0.2`, `gtk 0.18` |
| Mobile | `winit 0.30` (`android-native-activity`), `jni 0.22`, `android_logger`, `ios/` (XcodeGen) |

<details>
<summary><b>🧩 Détails du découpage en 17 crates et arborescence</b></summary>

Cargo parallélise et met en cache au niveau du **crate**. Le DAG plat permet aux moteurs L1 de compiler sur tous les cœurs dès la production des `.rmeta` de L0, tout en isolant les dépendances lourdes et en excluant le `cdylib` Android des builds desktop.

```mermaid
flowchart BT
    subgraph L0["L0: Base légère (1–2s .rmeta)"]
        wp_domain["wp-domain"]
        wp_ui_kit["wp-ui-kit"]
        aurora_proto["aurora-proto"]
        aurora_client_core["aurora-client-core"]
    end

    subgraph L1["L1: Moteurs parallèles"]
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

    subgraph L2["L2: UI & binaires"]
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
├─ README.md                      # Chinois simplifié (et en / zh-TW / ja / ko / ru / es / fr / de / pt-BR)
├─ crates/
│  ├─ wp-domain/                  # L0: config, contrats, modèles, chemins, diagnostics
│  ├─ wp-ui-kit/                  # L0: thème, composants Aurora Glass, captures
│  ├─ aurora-proto/               # L0: protocole bureau à distance
│  ├─ aurora-client-core/         # L0: cœur client distant
│  ├─ wp-infra-platform/          # L1: démarrage auto, UAC, raccourcis, barre, Mica
│  ├─ wp-engine-wallpaper/        # L1: fonds statiques/animés, albums, sources en ligne
│  ├─ wp-engine-sense/            # L1: reconnaissance faciale (feature: sense)
│  ├─ wp-engine-peripherals/      # L1: périphériques & médias (feature: peripherals)
│  ├─ wp-engine-live/             # L1: TV en direct (feature: live)
│  ├─ aurora-p2p/                 # L1: transport P2P (quinn)
│  ├─ aurora-video/               # L1: codec vidéo (mozjpeg)
│  ├─ aurora-viewer/              # L1: visionneuse (wgpu)
│  ├─ aurora-host/                # L1: hôte (xcap / enigo)
│  ├─ wp-engine-remote/           # L1: passerelle distante (feature: remote)
│  ├─ wp-ui-pages/                # L2: pages egui pures
│  ├─ wallpaper-app/              # L2: binaire desktop & CLI
│  └─ wallpaper-android/          # L2: cdylib Android & JNI (sans remote)
├─ ios/ packaging/ assets/ tests/ docs/
├─ Dockerfile                     # Lance --selftest par défaut
├─ .github/workflows/release.yml  # Workflow de publication unifié
└─ CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md / MOBILE.md / LICENSE
```

</details>

---

<a id="quick-start"></a>

## 🚀 Démarrage rapide

### Téléchargements précompilés (recommandé)

Rendez-vous sur la [dernière Release](https://github.com/shuying-code/wallpaper-rs/releases/latest) :

| Plateforme | Portable | Installateur / Packs |
| --- | --- | --- |
| Windows (x64) | [.zip](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-windows-x64.zip) · [exe unique](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-windows-x64.exe) | [setup.exe](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-windows-x64-setup.exe) · [modèles faciaux hors ligne](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-face-model-pack.zip) · [DirectML runtime](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-directml-runtime.zip) |
| macOS (Universal) | [.tar.gz](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-macos-universal.tar.gz) | [.dmg](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-macos-universal.dmg) |
| Linux / Ubuntu (x64) | [.tar.gz](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-linux-x64.tar.gz) | [.deb](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-linux-x64.deb) · [.AppImage](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-linux-x64.AppImage) |
| Android | — | [.apk](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-android-universal.apk) (arm64 / armv7 / x86_64) |
| iOS | — | `WallpaperStudio-unsigned.ipa` (non signé, sideloading requis) |

### Compilation depuis les sources &amp; Docker

Nécessite Rust **1.85+**. Features par défaut : `["sense", "peripherals", "live", "remote"]`.

```bash
# Build complet (target/release/wallpaper-rs[.exe])
cargo build --release

# Build allégé (sans reconnaissance faciale / périphériques / TV / distant)
cargo build --release --no-default-features

# Docker (--selftest par défaut)
docker pull ghcr.io/shuying-code/wallpaper-rs:latest
docker run --rm ghcr.io/shuying-code/wallpaper-rs:latest --selftest
```

> Dépendances Linux : `libxkbcommon-dev libgtk-3-dev libgl1-mesa-dev libayatana-appindicator3-dev libx11-dev libxi-dev libxrandr-dev libxcursor-dev libxinerama-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev`.  
> Mobile : [MOBILE.md](MOBILE.md), [ios/README.md](ios/README.md), [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md).

### Prise en main

1. Dans la **Bibliothèque en ligne**, basculez entre fonds statiques et animés ; un mot-clé interroge tous les sites d'un coup.
2. Dans la **Bibliothèque locale**, choisissez un dossier (albums automatiques) puis cliquez une vignette pour l'appliquer.
3. Dans **Diaporama**, définissez l'intervalle et l'ordre (vidéos locales incluses).
4. Raccourcis : <kbd>←</kbd> / <kbd>→</kbd> précédent/suivant, <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>W</kbd> afficher/masquer la fenêtre, <kbd>Esc</kbd> / <kbd>Ctrl</kbd>+<kbd>Q</kbd> quitter la TV.

---

<a id="platforms"></a>

## 💻 Plateformes prises en charge

| Plateforme | Statut | Implémentation |
| --- | --- | --- |
| Windows x64 | ✅ Vérifié | `SystemParametersInfoW` + `Control Panel\Desktop` ; **animé** : hôte sous icônes + `mpv` (téléchargement auto) |
| macOS (Intel / Apple Silicon) | ✅ Source & CI | `osascript` (System Events) ; **animé** : fenêtre `kCGDesktopWindowLevel` + `mpv` |
| Linux / Ubuntu (x64) | ✅ Source & CI | GNOME `gsettings` (repli `feh`) ; **animé** : X11 `_NET_WM_WINDOW_TYPE_DESKTOP` + `mpv` (sans Wayland) |
| Android | ✅ Vérifié | `WallpaperManager` et `VideoWallpaperService` + OpenGL ; restauration via `BootReceiver` |
| iOS / iPadOS | 🧩 IPA non signé | Build CI (sideloading requis) ; export vers Photos puis réglage manuel |

> [!NOTE]
> **Compatibilité Windows & exécutable autonome**  
> Nécessite **Windows 10** x64 (1803+ recommandé). L'`.exe` unique n'embarque ni mpv, ni WebView2, ni ONNX Runtime, ni DirectML, ni VC++ : mpv et DirectML sont téléchargés à la demande (repli CPU). Le `.zip` et `setup.exe` incluent `vcruntime140*.dll`.

- **Workflow unifié** : [`.github/workflows/release.yml`](.github/workflows/release.yml) (`Release Build`) génère tous les paquets et `SHA256SUMS.txt`.

---

<a id="features"></a>

## 📖 Fonctionnalités détaillées

<details>
<summary><b>Déplier les 5 domaines (Fonds / Musique / Vidéo &amp; TV / Périphériques / Visage)</b></summary>

- **Aurora Glass v3** : thèmes sombre/clair, style, qualité du verre, mouvement réduit et Win11 Mica dans *Paramètres généraux → Apparence*.
- **Bibliothèque en ligne** : **Bing Daily 4K** (`bing.ioliu.cn`), **Netbian** (`pic.netbian.com`), **MoeWalls** (`moewalls.com`) et **MotionBGs** (`motionbgs.com`). Recherche unifiée, favoris, téléchargement MP4 et fonds animés.
- **Fonds animés** : hôte sous les icônes + boucle **mpv** (`--wid`) conservant le ratio, avec reprise automatique après veille.
- **Bibliothèque locale &amp; 5 domaines** : albums pliables par dossier ; réglages isolés pour **Fonds / Musique / Vidéo / Matériel / Visage**. Bascule en mise en page mobile sous `900pt`.
- **Musique** : lecteur local (4 000 titres max) + bibliothèque gratuite **Migu / Mitu / Gequbao** (instance `mpv` indépendante).
- **Vidéo &amp; TV (Windows)** : lecteur local plein écran et 51 chaînes gratuites via WebView2 masqué + `mpv` avec panneau flottant (EPG du jour et qualité).
- **Matériel (Windows)** : ASUS Aura COM avec extinction LED indépendante (Group S0) et Fan Xpert en lecture seule + bouton UAC.
- **Clavier ATK &amp; souris EM915 (Windows)** : contrôle HID direct pour **ATK YOGO75 PRO** (`373B:119B`, 8 onglets et macros `0x2D`) et **Dareu EM915** (`260D:1010`, 6 DPI, LED, 125–1000 Hz, 7 touches, 6 profils).
- **Détection faciale locale** : **YuNet** + **SFace 128-d** &amp; **ArcFace 512-d**, **DirectML GPU** sous Windows et repli `tract-onnx` CPU. Enrôlement 5 angles dans `gallery.json`, fusion multi-images sur **3–4 s** (SFace **45 %**, ArcFace **36 %**). **Sans caméra, la fonction est inactive et n'active jamais de verrouillage d'inactivité.**
- **Utilitaires** : pagination de 48 éléments, cache d'affiches, `Fill / Fit / Stretch / Center / Tile`, démarrage auto, barre système, <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>W</kbd>, Bing du jour, écran de verrouillage Windows et chien de garde sans jeton intégré.

</details>

---

<a id="config"></a>

## ⚙️ Configuration et dossiers

<details>
<summary><b>Déplier les variables d'environnement, chemins et options CLI</b></summary>

| Variable | Description |
| --- | --- |
| `WALLPAPER_MPV` | Chemin personnalisé vers `mpv` |
| `WALLPAPER_MPV_LOG` / `WP_MPV_LOG` | Journal de débogage `mpv` |
| `ORT_DYLIB_PATH` | Chemin vers `onnxruntime.dll` (DirectML GPU) |
| `WALLPAPER_WEBVIEW_DATA_DIR` | Répertoire WebView2 TV en direct |
| `WALLPAPER_UI_STYLE` | Surcharge du style visuel |
| `WALLPAPER_REPORT_TOKEN` | Autorise l'envoi silencieux d'Issues (aucun jeton par défaut) |
| `WALLPAPER_REPORT_NO_SUBMIT` | Désactive l'envoi automatique |
| `WALLPAPER_RS_AUTOSTART` | Marqueur de démarrage auto |
| `WP_SHOT_DIR` / `WP_SHOT_SIZES` / `WP_SHOT_TABS` / `WP_SHOT_SCROLL_Y` / `WP_SHOT_SETTLE_FRAMES` | Paramètres de captures multi-tailles |
| `WP_FACE_TEST_IMAGE` | Image de test de reconnaissance faciale |

Fichier de configuration : Windows `%APPDATA%\wallpaper-rs\config.json` · macOS `~/Library/Application Support/wallpaper-rs/config.json` · Linux `$XDG_CONFIG_HOME/wallpaper-rs/config.json`.

Options CLI (`crates/wallpaper-app/src/main.rs`) : `--selftest`, `--version` / `-V`, `--getwp`, `--managers`, `--apply <PATH>`, `--shots <DIR>`.

</details>

---

<a id="faq"></a>

## ❓ FAQ

<details>
<summary><b>Que faire si <code>mpv</code> ou <code>onnxruntime.dll</code> manquent sur Windows ?</b></summary>
Ils sont téléchargés automatiquement dès la première utilisation (avec repli CPU en Rust pur).
</details>

<details>
<summary><b>Un PC sans caméra est-il verrouillé automatiquement ?</b></summary>
Non. Sans caméra, la détection reste totalement désactivée.
</details>

<details>
<summary><b>Pourquoi certaines chaînes TV demandent une connexion ?</b></summary>
Seules 51 chaînes gratuites sont affichées via WebView2 officiel masqué ; aucun contournement DRM ou d'abonnement n'est effectué.
</details>

<details>
<summary><b>Comment quitter complètement l'application ?</b></summary>
Clic droit sur l'icône dans la barre système puis choisissez de quitter `wallpaper-rs`.
</details>

<details>
<summary><b>Le rapport d'erreur envoie-t-il des données en cachette ?</b></summary>
Non. Aucun jeton n'est intégré ; seul `report.log` est écrit localement et une Issue pré-remplie s'ouvre pour validation.
</details>

---

<a id="docs"></a>

## 📚 Documentation &amp; résumé

- **Workspace parallèle de 17 crates** : intègre 7 crates Aurora derrière la feature `remote` (ignorée sous Android).
- **Workflow unifié** : [`.github/workflows/release.yml`](.github/workflows/release.yml) (`Release Build`).

<details>
<summary><b>Index complet de la documentation</b></summary>

| Fichier | Description |
| --- | --- |
| [docs/用户操作手册.md](docs/用户操作手册.md) | Manuel utilisateur (chinois) |
| [docs/用户操作手册.en.md](docs/用户操作手册.en.md) | Manuel utilisateur (anglais) |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | Guide de retour |
| [docs/README.md](docs/README.md) | Index documentaire |
| [MOBILE.md](MOBILE.md) | Build Android / mobile |
| [ios/README.md](ios/README.md) | Notes iOS |
| [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) | Sideloading IPA depuis Windows |
| [CHANGELOG.md](CHANGELOG.md) | Journal des versions |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Guide de contribution |
| [SECURITY.md](SECURITY.md) | Politique de sécurité |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | Code de conduite |

</details>

---

<a id="community"></a>

## 🤝 Contribuer &amp; retours

Ouvrez une [GitHub Issue](https://github.com/shuying-code/wallpaper-rs/issues/new/choose) après lecture de [FEEDBACK.md](docs/FEEDBACK.md). Journaux stockés dans `%APPDATA%\wallpaper-rs\logs\report.log`.

- 🐞 **Bugs** · 💡 **Idées** · ❓ **Questions**
- 📜 [Changelog](CHANGELOG.md) · 🤝 [Contribuer](CONTRIBUTING.md) · 🔐 [Sécurité](SECURITY.md) · ⚖️ [Code de conduite](CODE_OF_CONDUCT.md) · 📄 [MIT License](LICENSE)

---

<a id="contributors-trends"></a>

## 👥 Contributeurs et tendances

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
  <p>⭐ Si <b>wallpaper-rs</b> vous est utile, pensez à laisser une étoile !</p>
  <p>
    <a href="https://github.com/shuying-code/wallpaper-rs/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/wallpaper-rs/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">Autres projets (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ Haut de page</a>)</p>
