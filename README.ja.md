<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="wallpaper-rs" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <h1>wallpaper-rs</h1>

  <p><b>クロスプラットフォーム壁紙＆マルチドメイン・ワークベンチ · Rust + egui/eframe · Electron 不使用</b><br />
  静止画／動画壁紙、オンライン音楽ライブラリ、ライブTV、周辺機器ライティング制御、ローカル顔認識センシングを単一のネイティブ UI に統合。</p>

  <p>🌐 <b>Language</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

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
    <a href="#highlights"><b>主な特徴</b></a> ·
    <a href="#preview"><b>プレビュー</b></a> ·
    <a href="#architecture"><b>アーキテクチャ</b></a> ·
    <a href="#quick-start"><b>クイックスタート</b></a> ·
    <a href="#features"><b>機能詳細</b></a> ·
    <a href="#config"><b>設定・パス</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#community"><b>フィードバック</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/wallpaper-rs/releases/latest">📥 最新版をダウンロード</a> ·
    <a href="https://github.com/shuying-code/wallpaper-rs/issues/new/choose">🐛 Issue を作成</a> ·
    <a href="docs/用户操作手册.md">📖 ユーザーマニュアル</a> ·
    <a href="CHANGELOG.md">📜 更新履歴</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 目次</kbd></summary>
  <ul>
  <li><a href="#highlights">主な特徴</a></li>
  <li><a href="#preview">プレビュー</a></li>
  <li><a href="#architecture">アーキテクチャ</a></li>
  <li><a href="#quick-start">クイックスタート</a></li>
  <li><a href="#features">機能詳細</a></li>
  <li><a href="#config">設定・パス</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#community">フィードバック</a></li>
  <li><a href="#contributors-trends">コントリビューターとトレンド</a></li>
  </ul>
</details>

---

> [!TIP]
> **ローカルファースト・アカウント不要・サブスク不要・テレメトリなし**  
> 起動時は「オンライン壁紙ライブラリ」を表示します。顔特徴量やサムネイルはローカルにのみ保存され、カメラが無い環境ではアイドルロックを絶対に有効化しません。問題ウォッチドッグには送信トークンを内蔵していません。ライブTVは公式ページを読み込むため、公式アカウントでのログインを求められる場合があります。

---

<a id="highlights"></a>

## ✨ 主な特徴

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>🌌 Aurora Glass v3 インターフェース</h3>
      <p>ダーク「ディープスペース・コックピット」とライト「ムーンミスト・ガラス」の2テーマ。Win11 Mica 背景、ガラス品質調整、モーション軽減に対応。純 Rust + <code>egui</code> で描画し、Electron は一切使用しません。</p>
    </td>
    <td width="50%" valign="top">
      <h3>🖼️ 静止画・動画壁紙のフルスタック管理</h3>
      <p>Bing Daily 4K・Netbian・MoeWalls・MotionBGs を横断検索。デスクトップアイコン層の下に独自ホスト＋<code>mpv</code> を配置して動画壁紙をループ再生（Win / macOS / Linux-X11）。Android は <code>VideoWallpaperService</code> を使用します。</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🎵 音楽・動画・51ch ライブTV</h3>
      <p>ローカルメディア＋ Migu / Mitu / Gequbao の無料オンライン音楽（独立 <code>mpv</code> インスタンス）。Windows では51chの無料ライブTVに対応し、隠し WebView2 公式認証＋ネイティブ <code>mpv</code> 再生と自動フォールバックを提供します。</p>
    </td>
    <td width="50%" valign="top">
      <h3>🎮 ハードウェア照明＆周辺機器ダイレクト制御（Windows）</h3>
      <p>ASUS Aura COM ライティング＆ Fan Xpert（読み取り専用＋UAC 昇格ボタン）。独自 HID で <b>ATK YOGO75 PRO</b> キーボード（8タブ＋マクロ書込）と <b>Dareu EM915</b> マウス（6段階 DPI／照明／ポーリングレート／7キー割当）を直接制御。</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🧠 ローカル・デュアルモデル顔認識</h3>
      <p>内蔵 <b>YuNet</b> 検出＋オンデマンド取得の <b>SFace 128次元</b> &amp; <b>ArcFace 512次元</b> によるマルチフレーム融合。Windows では ONNX Runtime DirectML GPU を優先し、失敗時は純 Rust <code>tract-onnx</code> CPU へ自動フォールバック。</p>
    </td>
    <td width="50%" valign="top">
      <h3>🧱 17-Crate 並列ワークスペース</h3>
      <p>基盤・プラットフォーム・壁紙・認識・周辺機器・ライブTV、そして7つの Aurora リモートデスクトップ Crate からなるフラットな DAG 構成。<code>sense</code> / <code>peripherals</code> / <code>live</code> / <code>remote</code> の任意 feature で高速な増分・クロスビルドを実現。</p>
    </td>
  </tr>
