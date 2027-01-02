# wallpaper-rs

<p align="center">🌐 <b>語言 / Language</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

用 **Rust + egui/eframe** 編寫的**跨平台桌面桌布與多域工作台軟體**（Windows / macOS / Linux / Android），一套介面即可完成**固定桌布**、**定時輪播**、**動態桌布**（影片）、**本地與線上音樂庫**、**本地影片與央視/衛視電視直播**、**外設燈效與驅動控制**以及**本機人臉辨識智能感知**。預設進入「**網上桌布庫**」；應用本身**無帳號系統、無訂閱、無遙測**。電視直播由官方頁面提供，可能要求官方帳號登入。

<p>
  <img alt="Release Build" src="https://github.com/shuying-code/wallpaper-rs/actions/workflows/release.yml/badge.svg">
  <img alt="Rust" src="https://img.shields.io/badge/rust-1.85%2B-orange">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux%20%7C%20Android%20%7C%20iOS-2f6fed">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green">
  <img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/wallpaper-rs?display_name=tag">
  <img alt="Downloads" src="https://img.shields.io/github/downloads/shuying-code/wallpaper-rs/total?color=green">
</p>

<p align="center"><img src="assets/screenshot-online.png" width="100%" alt="網上桌布庫"></p>
<p align="center"><img src="assets/screenshot-library.png" width="49%" alt="桌布庫"> <img src="assets/screenshot-slideshow.png" width="49%" alt="輪播 · 動態桌布"></p>

---

## 為什麼選擇 wallpaper-rs

- **原生輕量、零 Electron**：Rust + egui/eframe 繪製並內嵌中文字型；Windows 電視直播僅按需呼叫系統 WebView2 與 mpv。
- **五大一級選單一體化工作台**：桌布 / 音樂 / 影片 / 硬體 / 人臉辨識並列，支援窄螢幕響應式布局。
- **隱私與本機優先**：無帳號/遙測；人臉特徵僅存本機、無攝影機絕不啟用閒置鎖屏；問題看門狗預設不內建 Token。
- **17-Crate 並行 Cargo Workspace**：涵蓋基礎/平台/四大領域引擎、7 個整合的 Aurora 遠端桌面 crate（`aurora-proto`、`aurora-p2p`、`aurora-client-core`、`aurora-video`、`aurora-viewer`、`aurora-host`、`wp-engine-remote`）及 `wp-ui-pages`、`wallpaper-app`、`wallpaper-android`，支援 `sense` / `peripherals` / `live` / `remote` feature 裁剪。

---

## 功能

- **Aurora Glass v3 星霧玻璃介面**：深/淺雙主題、玻璃質感、減少動效與 Win11 22H2+ Mica。
- **網上桌布庫（預設首頁）**：聚合 Bing 每日 4K（`bing.ioliu.cn`）、彼岸圖網（`pic.netbian.com`）、MoeWalls 與 MotionBGs，支援靜態/動態分頁、統一搜尋、收藏、原圖/MP4 下載與設為桌布/鎖屏/動態桌布。
- **動態桌布（Windows / macOS / Linux-X11 / Android）**：桌面圖示層下自建宿主 + `mpv`（Android 為 `VideoWallpaperService` + OpenGL 等比顯示）；喚醒自動重建並支援首幀海報快取。**mpv 不隨包分發**（Windows 缺省時自動測速下載至 `%LOCALAPPDATA%\wallpaper-rs\mpv-runtime\<版本>`）。
- **本地桌布庫與輪播**：資料夾相簿分組、每頁 48 張懶載入、混合圖片/影片輪播與顯示方式（填充/適應/拉伸/置中/平鋪）。
- **音樂播放器 / 音樂庫 & 影片播放器 / 電視直播**：本地音訊（上限 4000 首）+ 獨立 mpv 實例的咪咕/米兔/歌曲寶聚合樂庫；本地影片庫；Windows 內建 64 路（51 路免費）電視直播目錄，隱藏 WebView2 官方頁鑑權，不繞過會員/DRM。
- **硬體控制（Windows）**：ASUS Aura COM（獨立裝置開關）、Fan Xpert（唯讀 + 可選 UAC 管理員重啟）、ATK YOGO75 PRO HID（`373B:119B`，寫入前自動備份）、達爾優 EM915 HID（`260D:1010`）。
- **智能感知（本機人臉辨識）**：內嵌 YuNet + 按需下載 SFace 128 維 / ArcFace 512 維；Windows 優先 ONNX Runtime DirectML，失敗回退 `tract-onnx` CPU；5 角度錄入、多幀融合、陌生人巡檢與總開關。
- **桌面整合與看門狗**：開機自啟、關閉至系統匣（Win11 `IsPromoted`）、全域熱鍵 `Ctrl+Alt+W`、鎖屏（含影片海報）、問題看門狗（預設開啟預填 Issue，不內建 Token）。

