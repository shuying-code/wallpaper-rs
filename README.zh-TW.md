<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="wallpaper-rs" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <h1>wallpaper-rs</h1>

  <p><b>跨平台桌面桌布與多域工作台 · Rust + egui/eframe · 零 Electron</b><br />
  一套原生介面，整合靜態／動態桌布、線上音樂館、電視直播、週邊燈效驅動與本機人臉感知。</p>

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
    <a href="#highlights"><b>核心亮點</b></a> ·
    <a href="#preview"><b>介面預覽</b></a> ·
    <a href="#architecture"><b>架構設計</b></a> ·
    <a href="#quick-start"><b>快速開始</b></a> ·
    <a href="#features"><b>功能詳解</b></a> ·
    <a href="#config"><b>設定與目錄</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#community"><b>意見回饋</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/wallpaper-rs/releases/latest">📥 下載最新版</a> ·
    <a href="https://github.com/shuying-code/wallpaper-rs/issues/new/choose">🐛 提交 Issue</a> ·
    <a href="docs/用户操作手册.md">📖 使用手冊</a> ·
    <a href="CHANGELOG.md">📜 更新日誌</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 目錄導覽</kbd></summary>
  <ul>
  <li><a href="#highlights">核心亮點</a></li>
  <li><a href="#preview">介面預覽</a></li>
  <li><a href="#architecture">架構設計</a></li>
  <li><a href="#quick-start">快速開始</a></li>
  <li><a href="#features">功能詳解</a></li>
  <li><a href="#config">設定與目錄</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#community">意見回饋</a></li>
  <li><a href="#contributors-trends">貢獻者與趨勢</a></li>
  </ul>
</details>

---

> [!TIP]
> **本機優先 · 零帳號 · 零訂閱 · 零遙測**  
> 預設進入「線上桌布庫」；人臉辨識特徵與縮圖僅存於本機，無攝影機時絕不啟用閒置偵測鎖定；問題看門狗預設不內建任何回報 Token。電視直播由官方頁面提供，可能要求官方帳號登入。

---

<a id="highlights"></a>

## ✨ 核心亮點

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>🌌 Aurora Glass v3 星霧玻璃介面</h3>
      <p>深色「深空駕駛艙」與淺色「月霧玻璃」雙主題，支援 Win11 Mica 材質、玻璃質感分級與減少動態效果。桌面雙層懸浮導覽＋窄螢幕底部標籤列響應式適配，純 Rust + <code>egui</code> 繪製，零 Electron。</p>
    </td>
    <td width="50%" valign="top">
      <h3>🖼️ 靜態／動態桌布全端管理</h3>
      <p>聚合 Bing 每日 4K、彼岸圖網與 MoeWalls、MotionBGs，一次搜尋全部站點；支援於桌面圖示層之下自建宿主＋<code>mpv</code> 循環播放動態桌布（Win / macOS / Linux-X11）及 Android <code>VideoWallpaperService</code>。</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🎵 音樂館 · 影片 · 51 台電視直播</h3>
      <p>本機影音庫＋咪咕／米兔／歌曲寶免費線上音樂庫（獨立 <code>mpv</code> 執行個體）。Windows 提供 51 台央視／衛視直播，透過隱藏 WebView2 官方鑑權＋原生 <code>mpv</code> 播放與自動回退。</p>
    </td>
    <td width="50%" valign="top">
      <h3>🎮 硬體燈效與週邊直連（Windows）</h3>
      <p>華碩 Aura COM 燈效與 Fan Xpert（唯讀＋UAC 授權入口）；私有 HID 直連 <b>ATK YOGO75 PRO</b> 鍵盤（8 分頁＋巨集寫入）與 <b>達爾優 EM915</b> 滑鼠（6 段 DPI／燈效／回報率／7 鍵映射）。</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🧠 本機雙模型人臉感知</h3>
      <p>內嵌 <b>YuNet</b> 偵測＋按需下載 <b>SFace 128 維</b> &amp; <b>ArcFace 512 維</b> 雙模型多幀融合；Windows 優先 ONNX Runtime DirectML GPU，失敗自動回退純 Rust <code>tract-onnx</code> CPU。</p>
    </td>
    <td width="50%" valign="top">
      <h3>🧱 17-Crate 平行 Workspace</h3>
      <p>依基礎／平台／桌布／感知／週邊／直播及 7 個整合的 Aurora 遠端桌面 Crate 拆分為扁平 DAG，支援 <code>sense</code> / <code>peripherals</code> / <code>live</code> / <code>remote</code> 選用 feature 裁切，大幅提升增量與跨端建置速度。</p>
    </td>
  </tr>
</table>

---

<a id="preview"></a>

## 🖼️ 介面預覽

<div align="center">
  <img src="assets/screenshot-online.png" width="100%" alt="線上桌布庫 — Aurora Glass 預設首頁" />
  <br /><sub><b>線上桌布庫（預設首頁）</b> · 聚合靜態與動態多站點，一鍵搜尋、預覽與套用</sub>
</div>

<br />

