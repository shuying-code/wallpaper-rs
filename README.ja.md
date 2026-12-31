# wallpaper-rs

<p align="center">🌐 <b>语言 / Language</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

**Rust + egui/eframe** で作られた**クロスプラットフォームのデスクトップ壁紙＆統合ワークベンチアプリ**（Windows / macOS / Linux / Android）。1 つの UI で**固定壁紙**・**スライドショー**・**ライブ壁紙**（動画）・**ローカル/オンライン音楽ライブラリ**・**ローカル動画/テレビライブ**・**周辺機器 LED/HID 制御**・**ローカル顔認識プレゼンス検知**を利用できます。既定で「**オンラインライブラリ**」を開き、**ログイン・サブスク・テレメトリなし**。テレビライブは公式ページを利用し、公式ログインが必要な場合があります。

<p>
  <img alt="Release Build" src="https://github.com/shuying-code/wallpaper-rs/actions/workflows/release.yml/badge.svg">
  <img alt="Rust" src="https://img.shields.io/badge/rust-1.85%2B-orange">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux%20%7C%20Android%20%7C%20iOS-2f6fed">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green">
  <img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/wallpaper-rs?display_name=tag">
  <img alt="Downloads" src="https://img.shields.io/github/downloads/shuying-code/wallpaper-rs/total?color=green">
</p>

<p align="center"><img src="assets/screenshot-online.png" width="100%" alt="オンラインライブラリ"></p>
<p align="center"><img src="assets/screenshot-library.png" width="49%" alt="ライブラリ"> <img src="assets/screenshot-slideshow.png" width="49%" alt="スライドショー"></p>

---

## wallpaper-rs を選ぶ理由

- **軽量ネイティブ・Electron 不使用**：Rust + egui/eframe と内蔵 CJK フォント。Windows テレビライブのみ必要に応じてシステム WebView2 / mpv を使用。
- **5 セクション統合ワークベンチ**：壁紙・音楽・動画・ハードウェア・顔認識を 1 アプリに集約し、狭幅ではモバイル向け下部バーへ自動切替。
- **ローカル・プライバシー優先**：アカウントやテレメトリ無し。顔データは端末内のみ、カメラ無しでアイドルロックは行わず、レポート Token も既定では内蔵しません。
- **10-Crate 並列 Cargo Workspace**：`sense` / `peripherals` / `live` feature によるビルド切替に対応。

---

## 機能

- **Aurora Glass v3 UI**：ダーク/ライト両テーマ、ガラス強度、モーション軽減、Windows 11 22H2+ Mica 対応。
- **オンラインライブラリ（既定ホーム）**：Bing 日替わり 4K（`bing.ioliu.cn`）・Netbian・MoeWalls・MotionBGs を静的/動画別に統合検索・ページング・お気に入り・原図/MP4 保存・壁紙/ロック画面/ライブ設定。
- **ライブ壁紙（Windows / macOS / Linux-X11 / Android）**：アイコン層の下の自前ホスト + `mpv`（Android は `VideoWallpaperService` + OpenGL 等比表示）。スリープ復帰時の自動再構築とポスターキャッシュ。**mpv 非同梱**（Windows は初回にミラー計測して自動取得）。
- **ローカルライブラリ・スライドショー**：フォルダ別アルバム、48 件ページング、動画混在スライドショー、Fill/Fit/Stretch/Center/Tile。
- **音楽・動画・テレビライブ**：ローカル音楽（上限 4000 曲）+ 独立 mpv オンライン音楽庫（Migu/QQMP3/Gequbao）；ローカル動画；Windows 64 チャンネル（51 無料）テレビライブ（WebView2 公式認証、DRM 回避なし）。
- **ハードウェア（Windows）**：ASUS Aura COM（機器別消灯）、Fan Xpert（読み取り専用 + UAC 再起動）、ATK YOGO75 PRO HID（`373B:119B`、書込前バックアップ）、Dareu EM915 HID（`260D:1010`）。
- **顔認識プレゼンス検知**：内蔵 YuNet + 自動取得 SFace 128D / ArcFace 512D。Windows DX12 GPU では ONNX Runtime DirectML 優先（失敗時 `tract-onnx` CPU）。5 角度登録・複数フレーム融合・総スイッチ搭載。
- **常駐・看門狗**：自動起動、トレイ格納（Win11 `IsPromoted`）、`Ctrl+Alt+W`、`←`/`→`、Bing 毎日壁紙、ロック画面設定、クラッシュ看門狗（`report.log` 保存 + 事前入力済み Issue を開く）。