---

## 技術棧與架構

| 層 | 技術 |
| --- | --- |
| GUI / 圖像 | `eframe 0.29` / `egui 0.29`、`image 0.25`、`zune-jpeg`、`moxcms` |
| 推理 / 感知 | YuNet + SFace/ArcFace、`ort 2.0.0-rc.10`（DirectML）、`tract-onnx 0.23` CPU、`nokhwa 0.10` |
| 媒體 / 直播 / 網路 | 外部 `mpv`、`wry 0.57.3` + `tao 0.37.3`（WebView2）、`ureq 2`、`serde`、`sha2` |
| 系統 / 行動端 | `tray-icon 0.26`、`global-hotkey 0.6`、`rfd 0.14`、`windows 0.62`、`winit 0.30`、`jni 0.22` |

```mermaid
flowchart TB
    subgraph L0["L0 基礎層（輕量快速 .rmeta）"]
        DOM["wp-domain"]
        KIT["wp-ui-kit"]
        APROTO["aurora-proto"]
        ACCORE["aurora-client-core"]
        KIT --> DOM
    end

    subgraph L1["L1 平台適配與並行引擎層"]
        INF["wp-infra-platform"]
        EW["wp-engine-wallpaper"]
        ES["wp-engine-sense (opt)"]
        EP["wp-engine-peripherals (opt)"]
        EL["wp-engine-live (opt)"]
        subgraph Aurora["Aurora 遠端桌面子棧（feature: remote）"]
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

    subgraph L2["L2 頁面與多端入口層"]
        PAGES["wp-ui-pages (純 egui 頁面)"]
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
        AND -.->|"live (不含 remote)"| EL
    end
```

### 為什麼按 Crate（套件）劃分 —— Cargo Workspace 多 Crate 並行

**為什麼選擇 Cargo Workspace 多 Crate 並行（最常見、ROI 最高）：** Cargo 的並行編譯與增量快取粒度是 **Crate**（而非單一 `.rs` 檔案）。單一 Crate 內的型別檢查、借用檢查與巨集展開皆為單執行緒，改動一行就會讓整個 Crate 失效重編。拆成寬而扁平的 DAG Workspace 後，薄基礎 Crate 一旦輸出 `.rmeta`（無需等待 LLVM 程式碼生成），Cargo 即可在所有 CPU 核心上並行編譯獨立下游 Crate；搭配 `default-members`、`[target.'cfg(...)'.dependencies]`、可選 feature 與分層 profile（`[profile.dev]` `debug = "line-tables-only"` + 預最佳化相依、`[profile.release-fast]`、`[profile.release]` `lto = "thin"` / thin LTO），顯著加速日常開發與發佈建置。

**為什麼 `wallpaper-rs` 拆為這 17 個 Crate：** 消除舊版約 1.98 MB 的單檔巨石（`application.rs` 約 700 KB 混雜 5 大重領域），並避免每次桌面 `bin` 建置重複連結 `cdylib`。