<table>
  <tr>
    <td width="50%" align="center">
      <img src="assets/screenshot-library.png" width="100%" alt="本機桌布庫" />
      <br /><sub><b>本機桌布庫</b> · 依資料夾相簿分組與分頁延遲載入</sub>
    </td>
    <td width="50%" align="center">
      <img src="assets/screenshot-slideshow.png" width="100%" alt="輪播與動態桌布" />
      <br /><sub><b>輪播 · 動態桌布</b> · 混入影片與海報快取防閃爍</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="assets/screenshot-lighting.png" width="100%" alt="燈效與 Aura Sync" />
      <br /><sub><b>硬體域</b> · 燈效 &amp; Aura Sync／週邊驅動控制</sub>
    </td>
    <td width="50%" align="center">
      <img src="assets/screenshot-sense.png" width="100%" alt="本機人臉智慧感知" />
      <br /><sub><b>智慧感知</b> · 雙模型本機人臉辨識與鎖定策略</sub>
    </td>
  </tr>
</table>

<details>
<summary><b>📸 展開檢視更多介面截圖（音樂／影片／設定／行動端）</b></summary>

<br />

| 音樂播放器 | 影片播放器 |
| :---: | :---: |
| ![音樂](assets/screenshot-music.png) | ![影片](assets/screenshot-video.png) |

| 一般設定 | 桌布設定（獨立設定頁） |
| :---: | :---: |
| ![一般設定](assets/screenshot-settings.png) | ![桌布設定](assets/screenshot-settings-wallpaper.png) |

| 行動端 · 圖庫 | 行動端 · 音樂 | 行動端 · 設定 |
| :---: | :---: | :---: |
| ![行動圖庫](assets/screenshot-mobile-library.png) | ![行動音樂](assets/screenshot-mobile-music.png) | ![行動設定](assets/screenshot-mobile-settings.png) |

</details>

---

<a id="architecture"></a>

## 🏗️ 架構設計

**17-Crate 平行 Workspace 分層架構**

```mermaid
flowchart TB
    subgraph L0["L0 基礎層（輕量快速輸出 .rmeta）"]
        DOM["wp-domain"]
        KIT["wp-ui-kit"]
        APROTO["aurora-proto"]
        ACCORE["aurora-client-core"]
        KIT --> DOM
    end

    subgraph L1["L1 平台適配與平行領域引擎層"]
        INF["wp-infra-platform"]
        EW["wp-engine-wallpaper"]
        ES["wp-engine-sense (opt)"]
        EP["wp-engine-peripherals (opt)"]
        EL["wp-engine-live (opt)"]
        subgraph Aurora["Aurora 遠端桌面子堆疊（feature: remote）"]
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

### 技術棧總覽

| 層 | 技術／說明 |
| --- | --- |
| GUI 框架 | `eframe 0.29` / `egui 0.29`（`glow`＋內嵌中文字型，Aurora Glass v3 主題權杖） |
| 影像處理 | `image 0.25`（jpeg/png/webp/bmp/gif/tiff）、`zune-jpeg`、`moxcms`（熱點相依於 release profile 固定 `opt-level = 3`） |
| 推論／感知 | 內嵌 YuNet＋按需下載 SFace / ArcFace；Windows 優先 `ort 2.0.0-rc.10`（ONNX Runtime DirectML），回退純 Rust `tract-onnx 0.23` CPU |
| 攝影機／媒體／直播 | `nokhwa 0.10`、外部 `mpv`（JSON IPC / `--wid`）、Windows `wry 0.57.3` + `tao 0.37.3`（WebView2） |
| 網路／序列化 | `ureq 2`（TLS + native-certs + cookies）、`serde` / `serde_json`、`sha2 0.10`、`url 2`、`semver 1` |
| 系統整合 | `tray-icon 0.26`、`global-hotkey 0.6`、`rfd 0.14`、`windows 0.62` / `winreg 0.52`、`objc 0.2`、`gtk 0.18` |
| 行動端 | `winit 0.30`（`android-native-activity`）、`jni 0.22`、`android_logger`、`ios/`（XcodeGen） |

<details>
<summary><b>🧩 展開檢視 17-Crate 編譯拆分原理、相依圖與目錄結構</b></summary>

#### 為何依 Crate（套件）劃分 —— Cargo Workspace 多 Crate 平行化

Cargo 的平行編譯與增量快取粒度是 **Crate**，而非單一 `.rs` 檔案。在單一 Crate 內，型別檢查、借用檢查與程序巨集展開皆為單執行緒序列執行，改動一行程式碼也會使整個 Crate 失效重編。拆出寬而扁平的 DAG Workspace 後，薄基礎 Crate 一旦產出 `.rmeta`（無需等待 LLVM 程式碼生成），Cargo 即可於所有 CPU 核心平行編譯互不相依的下游 Crate；再搭配 `default-members`、`[target.'cfg(...)'.dependencies]`、選用 feature 與分層建置 profile（`[profile.dev]` 使用 `debug = "line-tables-only"` 並預最佳化熱點相依、`[profile.release-fast]` 快速驗證、`[profile.release]` 啟用 `lto = "thin"`），可顯著縮短日常迭代與全量建置耗時。

**為何 `wallpaper-rs` 拆分為這 17 個 Crate：** 徹底消除舊版約 1.98 MB 的單檔巨石（其中 `application.rs` 約 700 KB 混雜 5 個重型領域），以及每次建置桌面 `bin` 都重複連結 `cdylib` 的額外開銷。

```mermaid
flowchart BT
    subgraph L0["L0: 薄基礎層（1–2s 產出 .rmeta）"]
        wp_domain["wp-domain (領域模型)"]
        wp_ui_kit["wp-ui-kit (主題控制項)"]
        aurora_proto["aurora-proto (通訊協定)"]
        aurora_client_core["aurora-client-core (用戶端核心)"]
    end

    subgraph L1["L1: 多核平行引擎（隔離重型相依）"]
        wp_infra_platform["wp-infra-platform (windows/gtk/objc)"]
        wp_engine_wallpaper["wp-engine-wallpaper (ureq/image)"]
        wp_engine_sense["wp-engine-sense (tract-onnx/ort/nokhwa)"]
        wp_engine_peripherals["wp-engine-peripherals (Aura/ATK/EM915)"]
        wp_engine_live["wp-engine-live (wry/tao WebView2)"]

        subgraph L1R["L1R: Aurora 遠端桌面平行堆疊（feature: remote）"]
            aurora_p2p["aurora-p2p (quinn)"]
            aurora_video["aurora-video (wgpu/mozjpeg)"]
            aurora_viewer["aurora-viewer (遠端檢視端)"]
            aurora_host["aurora-host (xcap/enigo)"]
            wp_engine_remote["wp-engine-remote (遠端引擎封裝)"]
        end
    end

    subgraph L2["L2: 純 UI 頁面與依目標端拆殼"]
        wp_ui_pages["wp-ui-pages (純 egui 頁面)"]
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