---

## 技術スタックとアーキテクチャ

| 層 | 技術 |
| --- | --- |
| GUI / 画像 | `eframe 0.29` / `egui 0.29`、`image 0.25`、`zune-jpeg`、`moxcms` |
| 推論 / 検知 | YuNet + SFace/ArcFace、`ort 2.0.0-rc.10`（DirectML）、`tract-onnx 0.23`、`nokhwa 0.10` |
| メディア / ライブ / 通信 | 外部 `mpv`、`wry 0.57.3` + `tao 0.37.3`（WebView2）、`ureq 2`、`serde`、`sha2` |
| OS / モバイル | `tray-icon 0.26`、`global-hotkey 0.6`、`rfd 0.14`、`windows 0.62`、`winit 0.30`、`jni 0.22` |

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

## GUI 概要

デスクトップは 2 階層サイドバー（壁紙/音楽/動画/ハードウェア/顔認識 + 一般設定/概要）、幅 `900pt` 未満では下部タブバーへ切替。

| ライブラリ | スライドショー |
| --- | --- |
| ![ライブラリ](assets/screenshot-library.png) | ![スライドショー](assets/screenshot-slideshow.png) |

| 音楽 | 動画 |
| --- | --- |
| ![音楽](assets/screenshot-music.png) | ![動画](assets/screenshot-video.png) |

| 顔認識 | ライティング & Aura Sync |
| --- | --- |
| ![顔認識](assets/screenshot-sense.png) | ![ライティング](assets/screenshot-lighting.png) |

| 一般設定 | 壁紙設定 |
| --- | --- |
| ![一般設定](assets/screenshot-settings.png) | ![壁紙設定](assets/screenshot-settings-wallpaper.png) |

---

## 対応プラットフォーム

| プラットフォーム | 状態 | 実装 |
| --- | --- | --- |
| Windows x64 | ✅ 検証済み | `SystemParametersInfoW` + レジストリ；自前ホスト + 自動取得 `mpv` |
| macOS（Universal） | ✅ ソース & CI | `osascript`；`kCGDesktopWindowLevel` + システム `mpv` |
| Linux / Ubuntu (x64) | ✅ ソース & CI | `gsettings` / `feh`；X11 デスクトップ + `mpv`（Wayland 非対応） |
| Android | ✅ 実機検証済み | `WallpaperManager` + `VideoWallpaperService` + `BootReceiver` |
| iOS / iPadOS | 🧩 未署名 IPA | `WallpaperStudio-unsigned.ipa`（要署名サイドロード） |

> Windows 単体 exe には mpv・WebView2・ONNX Runtime・DirectML・VC++ ランタイムは含まれません。詳細は同梱 `THIRD-PARTY-NOTICES.md`。

---

## ビルド

Rust **1.85+**（`edition = "2021"`）が必要です。

```bash
cargo build --release                        # 全機能
cargo build --release --no-default-features  # 最小構成
```

Android: [MOBILE.md](MOBILE.md)、iOS: [ios/README.md](ios/README.md) / [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md)。

---

## 配布バイナリ / クロスプラットフォーム成果物