</table>

---

<a id="preview"></a>

## 🖼️ 画面プレビュー

<div align="center">
  <img src="assets/screenshot-online.png" width="100%" alt="オンライン壁紙ライブラリ — Aurora Glass デフォルトホーム" />
  <br /><sub><b>オンライン壁紙ライブラリ（デフォルト）</b> · 静止画・動画の複数サイトを統合検索・プレビュー・適用</sub>
</div>

<br />

<table>
  <tr>
    <td width="50%" align="center">
      <img src="assets/screenshot-library.png" width="100%" alt="ローカル壁紙ライブラリ" />
      <br /><sub><b>ローカル壁紙ライブラリ</b> · フォルダ別アルバムとページング遅延読込</sub>
    </td>
    <td width="50%" align="center">
      <img src="assets/screenshot-slideshow.png" width="100%" alt="スライドショーと動画壁紙" />
      <br /><sub><b>スライドショー・動画壁紙</b> · 動画混在再生とポスターキャッシュでチラつき防止</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="assets/screenshot-lighting.png" width="100%" alt="照明と Aura Sync" />
      <br /><sub><b>ハードウェア領域</b> · 照明＆ Aura Sync／周辺機器制御</sub>
    </td>
    <td width="50%" align="center">
      <img src="assets/screenshot-sense.png" width="100%" alt="ローカル顔認識センシング" />
      <br /><sub><b>スマートセンシング</b> · デュアルモデル顔認識とロックポリシー</sub>
    </td>
  </tr>
</table>

<details>
<summary><b>📸 その他のスクリーンショットを展開（音楽／動画／設定／モバイル）</b></summary>

<br />

| 音楽プレーヤー | 動画プレーヤー |
| :---: | :---: |
| ![音楽](assets/screenshot-music.png) | ![動画](assets/screenshot-video.png) |

| 一般設定 | 壁紙設定（専用ページ） |
| :---: | :---: |
| ![一般設定](assets/screenshot-settings.png) | ![壁紙設定](assets/screenshot-settings-wallpaper.png) |

| モバイル・ライブラリ | モバイル・音楽 | モバイル・設定 |
| :---: | :---: | :---: |
| ![モバイルライブラリ](assets/screenshot-mobile-library.png) | ![モバイル音楽](assets/screenshot-mobile-music.png) | ![モバイル設定](assets/screenshot-mobile-settings.png) |

</details>

---

<a id="architecture"></a>

## 🏗️ アーキテクチャ設計

**17-Crate 並列ワークスペース階層構造**

```mermaid
flowchart TB
    subgraph L0["L0 基盤層（高速に .rmeta を出力）"]
        DOM["wp-domain"]
        KIT["wp-ui-kit"]
        APROTO["aurora-proto"]
        ACCORE["aurora-client-core"]
        KIT --> DOM
    end

    subgraph L1["L1 プラットフォーム・並列ドメインエンジン層"]
        INF["wp-infra-platform"]
        EW["wp-engine-wallpaper"]
        ES["wp-engine-sense (opt)"]
        EP["wp-engine-peripherals (opt)"]
        EL["wp-engine-live (opt)"]
        subgraph Aurora["Aurora リモートデスクトップ層（feature: remote）"]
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

    subgraph L2["L2 ページ＆マルチプラットフォーム入口"]
        PAGES["wp-ui-pages (純 egui ページ)"]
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
        AND -.->|"live (remote なし)"| EL
    end
```

### 技術スタック