```mermaid
flowchart BT
    subgraph L0["L0: 薄基礎層（1–2s 輸出 .rmeta）"]
        wp_domain["wp-domain<br/>領域模型"]
        wp_ui_kit["wp-ui-kit<br/>主題控制項"]
        aurora_proto["aurora-proto<br/>協定定義"]
        aurora_client_core["aurora-client-core<br/>用戶端核心"]
    end

    subgraph L1["L1: 多核並行引擎（隔離重型相依）"]
        wp_infra_platform["wp-infra-platform<br/>windows / gtk / objc"]
        wp_engine_wallpaper["wp-engine-wallpaper<br/>ureq / image"]
        wp_engine_sense["wp-engine-sense<br/>tract-onnx / ort / nokhwa<br/>opt: sense"]
        wp_engine_peripherals["wp-engine-peripherals<br/>Aura / ATK / EM915 HID<br/>opt: peripherals"]
        wp_engine_live["wp-engine-live<br/>wry / tao WebView2<br/>opt: live"]

        subgraph L1R["L1R: Aurora 遠端桌面並行棧（opt feature: remote）"]
            aurora_p2p["aurora-p2p<br/>quinn"]
            aurora_video["aurora-video<br/>wgpu / mozjpeg"]
            aurora_viewer["aurora-viewer<br/>遠端檢視端"]
            aurora_host["aurora-host<br/>xcap / enigo"]
            wp_engine_remote["wp-engine-remote<br/>遠端引擎封裝"]
        end
    end

    subgraph L2["L2: 純 UI 頁面與多端殼層"]
        wp_ui_pages["wp-ui-pages<br/>純 egui 頁面"]
        wallpaper_app["wallpaper-app<br/>bin: wallpaper-rs<br/>default-members / 無 cdylib"]
        wallpaper_android["wallpaper-android<br/>cdylib: libwallpaper_rs.so<br/>略過 remote"]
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

| 層級 / Crate | 隔離的重型相依或解耦邊界 | 直接建置與維護收益 |
| --- | --- | --- |
| **薄 L0 基礎層**：`wp-domain`、`wp-ui-kit`、`aurora-proto`、`aurora-client-core` | 零重型系統 / 網路相依 | 1–2 秒輸出 `.rmeta`，打斷設定 → 服務與 Android JNI 反向相依 |
| **並行 L1**：`wp-infra-platform` | `windows` / `gtk` / `objc` / 系統匣 / 熱鍵 | 平台相依侷限於單一 Crate |
| `wp-engine-wallpaper` | `ureq` / `image` / 靜態與動態桌布 | 桌布主鏈路獨立增量編譯 |
| `wp-engine-sense` | `tract-onnx` / `ort` DirectML / `nokhwa` | ML 重相依由 `sense` feature 獨立裁剪 |
| `wp-engine-peripherals` | Aura COM / ATK / EM915 HID / 媒體 | 外設與媒體由 `peripherals` feature 獨立裁剪 |
| `wp-engine-live` | `wry` / `tao` WebView2 | WebView2 由 `live` feature 獨立裁剪 |
| Aurora 遠端桌面子棧：`aurora-p2p`、`aurora-video`、`aurora-viewer`、`aurora-host`、`wp-engine-remote` | `quinn` / `wgpu` / `mozjpeg` / `xcap` / `enigo` | 7 個遠端桌面 Crate（含 L0）整塊由 `remote` feature 裁剪 |
| `wp-ui-pages` | 僅依賴 `wp-domain`、`wp-ui-kit`、可選 `wp-engine-remote` 與 `eframe`/`egui` | 純 `egui` 頁面，與其餘 5 個後端引擎完全解耦 |
| **多端殼層**：`wallpaper-app` / `wallpaper-android` | 純桌面 `bin`（無 `cdylib`）/ 獨立 `cdylib`（`libwallpaper_rs.so`） | 桌面預設啟用 `sense`/`peripherals`/`live`/`remote`；Android 略過 `remote` |

**增量與跨端建置收益：**
- 修改 UI 頁面無需重編後端引擎 Crate。
- `--no-default-features` 跳過 ONNX、WebView2、HID 與 `remote` 遠端桌面棧。
- 桌面預設建置（`default-members`）跳過 Android `cdylib`。
- Android APK 建置自動跳過 `remote` 遠端桌面棧。

---

## 圖形介面（GUI）

桌面端為雙層側欄（桌布 / 音樂 / 影片 / 硬體 / 人臉辨識 + 通用設定 / 關於），窄螢幕（`< 900pt`）自動切換底部標籤列。

| 桌布庫 | 輪播 |
| --- | --- |
| ![桌布庫](assets/screenshot-library.png) | ![輪播](assets/screenshot-slideshow.png) |

| 音樂播放器 | 影片播放器 |
| --- | --- |
| ![音樂](assets/screenshot-music.png) | ![影片](assets/screenshot-video.png) |

| 智能感知 | 燈效 & Aura Sync |
| --- | --- |
| ![智能感知](assets/screenshot-sense.png) | ![燈效](assets/screenshot-lighting.png) |

| 通用設定 | 桌布設定 |
| --- | --- |
| ![設定](assets/screenshot-settings.png) | ![桌布設定](assets/screenshot-settings-wallpaper.png) |

| 行動版圖庫 | 行動版音樂 |
| --- | --- |
| ![行動圖庫](assets/screenshot-mobile-library.png) | ![行動音樂](assets/screenshot-mobile-music.png) |

---

## 支援的平台

| 平台 | 狀態 | 實作 |
| --- | --- | --- |
| Windows x64 | ✅ 已建置驗證 | `SystemParametersInfoW` + 註冊表；動態桌布為宿主視窗 + 按需下載 `mpv` |
| macOS（Universal） | ✅ 原始碼 & CI | `osascript`；`kCGDesktopWindowLevel` + 系統 `mpv` |
| Linux / Ubuntu (x64) | ✅ 原始碼 & CI | `gsettings` / `feh`；X11 桌面視窗 + `mpv`（不支援 Wayland） |
| Android | ✅ 真機驗證 | `WallpaperManager` + `VideoWallpaperService` + `BootReceiver` |
| iOS / iPadOS | 🧩 未簽名 IPA | CI 產出 `WallpaperStudio-unsigned.ipa`（需自簽側載） |

> Windows 單檔 exe 不內嵌 mpv、WebView2、ONNX Runtime、DirectML 或 VC++ 執行庫；可攜 zip / 安裝器附帶 `vcruntime140*.dll`。詳見隨包 `THIRD-PARTY-NOTICES.md`。

---

## 建置

需要 Rust **1.85+**（`edition = "2021"`）。

```bash
cargo build --release                        # 預設全功能
cargo build --release --no-default-features  # 精簡建置
```

Android 詳見 [MOBILE.md](MOBILE.md)；iOS 詳見 [ios/README.md](ios/README.md) 與 [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md)。

---

## 預編譯 / 跨平台產物

前往 [最新 Release](https://github.com/shuying-code/wallpaper-rs/releases/latest) 下載：Windows（`.zip` / `.exe` / `setup.exe` / 離線人臉模型包 / DirectML 執行庫）、macOS Universal（`.tar.gz` / `.dmg`）、Linux x64（`.tar.gz` / `.deb` / `.AppImage`）、Android `.apk`、iOS 未簽名 IPA。

統一發布工作流：[`.github/workflows/release.yml`](.github/workflows/release.yml)（`Release Build`）自動同步版本、產生 `SHA256SUMS.txt` 並推送 GHCR：

```bash
docker pull ghcr.io/shuying-code/wallpaper-rs:latest
docker run --rm ghcr.io/shuying-code/wallpaper-rs:latest --selftest
```

---

## 使用

1. 預設進入「網上桌布庫」，可直接搜尋靜態/動態分頁並下載原圖/MP4 或套用。
2. 「本地桌布庫」選擇資料夾自動分相簿，點擊即可套用。
3. 「輪播」支援混入影片；快捷鍵 `←`/`→`、`Ctrl+Alt+W`，電視直播按 `Esc`/`Ctrl+Q` 結束。詳見 [docs/用户操作手册.md](docs/用户操作手册.md)。

---

## 設定

常用環境變數：`WALLPAPER_MPV`、`WALLPAPER_MPV_LOG` / `WP_MPV_LOG`、`ORT_DYLIB_PATH`、`WALLPAPER_WEBVIEW_DATA_DIR`、`WALLPAPER_UI_STYLE`、`WALLPAPER_REPORT_TOKEN`、`WALLPAPER_REPORT_NO_SUBMIT`、`WALLPAPER_RS_AUTOSTART`、`WP_SHOT_DIR` / `WP_SHOT_SIZES` / `WP_SHOT_TABS` / `WP_SHOT_SCROLL_Y` / `WP_SHOT_SETTLE_FRAMES`、`WP_FACE_TEST_IMAGE`。

---

## 工作區與資料目錄

| 平台 | 設定檔路徑 |
| --- | --- |
| Windows | `%APPDATA%\wallpaper-rs\config.json` |
| macOS | `~/Library/Application Support/wallpaper-rs/config.json` |
| Linux | `$XDG_CONFIG_HOME/wallpaper-rs/config.json` |

Windows 執行目錄：`%LOCALAPPDATA%\wallpaper-rs\mpv-runtime\<版本>`、`runtimes\onnxruntime-directml\1.22.0-dml1.15.4`、`webview2`、`%APPDATA%\wallpaper-rs\faces\`、`armoury\keyboard\*.json`、`live_posters\`、`lock_posters\`、`logs\report.log`。

---

## API 概覽（CLI 診斷與資料來源）

CLI 參數：`--selftest`、`--version` / `-V`、`--getwp`、`--managers`、`--apply <PATH>`、`--shots <DIR>`。
資料來源：Bing 4K、彼岸圖網、MoeWalls、MotionBGs、咪咕/米兔/歌曲寶、64 路電視直播目錄（51 路免費）、Aura COM / Fan Xpert（唯讀）、ATK YOGO75 PRO HID、達爾優 EM915 HID。

---

## 專案結構

```text
wallpaper-rs/
├─ Cargo.toml                     # 17-crate Workspace（default-members: crates/wallpaper-app）
├─ README.md                      # + 9 語系 README
├─ crates/                        # wp-domain / wp-ui-kit / aurora-proto / aurora-client-core / wp-infra-platform / wp-engine-wallpaper / wp-engine-sense / wp-engine-peripherals / wp-engine-live / aurora-p2p / aurora-video / aurora-viewer / aurora-host / wp-engine-remote / wp-ui-pages / wallpaper-app / wallpaper-android
├─ ios/  packaging/  assets/  tests/  docs/
├─ Dockerfile  .github/workflows/release.yml
└─ CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md / MOBILE.md / LICENSE
```

---

## 驗收

- `wallpaper-rs --selftest` 通過設定序列化與影像解碼器檢查並回傳 `0`。
- Docker 映像預設執行 `--selftest`。
- `--shots ./shots` 驗證手機/平板/筆電/桌面響應式布局。

---

## 常見問題（FAQ）

- **缺少 `mpv` 或 `onnxruntime.dll`？** Windows 首次使用會自動測速下載，GPU 失敗回退 CPU。
- **無攝影機時會鎖屏嗎？** 不會，完全不啟用感知或鍵鼠閒置鎖屏。
- **如何徹底退出？** 右鍵系統匣圖示選「退出 wallpaper-rs」（會一併結束其他實例）。

---

## 問題回報（Issues）

<https://github.com/shuying-code/wallpaper-rs/issues/new/choose>（提交前請閱讀 [docs/FEEDBACK.md](docs/FEEDBACK.md)）。

---

## 更新摘要

- **17-Crate 並行 Cargo Workspace**：整合 7 個 Aurora 遠端桌面 crate（`aurora-proto`、`aurora-p2p`、`aurora-client-core`、`aurora-video`、`aurora-viewer`、`aurora-host`、`wp-engine-remote`），支援 `sense` / `peripherals` / `live` / `remote` feature 裁剪。
- **統一發布工作流** [`.github/workflows/release.yml`](.github/workflows/release.yml)（`Release Build`）與 `SHA256SUMS.txt`。
- **全部 Rust 原始碼逐行中文註解**與 Aurora Glass v3 全域工作台。詳見 [CHANGELOG.md](CHANGELOG.md)。

---

## 文件

| 檔案 | 說明 |
| --- | --- |
| [docs/用户操作手册.md](docs/用户操作手册.md) | 中文使用者手冊 |
| [docs/用户操作手册.en.md](docs/用户操作手册.en.md) | English manual |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | 回饋指南 |
| [docs/README.md](docs/README.md) | 文件索引 |
| [MOBILE.md](MOBILE.md) | Android 建置說明 |
| [ios/README.md](ios/README.md) | iOS 工程說明 |
| [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) | Windows 側載說明 |
| [CHANGELOG.md](CHANGELOG.md) | 變更記錄 |
| [CONTRIBUTING.md](CONTRIBUTING.md) | 貢獻指南 |
| [SECURITY.md](SECURITY.md) | 安全政策 |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | 行為準則 |

---

## 授權

[MIT](LICENSE) © shuying-code