[最新 Release](https://github.com/shuying-code/wallpaper-rs/releases/latest) から取得：Windows（`.zip` / `.exe` / `setup.exe` / 顔モデル / DirectML）、macOS（`.tar.gz` / `.dmg`）、Linux（`.tar.gz` / `.deb` / `.AppImage`）、Android `.apk`、iOS 未署名 IPA。

統一ワークフロー：[`.github/workflows/release.yml`](.github/workflows/release.yml)（`Release Build`）。

```bash
docker pull ghcr.io/shuying-code/wallpaper-rs:latest
docker run --rm ghcr.io/shuying-code/wallpaper-rs:latest --selftest
```

---

## 使い方

1. 起動直後の「オンラインライブラリ」で検索・原図/MP4 保存・適用。
2. 「ローカルライブラリ」でフォルダを選択し、サムネイルをクリックして適用。
3. 「スライドショー」で動画混在の自動切替。`←`/`→`、`Ctrl+Alt+W`、ライブ終了 `Esc`/`Ctrl+Q`。詳細：[docs/用户操作手册.en.md](docs/用户操作手册.en.md)。

---

## 設定

主な環境変数：`WALLPAPER_MPV`、`WALLPAPER_MPV_LOG` / `WP_MPV_LOG`、`ORT_DYLIB_PATH`、`WALLPAPER_WEBVIEW_DATA_DIR`、`WALLPAPER_UI_STYLE`、`WALLPAPER_REPORT_TOKEN`、`WALLPAPER_REPORT_NO_SUBMIT`、`WALLPAPER_RS_AUTOSTART`、`WP_SHOT_*`、`WP_FACE_TEST_IMAGE`。

---

## ワークスペースとデータディレクトリ

| プラットフォーム | 設定ファイル |
| --- | --- |
| Windows | `%APPDATA%\wallpaper-rs\config.json` |
| macOS | `~/Library/Application Support/wallpaper-rs/config.json` |
| Linux | `$XDG_CONFIG_HOME/wallpaper-rs/config.json` |

Windows の主な実行時パス：`%LOCALAPPDATA%\wallpaper-rs\mpv-runtime\<版>`、`runtimes\onnxruntime-directml\1.22.0-dml1.15.4`、`webview2`、`%APPDATA%\wallpaper-rs\faces\`、`armoury\keyboard\*.json`、`live_posters\`、`lock_posters\`、`logs\report.log`。

---

## API 概要（CLI 診断とデータソース）

CLI：`--selftest`、`--version` / `-V`、`--getwp`、`--managers`、`--apply <PATH>`、`--shots <DIR>`。
ソース：Bing 4K、Netbian、MoeWalls、MotionBGs、Migu/QQMP3/Gequbao、64ch テレビライブ（51 無料）、Aura COM / Fan Xpert、ATK YOGO75 PRO HID、Dareu EM915 HID。

---

## プロジェクト構造

```text
wallpaper-rs/
├─ Cargo.toml                     # 10-crate Workspace
├─ README.md                      # + 9 言語 README
├─ crates/                        # wp-domain / ui-kit / infra-platform / engine-wallpaper / sense / peripherals / live / ui-pages / wallpaper-app / wallpaper-android
├─ ios/  packaging/  assets/  tests/  docs/
├─ Dockerfile  .github/workflows/release.yml
└─ CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md / MOBILE.md / LICENSE
```

---

## 検証

- `wallpaper-rs --selftest` で設定往復と画像デコーダを検証（終了コード `0`）。
- Docker イメージは既定で `--selftest` を実行。
- `--shots ./shots` で各画面サイズのレスポンシブ表示を検証。

---

## FAQ

- **mpv / onnxruntime.dll が無い場合？** Windows は初回使用時にミラー計測して自動取得（GPU 失敗時は CPU 推論）。
- **カメラ無しでロックされる？** いいえ。検知は一切動作しません。
- **完全終了の方法？** トレイアイコン右クリックから終了を選択してください。

---

## 問題報告（Issues）

<https://github.com/shuying-code/wallpaper-rs/issues/new/choose>（先に [docs/FEEDBACK.md](docs/FEEDBACK.md) をご一読ください）。

---

## 更新概要

- **10-Crate 並列 Cargo Workspace** 化と feature 分離。
- **統一ワークフロー** [`.github/workflows/release.yml`](.github/workflows/release.yml)（`Release Build`）と `SHA256SUMS.txt`。
- **全 Rust ソースの中国語コメント化** と Aurora Glass v3 統合ワークベンチ。詳細：[CHANGELOG.md](CHANGELOG.md)。

---

## ドキュメント

| ファイル | 内容 |
| --- | --- |
| [docs/用户操作手册.md](docs/用户操作手册.md) | 中国語マニュアル |
| [docs/用户操作手册.en.md](docs/用户操作手册.en.md) | 英語マニュアル |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | フィードバックガイド |
| [docs/README.md](docs/README.md) | ドキュメント索引 |
| [MOBILE.md](MOBILE.md) | Android ビルド |
| [ios/README.md](ios/README.md) | iOS プロジェクト |
| [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) | Windows サイドロード |
| [CHANGELOG.md](CHANGELOG.md) | 変更履歴 |
| [CONTRIBUTING.md](CONTRIBUTING.md) | コントリビューション |
| [SECURITY.md](SECURITY.md) | セキュリティポリシー |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | 行動規範 |

---

## ライセンス

[MIT](LICENSE) © shuying-code