| レイヤー | 技術・説明 |
| --- | --- |
| GUI フレームワーク | `eframe 0.29` / `egui 0.29`（`glow`＋内蔵 CJK フォント、Aurora Glass v3 トークン） |
| 画像処理 | `image 0.25`（jpeg/png/webp/bmp/gif/tiff）、`zune-jpeg`、`moxcms`（release で `opt-level = 3` 固定） |
| 推論・センシング | 内蔵 YuNet＋オンデマンド SFace / ArcFace；Windows は `ort 2.0.0-rc.10`（DirectML）優先、純 Rust `tract-onnx 0.23` CPU フォールバック |
| カメラ・メディア・TV | `nokhwa 0.10`、外部 `mpv`（JSON IPC / `--wid`）、Windows `wry 0.57.3` + `tao 0.37.3`（WebView2） |
| 通信・シリアライズ | `ureq 2`（TLS + native-certs + cookies）、`serde` / `serde_json`、`sha2 0.10`、`url 2`、`semver 1` |
| OS 統合 | `tray-icon 0.26`、`global-hotkey 0.6`、`rfd 0.14`、`windows 0.62` / `winreg 0.52`、`objc 0.2`、`gtk 0.18` |
| モバイル | `winit 0.30`（`android-native-activity`）、`jni 0.22`、`android_logger`、`ios/`（XcodeGen） |

<details>
<summary><b>🧩 17-Crate 分割の理由・依存グラフ・ディレクトリ構成を展開</b></summary>

#### なぜ Crate 単位で分割するのか — Cargo Workspace の並列ビルド

Cargo の並列コンパイルと増分キャッシュの単位は **Crate** です。単一 Crate 内では型検査や借用検査がシングルスレッドで実行され、1行変更しただけで全体が再ビルドされます。フラットな DAG 構成に分割すれば、軽量な L0 Crate が `.rmeta` を出力した時点で（LLVM コード生成を待たずに）独立した下流 Crate を全 CPU コアで並列コンパイルできます。さらに `default-members`・条件依存・任意 feature・階層プロファイル（`dev` / `release-fast` / `release` の `lto = "thin"`）によりビルド時間を大幅に短縮できます。