| 層級／Crate | 隔離的重型相依或解耦邊界 | 直接的建置與維護收益 |
| --- | --- | --- |
| **薄 L0 基礎層**：`wp-domain`、`wp-ui-kit`、`aurora-proto`、`aurora-client-core` | 零重型系統／網路相依（僅領域模型、主題控制項、協定與用戶端核心） | 1–2 秒即可產出 `.rmeta`，打斷設定 → 服務與 Android JNI 的反向相依 |
| **平行 L1 引擎與 UI**：`wp-infra-platform` | `windows` / `gtk` / `objc` / 系統匣 / 全域熱鍵 / 電源與視窗材質 | 平台條件相依隔離在單一 Crate，跨平台編譯互不污染 |
| `wp-engine-wallpaper` | `ureq` / `image` / 靜態與動態桌布宿主、相簿、縮圖 | 桌布主鏈路獨立增量編譯，與其他重引擎解耦 |
| `wp-engine-sense` | `tract-onnx` / `ort` DirectML / `nokhwa` 攝影機推論 | 最重的 ML 相依被獨立隔離，可用 `sense` feature 整塊裁切 |
| `wp-engine-peripherals` | Aura COM / ATK 與 EM915 HID / 本機與線上音樂及影片 | 硬體驅動與媒體邏輯平行編譯，可用 `peripherals` feature 裁切 |
| `wp-engine-live` | `wry` / `tao` WebView2 與直播鑑權宿主 | 僅 Windows 直播引入 WebView2 堆疊，可用 `live` feature 裁切 |
| Aurora 遠端桌面子堆疊：`aurora-p2p`、`aurora-video`、`aurora-viewer`、`aurora-host`、`wp-engine-remote` | `quinn` / `wgpu` / `mozjpeg` / `xcap` / `enigo` | 7 個遠端桌面 Crate（含 L0 協定／核心）依職責隔離，可用 `remote` feature 整塊裁切 |
| `wp-ui-pages` | 僅相依 `wp-domain`、`wp-ui-kit`、選用 `wp-engine-remote` 及 `eframe`/`egui` | 純 `egui` 頁面層與其餘 5 個後端引擎完全解耦 |
| **依目標端拆殼**：`wallpaper-app` | 純桌面 `bin`（`wallpaper-rs`，lib: `wallpaper_app`），無 `cdylib` | 選用 feature：`sense` / `peripherals` / `live` / `remote`（預設全開） |
| `wallpaper-android` | 獨立 `cdylib`（匯出 `libwallpaper_rs.so`）與 JNI 橋接 | 啟用 `sense` / `peripherals` / `live`，自動跳過 `remote` 遠端桌面堆疊 |

**增量與跨端建置收益：**
- 修改 UI／頁面層（`wp-ui-pages`）時，無需重編各後端引擎 Crate。
- 使用 `--no-default-features` 可直接跳過 ONNX、WebView2、HID 與 `remote` 遠端桌面全部重相依。
- 桌面預設建置（`default-members = ["crates/wallpaper-app"]`）完全跳過 Android `cdylib`。
- Android APK 建置自動跳過 `remote` 遠端桌面子堆疊。

#### 目錄結構

```text
wallpaper-rs/
├─ Cargo.toml                     # Workspace 根清單（default-members: crates/wallpaper-app）
├─ Cargo.lock
├─ README.md                      # 簡體中文說明（另有 README.en / zh-TW / ja / ko / ru / es / fr / de / pt-BR）
├─ crates/
│  ├─ wp-domain/                  # L0 領域層：設定（config）、契約（contracts）、模型（domain）、路徑（paths）、診斷（diag）
│  ├─ wp-ui-kit/                  # L0 共用 UI 元件層：主題（theme）、星霧玻璃控制項（kit）、多尺寸截圖（shot）
│  ├─ aurora-proto/               # L0 遠端桌面協定定義（零重型 OS／網路相依）
│  ├─ aurora-client-core/         # L0 遠端桌面用戶端核心狀態與邏輯
│  ├─ wp-infra-platform/          # L1 平台基礎設施層：自啟／提權／熱鍵／權限／電源／系統匣／視窗材質／外連開啟
│  ├─ wp-engine-wallpaper/        # L1 桌布引擎：靜態／動態桌布套用、相簿、全碟掃描、縮圖與線上來源（provider）
│  ├─ wp-engine-sense/            # L1 智慧感知引擎（feature: sense）：YuNet + SFace/ArcFace、攝影機、ONNX/tract、離開虛化
│  ├─ wp-engine-peripherals/      # L1 週邊與媒體引擎（feature: peripherals）：Aura COM、ATK、EM915、音樂／影片與回報
│  ├─ wp-engine-live/             # L1 直播引擎（feature: live）：頻道目錄、節目表、WebView2 鑑權宿主與 mpv 播放器
│  ├─ aurora-p2p/                 # L1 Aurora 遠端桌面 P2P 傳輸層（quinn）
│  ├─ aurora-video/               # L1 Aurora 遠端桌面影片編解碼層（mozjpeg）
│  ├─ aurora-viewer/              # L1 Aurora 遠端桌面檢視端（wgpu 繪製）
│  ├─ aurora-host/                # L1 Aurora 遠端桌面被控端（xcap 擷取 / enigo 輸入）
│  ├─ wp-engine-remote/           # L1 遠端桌面引擎橋接層（feature: remote），整合 aurora-* 子堆疊
│  ├─ wp-ui-pages/                # L2 頁面層：相依 wp-domain / wp-ui-kit / 選用 wp-engine-remote
│  ├─ wallpaper-app/              # L2 桌面主入口（bin: wallpaper-rs, lib: wallpaper_app）、單一執行個體與 CLI 診斷
│  └─ wallpaper-android/          # L2 Android 獨立 cdylib（libwallpaper_rs.so）與 JNI 橋接（無 remote）
├─ ios/                           # iOS XcodeGen 專案與 Windows 側載說明
├─ packaging/                     # windows / macos / linux / android 打包腳本與資源
├─ assets/                        # 應用截圖與資源
├─ tests/                         # 整合測試
├─ docs/                          # 使用者操作手冊（中／英）、回饋指南與文件索引
├─ Dockerfile                     # 容器映像建置（預設執行 --selftest）
├─ .github/workflows/release.yml  # 統一多端發布工作流程（Release Build）
└─ CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md / MOBILE.md / LICENSE
```

</details>

---

<a id="quick-start"></a>

## 🚀 快速開始

### 預編譯產物下載（推薦）