```mermaid
flowchart BT
    subgraph L0["L0: 軽量基盤層（1–2s で .rmeta 生成）"]
        wp_domain["wp-domain (ドメインモデル)"]
        wp_ui_kit["wp-ui-kit (テーマ部品)"]
        aurora_proto["aurora-proto (プロトコル)"]
        aurora_client_core["aurora-client-core (クライアントコア)"]
    end

    subgraph L1["L1: マルチコア並列エンジン（重い依存を隔離）"]
        wp_infra_platform["wp-infra-platform (windows/gtk/objc)"]
        wp_engine_wallpaper["wp-engine-wallpaper (ureq/image)"]
        wp_engine_sense["wp-engine-sense (tract-onnx/ort/nokhwa)"]
        wp_engine_peripherals["wp-engine-peripherals (Aura/ATK/EM915)"]
        wp_engine_live["wp-engine-live (wry/tao WebView2)"]

        subgraph L1R["L1R: Aurora リモートデスクトップ（feature: remote）"]
            aurora_p2p["aurora-p2p (quinn)"]
            aurora_video["aurora-video (wgpu/mozjpeg)"]
            aurora_viewer["aurora-viewer (ビューア)"]
            aurora_host["aurora-host (xcap/enigo)"]
            wp_engine_remote["wp-engine-remote (ブリッジ)"]
        end
    end

    subgraph L2["L2: 純 UI ページ＆ターゲット別シェル"]
        wp_ui_pages["wp-ui-pages (純 egui ページ)"]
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

| 層／Crate | 隔離された重い依存・境界 | ビルド・保守上の利点 |
| --- | --- | --- |
| **L0 基盤**：`wp-domain`, `wp-ui-kit`, `aurora-proto`, `aurora-client-core` | 重い OS／通信依存ゼロ | 1–2 秒で `.rmeta` 生成。逆依存を解消 |
| **L1 並列**：`wp-infra-platform` | `windows` / `gtk` / `objc` / トレイ / ホットキー / 電源・Mica | プラットフォーム固有依存を一箇所に集約 |
| `wp-engine-wallpaper` | `ureq` / `image` / 壁紙ホスト・アルバム・サムネイル | 壁紙本線を独立して増分ビルド |
| `wp-engine-sense` | `tract-onnx` / `ort` DirectML / `nokhwa` | 最重量の ML 依存を隔離（`sense` で切替） |
| `wp-engine-peripherals` | Aura COM / ATK / EM915 HID / 音楽・動画 | 並列ビルド可能（`peripherals` で切替） |
| `wp-engine-live` | `wry` / `tao` WebView2 | Windows ライブTV専用（`live` で切替） |
| Aurora 群：`aurora-p2p`, `aurora-video`, `aurora-viewer`, `aurora-host`, `wp-engine-remote` | `quinn` / `wgpu` / `mozjpeg` / `xcap` / `enigo` | 計7つのリモートデスクトップ Crate（`remote` で一括除外可能） |
| `wp-ui-pages` | `wp-domain`, `wp-ui-kit`, 任意 `wp-engine-remote`, `eframe`/`egui` のみ | 他5エンジンから完全分離された純 UI 層 |
| **ターゲット別シェル**：`wallpaper-app` | デスクトップ純 `bin`（`wallpaper-rs`） | `sense` / `peripherals` / `live` / `remote`（既定すべて有効） |
| `wallpaper-android` | 独立 `cdylib`（`libwallpaper_rs.so`）＆ JNI | `sense` / `peripherals` / `live` のみ（`remote` 除外） |

#### ディレクトリ構成

```text
wallpaper-rs/
├─ Cargo.toml                     # Workspace ルート（default-members: crates/wallpaper-app）
├─ Cargo.lock
├─ README.md                      # 簡体字中国語 README（他に en / zh-TW / ja / ko / ru / es / fr / de / pt-BR）
├─ crates/
│  ├─ wp-domain/                  # L0: 設定・契約・ドメインモデル・パス・診断
│  ├─ wp-ui-kit/                  # L0: テーマトークン・Aurora Glass UI部品・スクショ補助
│  ├─ aurora-proto/               # L0: リモートデスクトップ・プロトコル定義
│  ├─ aurora-client-core/         # L0: リモートデスクトップ・クライアントコア
│  ├─ wp-infra-platform/          # L1: 自動起動・昇格・ホットキー・権限・電源・トレイ・Mica
│  ├─ wp-engine-wallpaper/        # L1: 静止画／動画壁紙・アルバム・全スキャン・サムネイル・オンライン取得
│  ├─ wp-engine-sense/            # L1: 顔認識エンジン（feature: sense）
│  ├─ wp-engine-peripherals/      # L1: 周辺機器＆メディア（feature: peripherals）
│  ├─ wp-engine-live/             # L1: ライブTVエンジン（feature: live）
│  ├─ aurora-p2p/                 # L1: Aurora P2P 転送（quinn）
│  ├─ aurora-video/               # L1: Aurora 動画コーデック（mozjpeg）
│  ├─ aurora-viewer/              # L1: Aurora ビューア（wgpu）
│  ├─ aurora-host/                # L1: Aurora ホスト（xcap / enigo）
│  ├─ wp-engine-remote/           # L1: リモートデスクトップ・ブリッジ（feature: remote）
│  ├─ wp-ui-pages/                # L2: 純 egui ページ群
│  ├─ wallpaper-app/              # L2: デスクトップ入口＆CLI診断
│  └─ wallpaper-android/          # L2: Android 独立 cdylib & JNI（remote なし）
├─ ios/                           # iOS XcodeGen プロジェクト＆Windowsサイドロード手順
├─ packaging/                     # 各OS向けパッケージングスクリプト
├─ assets/                        # スクリーンショット・画像リソース
├─ tests/                         # 結合テスト
├─ docs/                          # ユーザーマニュアル（中／英）・フィードバックガイド
├─ Dockerfile                     # コンテナビルド（既定で --selftest 実行）
├─ .github/workflows/release.yml  # 統合リリースワークフロー
└─ CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md / MOBILE.md / LICENSE
```

</details>

---

<a id="quick-start"></a>

## 🚀 クイックスタート

### ビルド済みバイナリのダウンロード（推奨）

[最新 Release](https://github.com/shuying-code/wallpaper-rs/releases/latest) から各プラットフォーム用ファイルを取得できます：

| プラットフォーム | ポータブル版 | インストーラ・追加パック |
| --- | --- | --- |
| Windows (x64) | [.zip](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-windows-x64.zip) · [単体 exe](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-windows-x64.exe) | [setup.exe](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-windows-x64-setup.exe) · [オフライン顔モデルパック](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-face-model-pack.zip) · [DirectML ランタイム](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-directml-runtime.zip) |
| macOS (Universal, Intel+M系) | [.tar.gz](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-macos-universal.tar.gz) | [.dmg](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-macos-universal.dmg) |
| Linux / Ubuntu (x64) | [.tar.gz](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-linux-x64.tar.gz) | [.deb](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-linux-x64.deb) · [.AppImage](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-linux-x64.AppImage) |
| Android | — | [.apk](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-android-universal.apk)（arm64 / armv7 / x86_64） |
| iOS | — | `WallpaperStudio-unsigned.ipa`（未署名、自己署名サイドロードが必要） |

### ソースビルド＆コンテナ自己診断

Rust **1.85+** が必要です。`default-members = ["crates/wallpaper-app"]`、既定で `["sense", "peripherals", "live", "remote"]` が有効です。

```bash
# フル機能デスクトップビルド（出力：target/release/wallpaper-rs[.exe]）
cargo build --release