前往 [最新 Release](https://github.com/shuying-code/wallpaper-rs/releases/latest) 下載對應平台產物：

| 平台 | 可攜版 | 安裝包／附加包 |
| --- | --- | --- |
| Windows (x64) | [.zip](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-windows-x64.zip) · [單檔 exe](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-windows-x64.exe) | [安裝程式 setup.exe](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-windows-x64-setup.exe) · [離線人臉模型包](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-face-model-pack.zip) · [選用 DirectML 執行庫](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-directml-runtime.zip) |
| macOS (Universal, Intel+M 晶片) | [.tar.gz](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-macos-universal.tar.gz) | [.dmg](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-macos-universal.dmg) |
| Linux / Ubuntu (x64) | [.tar.gz](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-linux-x64.tar.gz) | [.deb](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-linux-x64.deb) · [.AppImage](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-linux-x64.AppImage) |
| Android | — | [.apk](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-android-universal.apk)（arm64 / armv7 / x86_64） |
| iOS | — | `WallpaperStudio-unsigned.ipa`（未簽署，需自簽側載） |

### 原始碼建置 &amp; 容器自檢

需要 Rust **1.85+**（`wry` / `tao` 要求 1.85+）。`default-members = ["crates/wallpaper-app"]`，預設啟用 `["sense", "peripherals", "live", "remote"]`。

```bash
# 桌面端全功能建置（產物：target/release/wallpaper-rs[.exe]）
cargo build --release

# 精簡建置（跳過人臉辨識／週邊／直播／遠端桌面選用引擎）
cargo build --release --no-default-features

# Docker 容器映像（預設執行 --selftest）
docker pull ghcr.io/shuying-code/wallpaper-rs:latest
docker run --rm ghcr.io/shuying-code/wallpaper-rs:latest --selftest
```

> Linux 需安裝：`libxkbcommon-dev libgtk-3-dev libgl1-mesa-dev libayatana-appindicator3-dev libx11-dev libxi-dev libxrandr-dev libxcursor-dev libxinerama-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev`。  
> 行動端建置請見 [MOBILE.md](MOBILE.md)、[ios/README.md](ios/README.md) 與 [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md)。

### 上手使用

1. 開啟程式預設進入「**線上桌布庫**」，可於「靜態桌布／動態桌布」兩大類切換；關鍵字一次搜尋當前大類全部站點，點開大圖設為桌面／鎖定畫面／下載原圖，動態類亦可下載 MP4 或**設為動態桌布**。
2. 本機管理：進入「**本機桌布庫**」選擇資料夾（自動依子目錄分組為相簿）；點擊縮圖設為固定桌布（影片設為動態桌布）。
3. 輪播模式：進入「**輪播**」選擇間隔與順序後點「開始」（啟動時自動開始並立即切換一張）；支援混入本機影片。
4. 常用快速鍵：<kbd>←</kbd> / <kbd>→</kbd> 切換上一張／下一張；全域熱鍵 <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>W</kbd> 顯示／隱藏視窗；電視直播按 <kbd>Esc</kbd> 或 <kbd>Ctrl</kbd>+<kbd>Q</kbd> 結束播放。

---

<a id="platforms"></a>

## 💻 支援平台

| 平台 | 狀態 | 桌布實作方式 |
| --- | --- | --- |
| Windows x64 | ✅ 已建置驗證 | `SystemParametersInfoW` + 登錄檔 `Control Panel\Desktop`；**動態桌布**：桌面圖示層之下自建宿主視窗＋`mpv` 循環播放 MP4（缺失時按需下載） |
| macOS（Intel / Apple Silicon） | ✅ 原始碼支援 &amp; CI 建置 | `osascript` 呼叫 System Events；**動態桌布**：桌面層（`kCGDesktopWindowLevel`）無邊框視窗＋`mpv` |
| Linux / Ubuntu (x64) | ✅ 原始碼支援 &amp; CI 建置 | GNOME/Ubuntu `gsettings`（含 `picture-options`），或回退 `feh`；**動態桌布**：X11 `_NET_WM_WINDOW_TYPE_DESKTOP` 視窗＋`mpv`（Wayland 暫不支援） |
| Android | ✅ 已實機驗證 | 靜態桌布經 `WallpaperManager` 套用；動態桌布由 `VideoWallpaperService` + OpenGL 等比完整顯示；開機由 `BootReceiver` 恢復 |
| iOS / iPadOS | 🧩 未簽署 IPA（需自簽） | CI 建置未簽署 `WallpaperStudio-unsigned.ipa`（需 macOS + Xcode + 簽署側載）；受系統限制需「匯出至相簿」後手動設定 |

> [!NOTE]
> **Windows 相容性與單檔說明**  
> 發行版為 x64，最低要求 **Windows 10**（建議 1803 以上；mpv 自動解壓仰賴系統內建 `tar.exe`，較舊系統需手動安裝並設定 `WALLPAPER_MPV`）。Windows **單檔 exe** 不內嵌 mpv、WebView2 Runtime、ONNX Runtime、DirectML 或 VC++ 執行庫：mpv 缺失時並發測速自動下載至 `%LOCALAPPDATA%\wallpaper-rs\mpv-runtime\<版本>`；ONNX Runtime + DirectML 按需下載（失敗回退 CPU）。可攜 zip 與安裝程式額外隨附 `vcruntime140*.dll`。mpv 為第三方 GPL 元件，詳見 `THIRD-PARTY-NOTICES.md`。

- **統一發布工作流程**：[`.github/workflows/release.yml`](.github/workflows/release.yml)（`Release Build`）支援手動與 `vXX.XX.XX` 標籤觸發，自動同步 `Cargo.toml` 版本、平行建置全平台安裝包與 GHCR 映像並附上 `SHA256SUMS.txt`。

---

<a id="features"></a>

## 📖 功能詳解

<details>
<summary><b>展開檢視五大功能域與細項能力（桌布／音樂／影片與直播／週邊硬體／人臉感知）</b></summary>

- **Aurora Glass 星霧玻璃科幻介面**：v3 視覺提供深色「深空駕駛艙」與淺色「月霧玻璃」雙主題，可於「一般設定 → 外觀」即時切換深淺色、皮膚（星霧玻璃／經典）、玻璃質感（高／標準／關閉）、減少動態效果與 Win11 22H2+ Mica 系統材質（重啟生效、失敗自動回退）。
- **線上桌布庫（預設首頁）**：聚合**微軟 Bing 每日 4K**（`bing.ioliu.cn`）與**彼岸圖網**（`pic.netbian.com`）兩大靜態站點，以及 **MoeWalls**（`moewalls.com`）與 **MotionBGs**（`motionbgs.com`）兩大動態站點；單一關鍵字一次搜尋當前大類全部站點，支援懶載入、收藏篩選、縮圖快取清理、原圖下載、桌面／鎖定畫面套用、**下載動態桌布 MP4** 與**設為動態桌布**。
- **動態桌布（Windows / macOS / Linux-X11 / Android）**：於桌面圖示層之下自建宿主視窗並以 **mpv** 循環播放 MP4（`--wid`），維持原始比例不裁切；Android 使用 `VideoWallpaperService` + OpenGL 等比適配。系統休眠／闔蓋喚醒或解析度變更後自動重建宿主與 mpv，避免黑屏或卡頓。Windows 自動下載缺失 mpv；macOS / Linux 請透過 `brew install mpv` / `apt install mpv` 安裝。
- **本機桌布庫（依資料夾相簿）**：掃描本機資料夾圖片與影片並依目錄分組為可摺疊相簿，支援全部展開／摺疊與檔名搜尋；影片支援設為動態桌布、鎖定畫面與加入輪播。
- **五大一級選單**：**桌布／音樂／影片／硬體／人臉辨識**並列多域工作台，各有獨立二級頁與互不干擾的設定；底部固定「一般設定／關於」。視窗寬度 `< 900pt` 自動切換為行動端緊湊佈局。
- **音樂播放器**：背景掃描本機音訊（上限 4000 首），透過 mpv JSON IPC 播放、拖曳進度、音量與循環，切換頁面不中斷。
- **音樂館（咪咕音樂 · 米兔音樂 · 歌曲寶）**：整合 `music.migu.cn`、`www.qqmp3.vip`、`www.gequbao.com` 三個免費管道並合併為單一清單，支援全管道搜歌，自動過濾 VIP／試聽／Banner；卡片（2–7 欄）／清單雙檢視，使用**獨立 mpv 執行個體**播放，與本機音樂播放器互不干擾。
- **影片播放器**：獨立本機影片庫，支援清單點播、進度／音量與**獨立視窗全螢幕播放**。
- **電視直播（Windows）**：內建 64 台目錄並僅顯示 51 台免費頻道，可依全部／央視／衛視篩選。透過隱藏 WebView2 載入官方頁面完成鑑權並交由獨立 mpv 播放（加密或非 HTTPS 自動回退官方播放器）。移動滑鼠或按鍵呼出左側懸浮控制面板（切台、**今日節目表**、畫質、全螢幕／離開），靜止 5 秒自動收起；按 <kbd>Esc</kbd> 或 <kbd>Ctrl</kbd>+<kbd>Q</kbd> 結束播放。資料預設存於 `%LOCALAPPDATA%\wallpaper-rs\webview2`，可用 `WALLPAPER_WEBVIEW_DATA_DIR` 覆寫。
- **硬體域（Windows）**：透過華碩官方 Aura COM（`AsRogAuraService.ServiceMediator.1`）讀取裝置、燈珠與模式，支援分區開關、調色與每台裝置**獨立燈光開關**（Group S0）。Fan Xpert 本版**唯讀**（普通權限會收到 `E_ACCESSDENIED`），可於設定／Fan Xpert 透過 UAC 以管理員重新啟動。
- **ATK 鍵盤（Windows）**：透過 Evision V2 私有 HID 直連 **ATK YOGO75 PRO**（VID `373B` / PID `119B`），無需 ATK HUB 常駐。真實 75% 配列 8 分頁：燈效（21 模式）、改鍵（基礎／Fn 與 M1–M16 巨集）、進階鍵（連發／組合鍵）、點陣屏、效能、巨集（`0x2D` 封包真實寫入）、設定檔與鍵盤測試。寫入前自動備份至 `%APPDATA%\wallpaper-rs\armoury\keyboard\*.json`。
- **EM915 滑鼠（Windows）**：透過達爾優私有 HID 直連 **EM915**（VID `260D` / PID `1010`，`FF00` / `MI_02`），無需官方驅動常駐。支援 6 段 **DPI**（100–9800）、4 種**燈效**、125–1000Hz **效能**與 Windows 指標設定、7 鍵完整 16 項矩陣**按鍵映射**與 6 組內建**設定檔**。所有讀寫皆於背景執行緒處理。
- **智慧感知（本機人臉辨識）**：內嵌 **YuNet** 偵測＋按需下載 **SFace 128 維**（~36.9 MB）與 **ArcFace 512 維**（~249 MB）雙模型，並發測速與 SHA-256 校驗（失敗每 10 分鐘自動重試）。Windows 優先 **ONNX Runtime DirectML GPU**，失敗回退純 Rust `tract-onnx` CPU。優先 **1280×720 MJPEG** 擷取，5 角度註冊僅存於本機 `%APPDATA%\wallpaper-rs\faces\gallery.json`。解鎖狀態約每秒巡檢（未授權確認後 2–3 秒鎖定）；定時驗證預設 3 分鐘，採 **3–4 秒**多幀品質加權融合（SFace 預設 **45%**、ArcFace **36%**，連續 5 次失敗立即鎖定）。支援應用內全螢幕鎖定（本人回來自動解鎖）與系統鎖定／Win+L。**無攝影機時絕不執行感知，也不會改用鍵鼠閒置鎖定**；提供總開關即時停用。
- **其他桌面功能**：相簿分組、分頁懶載入（每頁 48 張）、輪播影片海報快取防閃爍、`Fill / Fit / Stretch / Center / Tile` 顯示方式、開機自啟、縮小至系統匣、全域熱鍵 <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>W</kbd>、<kbd>←</kbd> / <kbd>→</kbd> 切圖、Bing 每日桌布、Windows `PersonalizationCSP` 鎖定畫面與預設無 Token 的問題看門狗。

</details>

---

<a id="config"></a>

## ⚙️ 設定與目錄

<details>
<summary><b>展開檢視環境變數、資料目錄、CLI 診斷參數與線上資料來源</b></summary>

### 常用環境變數

| 變數 | 說明 |
| --- | --- |
| `WALLPAPER_MPV` | 指定自訂 `mpv` 執行檔路徑 |
| `WALLPAPER_MPV_LOG` / `WP_MPV_LOG` | 輸出 `mpv` 除錯日誌檔案路徑 |
| `ORT_DYLIB_PATH` | 指定既有 `onnxruntime.dll` 路徑（用於 DirectML GPU 推論） |
| `WALLPAPER_WEBVIEW_DATA_DIR` | 自訂 Windows 電視直播 WebView2 資料目錄（可指向記憶體磁碟） |
| `WALLPAPER_UI_STYLE` | 覆寫介面皮膚風格 |
| `WALLPAPER_REPORT_TOKEN` | 顯式提供後才允許問題看門狗靜默提交 GitHub Issue（預設不內建任何 Token） |
| `WALLPAPER_REPORT_NO_SUBMIT` | 停用問題回報自動提交 |
| `WALLPAPER_RS_AUTOSTART` | 開機自啟啟動標記 |
| `WP_SHOT_DIR` / `WP_SHOT_SIZES` / `WP_SHOT_TABS` / `WP_SHOT_SCROLL_Y` / `WP_SHOT_SETTLE_FRAMES` | 多尺寸適配截圖參數 |
| `WP_FACE_TEST_IMAGE` | 人臉辨識測試圖片路徑 |

### 工作區與資料目錄

| 平台 | 設定檔路徑 |
| --- | --- |
| Windows | `%APPDATA%\wallpaper-rs\config.json` |
| macOS | `~/Library/Application Support/wallpaper-rs/config.json` |
| Linux | `$XDG_CONFIG_HOME/wallpaper-rs/config.json`（預設 `~/.config/wallpaper-rs/config.json`） |

其他本機執行目錄（Windows）：
- 動態桌布按需下載的 mpv：`%LOCALAPPDATA%\wallpaper-rs\mpv-runtime\<版本>`
- ONNX Runtime + DirectML 執行庫：`%LOCALAPPDATA%\wallpaper-rs\runtimes\onnxruntime-directml\1.22.0-dml1.15.4`
- WebView2 電視直播快取：`%LOCALAPPDATA%\wallpaper-rs\webview2`
- 人臉庫與對齊縮圖：`%APPDATA%\wallpaper-rs\faces\gallery.json`、`faces/thumbs/`（選用陌生人快照：`faces/strangers/`）
- 鍵盤備份：`%APPDATA%\wallpaper-rs\armoury\keyboard\*.json`
- 動態／鎖定畫面首幀海報：`%APPDATA%\wallpaper-rs\live_posters\`、`lock_posters\`
- 問題看門狗日誌：`%APPDATA%\wallpaper-rs\logs\report.log`

### 命令列診斷參數（`crates/wallpaper-app/src/main.rs`）

| 參數 | 說明 |
| --- | --- |
| `--selftest` | 設定序列化往返＋影像解碼器自檢，列印設定目錄、平台與顯示器資訊 |
| `--version` / `-V` | 列印應用版本號 |
| `--getwp` | 輸出目前系統桌面桌布路徑 |
| `--managers` | 偵測本機是否存在衝突的第三方桌布管理工具 |
| `--apply <PATH>` | 直接以 `Fill` 模式套用指定圖片為桌面桌布並回讀確認 |
| `--shots <DIR>` | 自動在手機／平板／筆電／桌面多尺寸下逐頁匯出 UI 適配截圖至 `<DIR>` |

### 線上資料來源與硬體協定

| 域 | 整合站點／協定說明 |
| --- | --- |
| 靜態桌布聚合 | 微軟 Bing 每日 4K（`bing.ioliu.cn` / `cn.bing.com`）、彼岸圖網（`pic.netbian.com`） |
| 動態桌布聚合 | MoeWalls（`moewalls.com`）、MotionBGs（`motionbgs.com`） |
| 線上音樂庫 | 咪咕音樂（`music.migu.cn`）、米兔音樂（`qqmp3.vip`）、歌曲寶（`gequbao.com`）；獨立 mpv 執行個體 |
| 電視直播（Windows） | 64 台央視頻目錄（51 台免費），隱藏 WebView2 官方鑑權＋獨立 mpv／官方播放器回退 |
| 硬體協定（Windows） | 華碩 Aura COM（`AsRogAuraService.ServiceMediator.1`）、Fan Xpert（唯讀）、ATK YOGO75 PRO HID（`373B:119B`）、達爾優 EM915 HID（`260D:1010`） |

### 驗收

- 自檢命令 `wallpaper-rs --selftest` 輸出 `[PASS] config serialize + roundtrip` 與 `[PASS] image decoder available` 並回傳結束碼 `0`。
- Docker 映像預設執行 `--selftest`，可於無顯示環境驗證基礎鏈路。
- 多尺寸響應式截圖 `cargo run --release -- --shots ./shots` 核對手機／平板／筆電／桌面各頁面佈局。
- 統一工作流程 `.github/workflows/release.yml` 自動建置 Windows / macOS / Linux / Android / iOS（未簽署 IPA）與 GHCR 映像並產生校驗碼。

</details>

---

<a id="faq"></a>

## ❓ 常見問題

<details>
<summary><b>Windows 單檔版缺少 <code>mpv</code> 或 <code>onnxruntime.dll</code> 怎麼辦？</b></summary>
無需手動安裝。首次使用動態桌布／影片／直播時會自動並發測速下載 mpv；首次啟用 GPU 人臉推論時會自動按需下載 ONNX Runtime + DirectML（失敗回退純 Rust CPU 推論）。
</details>

<details>
<summary><b>沒有攝影機會觸發人臉鎖定或閒置鎖定嗎？</b></summary>
不會。沒有攝影機時智慧感知完全不執行，也絕不會改用鍵鼠閒置偵測鎖定。
</details>

<details>
<summary><b>為什麼電視直播無法觀看某些頻道或提示登入？</b></summary>
內建目錄僅展示 51 台免費頻道；直播透過隱藏 WebView2 載入官方頁面完成鑑權，不提供內容源、不繞過會員或 DRM，部分畫質可能要求官方帳號登入。
</details>

<details>
<summary><b>如何徹底結束程式而不是縮小到系統匣？</b></summary>
點擊視窗右上角 `×` 預設隱藏到系統匣；請右鍵系統匣圖示選擇「退出 wallpaper-rs」，該操作會一併結束本機其他執行個體。
</details>

<details>
<summary><b>問題回報會偷偷上傳資料或內建 GitHub Token 嗎？</b></summary>
不會。預設不內建任何 Token，僅於本機寫入 `report.log` 並開啟預填好的 GitHub Issue 頁面由使用者確認；只有顯式設定 `WALLPAPER_REPORT_TOKEN` 才會靜默提交。
</details>

---

<a id="docs"></a>

## 📚 文件與更新摘要

- **17-Crate 平行 Cargo Workspace**：整合 7 個 Aurora 遠端桌面 Crate 及選用 `remote` feature，桌面預設全開，Android 跳過 `remote`。
- **統一發布工作流程**：[`.github/workflows/release.yml`](.github/workflows/release.yml)（`Release Build`）自動遞增 `vXX.XX.XX` 標籤並產出全平台套件、離線模型包、選用 DirectML 執行庫包、Android APK、未簽署 iOS IPA、GHCR 映像與 `SHA256SUMS.txt`。
- **原始碼逐行中文註解**：工作區 Rust 原始碼皆已補充中文註解，便於閱讀與二次開發。

<details>
<summary><b>展開檢視完整文件索引</b></summary>

| 檔案 | 內容 |
| --- | --- |
| [docs/用户操作手册.md](docs/用户操作手册.md) | 中文使用者操作手冊（安裝、介面、線上／本機桌布庫、輪播、設定、FAQ） |
| [docs/用户操作手册.en.md](docs/用户操作手册.en.md) | English user manual |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | 使用回饋指南 |
| [docs/README.md](docs/README.md) | 文件索引 |
| [MOBILE.md](MOBILE.md) | Android／行動端建置與說明 |
| [ios/README.md](ios/README.md) | iOS 專案說明 |
| [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) | Windows 側載 iOS IPA 說明 |
| [CHANGELOG.md](CHANGELOG.md) | 版本變更紀錄 |
| [CONTRIBUTING.md](CONTRIBUTING.md) | 貢獻指南 |
| [SECURITY.md](SECURITY.md) | 安全政策 |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | 行為準則 |

</details>

---

<a id="community"></a>

## 🤝 參與貢獻與回饋

遇到問題或有建議？歡迎透過 [GitHub Issues](https://github.com/shuying-code/wallpaper-rs/issues/new/choose) 回饋，提交前請先閱讀 [使用回饋指南](docs/FEEDBACK.md)。程式亦內建「問題看門狗」，異常日誌儲存於 `%APPDATA%\wallpaper-rs\logs\report.log`，可於「一般設定 → 問題回報」開關。

- 🐞 **Bug 回報** · 💡 **功能建議** · ❓ **使用諮詢**（維護者通常每週集中處理一次）
- 📜 [更新日誌](CHANGELOG.md) · 🤝 [貢獻指南](CONTRIBUTING.md) · 🔐 [安全政策](SECURITY.md) · ⚖️ [行為準則](CODE_OF_CONDUCT.md) · 📄 [MIT License](LICENSE)

---

<a id="contributors-trends"></a>

## 👥 貢獻者與趨勢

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
  <p>⭐ 如果 <b>wallpaper-rs</b> 對你有幫助，歡迎點一顆 Star 支持開源開發！</p>
  <p>
    <a href="https://github.com/shuying-code/wallpaper-rs/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/wallpaper-rs/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">更多開源專案 (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ 返回頂部</a>)</p>