# 軽量ビルド（顔認識・周辺機器・ライブTV・リモートデスクトップを除外）
cargo build --release --no-default-features

# Docker イメージ（既定で --selftest 実行）
docker pull ghcr.io/shuying-code/wallpaper-rs:latest
docker run --rm ghcr.io/shuying-code/wallpaper-rs:latest --selftest
```

> Linux 必須パッケージ：`libxkbcommon-dev libgtk-3-dev libgl1-mesa-dev libayatana-appindicator3-dev libx11-dev libxi-dev libxrandr-dev libxcursor-dev libxinerama-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev`。  
> モバイルビルド手順は [MOBILE.md](MOBILE.md)、[ios/README.md](ios/README.md)、[ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) を参照してください。

### 基本操作

1. 起動直後は「**オンライン壁紙ライブラリ**」が表示されます。「静止画／動画」を切り替え、1回の検索で該当カテゴリの全サイトを横断検索できます。
2. 「**ローカル壁紙ライブラリ**」でフォルダを選ぶとサブフォルダ単位でアルバム化されます。サムネイルをクリックで適用（動画は動画壁紙に設定）。
3. 「**スライドショー**」で間隔と順番を選んで開始（ローカル動画も混在可能）。
4. ショートカット：<kbd>←</kbd> / <kbd>→</kbd> で前後切替、グローバルホットキー <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>W</kbd> で表示／非表示、ライブTVは <kbd>Esc</kbd> または <kbd>Ctrl</kbd>+<kbd>Q</kbd> で終了。

---

<a id="platforms"></a>

## 💻 対応プラットフォーム

| プラットフォーム | 状態 | 壁紙適用方式 |
| --- | --- | --- |
| Windows x64 | ✅ ビルド検証済 | `SystemParametersInfoW` + `Control Panel\Desktop`；**動画壁紙**：アイコン層下の独自ホスト＋`mpv` ループ（不足時は自動取得） |
| macOS（Intel / Apple Silicon） | ✅ ソース・CI ビルド | `osascript`（System Events）；**動画壁紙**：`kCGDesktopWindowLevel` 枠なしウィンドウ＋`mpv` |
| Linux / Ubuntu (x64) | ✅ ソース・CI ビルド | GNOME `gsettings`（`feh` フォールバック）；**動画壁紙**：X11 `_NET_WM_WINDOW_TYPE_DESKTOP`＋`mpv`（Wayland 未対応） |
| Android | ✅ 実機検証済 | 静止画は `WallpaperManager`；動画は `VideoWallpaperService` + OpenGL アスペクト比維持；`BootReceiver` で自動復旧 |
| iOS / iPadOS | 🧩 未署名 IPA | CI が未署名 `WallpaperStudio-unsigned.ipa` を生成（要自己署名サイドロード）；OS制約により写真へ書出し後手動設定 |

> [!NOTE]
> **Windows 互換性と単体 exe について**  
> x64 向け **Windows 10** 以降必須（1803以降推奨、`mpv` 展開に `tar.exe` を使用）。単体 `.exe` には mpv・WebView2 Runtime・ONNX Runtime・DirectML・VC++ ランタイムを含みません。不足した mpv は `%LOCALAPPDATA%\wallpaper-rs\mpv-runtime\<version>` へ自動ダウンロードされ、DirectML もオンデマンド取得（失敗時は CPU へフォールバック）します。zip / setup.exe には `vcruntime140*.dll` を同梱しています。

- **統合リリースワークフロー**：[`.github/workflows/release.yml`](.github/workflows/release.yml)（`Release Build`）が全プラットフォームのパッケージ、GHCR イメージ、`SHA256SUMS.txt` を自動生成します。

---

<a id="features"></a>

## 📖 機能詳細

<details>
<summary><b>5つの機能ドメインの詳細を展開（壁紙／音楽／動画＆ライブTV／周辺機器／顔認識）</b></summary>

- **Aurora Glass v3 UI**：ダーク「ディープスペース・コックピット」とライト「ムーンミスト・ガラス」の2テーマ。一般設定 → 外観でテーマ・スキン・ガラス品質・モーション軽減・Win11 Mica を即時切替可能。
- **オンライン壁紙ライブラリ**：**Bing Daily 4K**（`bing.ioliu.cn`）・**Netbian**（`pic.netbian.com`）・**MoeWalls**（`moewalls.com`）・**MotionBGs**（`motionbgs.com`）の4サイトを静止画／動画別に統合。横断検索・お気に入り・キャッシュ削除・MP4 ダウンロード・動画壁紙適用に対応。
- **動画壁紙**：デスクトップアイコン層の下に独自ホスト＋**mpv** を生成してアスペクト比を維持したままループ再生。スリープ復帰・解像度変更時に自動再構築します。macOS / Linux は別途 `mpv` を導入してください。
- **ローカル壁紙ライブラリ＆5ドメイン構成**：フォルダ別折りたたみアルバム＋ページング遅延読込。**壁紙／音楽／動画／ハードウェア／顔認識**の5ドメインが独立した設定を持ち、幅 `< 900pt` でモバイル向けレイアウトに自動切替。
- **音楽プレーヤー＆音楽館**：ローカル音楽（上限 4,000 曲）と、**Migu / Mitu / Gequbao** の無料オンライン音楽館（VIP・試聴・バナーを自動除外）を統合。オンライン側は**独立した mpv インスタンス**で再生し、ローカル再生と干渉しません。
- **動画プレーヤー＆ライブTV（Windows）**：独立ウィンドウ全画面対応のローカル動画プレーヤー。ライブTVは64ch中51chの無料チャンネルを隠し WebView2 公式認証＋`mpv` で再生。マウス操作やキー入力で番組表・画質切替パネルを表示し、5秒で自動収納。WebView2 データは `WALLPAPER_WEBVIEW_DATA_DIR` で変更可能。
- **ハードウェア領域（Windows）**：ASUS Aura COM（`AsRogAuraService.ServiceMediator.1`）による機器別 LED 制御（Group S0 独立消灯）。Fan Xpert は読み取り専用＋UAC 管理者再起動ボタンを提供。
- **ATK キーボード（Windows）**：**ATK YOGO75 PRO**（`373B:119B`）を独自 HID で直接制御（8タブ：照明／キーマップ／高度キー／ドットマトリクス／性能／`0x2D` マクロ書込／プロファイル／テスト）。書込前に自動バックアップ。
- **EM915 マウス（Windows）**：**Dareu EM915**（`260D:1010`）を独自 HID で直接制御。6段階 DPI（100–9800）・4種照明・125–1000Hz ポーリングレート・7キー完全割当・6プロファイルに対応。
- **スマートセンシング（ローカル顔認識）**：内蔵 **YuNet**＋オンデマンド **SFace 128次元** &amp; **ArcFace 512次元**。Windows は **ONNX Runtime DirectML GPU** 優先、純 Rust `tract-onnx` CPU フォールバック。**1280×720 MJPEG** 優先で5角度登録し、ローカル `%APPDATA%\wallpaper-rs\faces\gallery.json` のみに保存。**3–4秒**のマルチフレーム品質加重融合（SFace 既定 **45%**、ArcFace **36%**、連続5回失敗で即ロック）。**カメラが無い環境では絶対に動作せず、キーボード／マウス無操作ロックにも切り替えません**。マスタースイッチで即時停止可能。
- **その他のデスクトップ機能**：48枚/ページの遅延読込、ポスターキャッシュによるチラつき防止、`Fill / Fit / Stretch / Center / Tile`、自動起動、トレイ常駐、<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>W</kbd> ホットキー、Bing 毎日壁紙、Windows ロック画面設定、トークン非内蔵の問題ウォッチドッグ。

</details>

---

<a id="config"></a>

## ⚙️ 設定・ディレクトリ

<details>
<summary><b>環境変数・データディレクトリ・CLI 診断・データソースを展開</b></summary>

### 主な環境変数

| 変数 | 説明 |
| --- | --- |
| `WALLPAPER_MPV` | カスタム `mpv` 実行ファイルのパス |
| `WALLPAPER_MPV_LOG` / `WP_MPV_LOG` | `mpv` デバッグログ出力先 |
| `ORT_DYLIB_PATH` | 既存の `onnxruntime.dll` パス（DirectML GPU 用） |
| `WALLPAPER_WEBVIEW_DATA_DIR` | Windows ライブTV用 WebView2 データディレクトリ（RAMディスク可） |
| `WALLPAPER_UI_STYLE` | UI スキンの上書き |
| `WALLPAPER_REPORT_TOKEN` | 明示設定時のみ問題ウォッチドッグのサイレント Issue 投稿を許可（既定なし） |
| `WALLPAPER_REPORT_NO_SUBMIT` | 自動送信を無効化 |
| `WALLPAPER_RS_AUTOSTART` | 自動起動マーカー |
| `WP_SHOT_DIR` / `WP_SHOT_SIZES` / `WP_SHOT_TABS` / `WP_SHOT_SCROLL_Y` / `WP_SHOT_SETTLE_FRAMES` | マルチサイズ UI スクリーンショット用設定 |
| `WP_FACE_TEST_IMAGE` | 顔認識テスト画像パス |

### 設定＆データディレクトリ

| プラットフォーム | 設定ファイルパス |
| --- | --- |
| Windows | `%APPDATA%\wallpaper-rs\config.json` |
| macOS | `~/Library/Application Support/wallpaper-rs/config.json` |
| Linux | `$XDG_CONFIG_HOME/wallpaper-rs/config.json`（既定 `~/.config/wallpaper-rs/config.json`） |

その他（Windows）：
- オンデマンド `mpv`：`%LOCALAPPDATA%\wallpaper-rs\mpv-runtime\<version>`
- ONNX Runtime + DirectML：`%LOCALAPPDATA%\wallpaper-rs\runtimes\onnxruntime-directml\1.22.0-dml1.15.4`
- WebView2 キャッシュ：`%LOCALAPPDATA%\wallpaper-rs\webview2`
- 顔データ・サムネイル：`%APPDATA%\wallpaper-rs\faces\gallery.json`, `faces/thumbs/`（任意：`faces/strangers/`）
- キーボードバックアップ：`%APPDATA%\wallpaper-rs\armoury\keyboard\*.json`
- ポスターキャッシュ：`%APPDATA%\wallpaper-rs\live_posters\`, `lock_posters\`
- ログ：`%APPDATA%\wallpaper-rs\logs\report.log`

### CLI 診断オプション（`crates/wallpaper-app/src/main.rs`）

| オプション | 説明 |
| --- | --- |
| `--selftest` | 設定シリアライズ往復＋画像デコーダ自己診断 |
| `--version` / `-V` | バージョン表示 |
| `--getwp` | 現在のデスクトップ壁紙パスを出力 |
| `--managers` | 競合する他社壁紙マネージャーを検出 |
| `--apply <PATH>` | 指定画像を `Fill` モードで壁紙に設定し再読込確認 |
| `--shots <DIR>` | スマホ／タブレット／ノート／デスクトップ各サイズで UI スクショ出力 |

### 検証手順

- `wallpaper-rs --selftest` で `[PASS] config serialize + roundtrip` と `[PASS] image decoder available`（終了コード `0`）を確認。
- Docker イメージは既定で `--selftest` を実行。
- `cargo run --release -- --shots ./shots` でレスポンシブ表示を確認。

</details>

---

<a id="faq"></a>

## ❓ よくある質問

<details>
<summary><b>Windows 単体 exe に <code>mpv</code> や <code>onnxruntime.dll</code> が無い場合は？</b></summary>
手動導入は不要です。初回利用時に mpv を最速ミラーから自動ダウンロードし、GPU 顔認識有効時は ONNX Runtime + DirectML も自動取得します（失敗時は純 Rust CPU 推論に自動切替）。
</details>

<details>
<summary><b>カメラが無くても顔ロックや無操作ロックが働きますか？</b></summary>
いいえ。カメラが無い場合、スマートセンシングは完全に無効となり、キーボード／マウス無操作ロックに切り替わることもありません。
</details>

<details>
<summary><b>ライブTVで一部チャンネルが見られない・ログインを求められる理由は？</b></summary>
51chの無料チャンネルのみを表示しています。隠し WebView2 で公式ページを認証しており、DRM や会員制限の回避は行いません。高画質など一部は公式アカウントログインが必要です。
</details>

<details>
<summary><b>トレイ最小化ではなくアプリを完全終了するには？</b></summary>
右上の `×` は既定でシステムトレイへ格納されます。トレイアイコンを右クリックし「Exit / 終了 wallpaper-rs」を選択してください。
</details>

<details>
<summary><b>問題レポートはデータを無断送信したりトークンを内蔵していますか？</b></summary>
いいえ。トークンは一切内蔵していません。ローカルの `report.log` に保存し、確認用の GitHub Issue 画面を開くだけです。明示的に `WALLPAPER_REPORT_TOKEN` を設定した場合のみサイレント送信されます。
</details>

---

<a id="docs"></a>

## 📚 ドキュメント＆更新概要

- **17-Crate 並列 Cargo Workspace**：7つの Aurora リモートデスクトップ Crate を任意 `remote` feature で統合（Android ではスキップ）。
- **統合リリースワークフロー**：[`.github/workflows/release.yml`](.github/workflows/release.yml)（`Release Build`）が全プラットフォーム向け配布物と `SHA256SUMS.txt` を自動生成。
- **ソースコード詳細コメント**：ワークスペース内 Rust ソースに中国語コメントを整備。

<details>
<summary><b>ドキュメント一覧を展開</b></summary>

| ファイル | 内容 |
| --- | --- |
| [docs/用户操作手册.md](docs/用户操作手册.md) | 中国語ユーザーマニュアル |
| [docs/用户操作手册.en.md](docs/用户操作手册.en.md) | 英語ユーザーマニュアル |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | フィードバックガイド |
| [docs/README.md](docs/README.md) | ドキュメント一覧 |
| [MOBILE.md](MOBILE.md) | Android／モバイル向けビルド手順 |
| [ios/README.md](ios/README.md) | iOS プロジェクト説明 |
| [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) | Windows からの iOS IPA サイドロード手順 |
| [CHANGELOG.md](CHANGELOG.md) | 更新履歴 |
| [CONTRIBUTING.md](CONTRIBUTING.md) | コントリビュートガイド |
| [SECURITY.md](SECURITY.md) | セキュリティポリシー |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | 行動規範 |

</details>

---

<a id="community"></a>

## 🤝 貢献とフィードバック

不具合やご要望は [フィードバックガイド](docs/FEEDBACK.md) をご確認のうえ [GitHub Issues](https://github.com/shuying-code/wallpaper-rs/issues/new/choose) へお寄せください。異常ログは `%APPDATA%\wallpaper-rs\logs\report.log` に保存されます。

- 🐞 **バグ報告** · 💡 **機能提案** · ❓ **質問**（通常週次で対応）
- 📜 [更新履歴](CHANGELOG.md) · 🤝 [コントリビュート](CONTRIBUTING.md) · 🔐 [セキュリティ](SECURITY.md) · ⚖️ [行動規範](CODE_OF_CONDUCT.md) · 📄 [MIT License](LICENSE)

---

<a id="contributors-trends"></a>

## 👥 コントリビューターとトレンド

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
  <p>⭐ <b>wallpaper-rs</b> が役に立ったら、ぜひ Star で応援してください！</p>
  <p>
    <a href="https://github.com/shuying-code/wallpaper-rs/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/wallpaper-rs/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">他のオープンソースプロジェクト (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ トップへ戻る</a>)</p>
