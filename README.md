<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="wallpaper-rs" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <h1>wallpaper-rs</h1>

  <p><b>跨平台桌面壁纸与多域工作台 · Rust + egui/eframe · 零 Electron</b><br />
  一套原生界面，集成静态/动态壁纸、在线音乐馆、电视直播、外设灯效驱动与本地人脸感知。</p>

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
    <a href="#-核心亮点"><b>核心亮点</b></a> ·
    <a href="#-界面预览"><b>界面预览</b></a> ·
    <a href="#-架构设计"><b>架构设计</b></a> ·
    <a href="#-快速开始"><b>快速开始</b></a> ·
    <a href="#-功能详解"><b>功能详解</b></a> ·
    <a href="#-配置与目录"><b>配置与目录</b></a> ·
    <a href="#-常见问题"><b>FAQ</b></a> ·
    <a href="#-参与贡献与反馈"><b>反馈</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/wallpaper-rs/releases/latest">📥 下载最新版</a> ·
    <a href="https://github.com/shuying-code/wallpaper-rs/issues/new/choose">🐛 提交 Issue</a> ·
    <a href="docs/用户操作手册.md">📖 用户手册</a> ·
    <a href="CHANGELOG.md">📜 更新日志</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 目录导航 / Table of Contents</kbd></summary>
  <ul>
  <li><a href="#-核心亮点">核心亮点</a></li>
  <li><a href="#-界面预览">界面预览</a></li>
  <li><a href="#-架构设计">架构设计</a></li>
  <li><a href="#-快速开始">快速开始</a></li>
  <li><a href="#-功能详解">功能详解</a></li>
  <li><a href="#-配置与目录">配置与目录</a></li>
  <li><a href="#-常见问题">FAQ</a></li>
  <li><a href="#-参与贡献与反馈">反馈</a></li>
  <li><a href="#contributors-trends">贡献者与趋势</a></li>
  </ul>
</details>

---

> [!TIP]
> **本地优先 · 零账号 · 零订阅 · 零遥测**  
> 默认进入「网上壁纸库」；人脸识别特征与缩略图仅存本机，无摄像头时绝不启用空闲检测锁屏；问题看门狗默认不内置任何上报 Token。电视直播由官方页面提供，可能要求官方账号登录。

---

## ✨ 核心亮点

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>🌌 Aurora Glass v3 星雾玻璃界面</h3>
      <p>深色「深空驾驶舱」与浅色「月雾玻璃」双主题，支持 Win11 Mica 材质、玻璃质感分级与减少动效。桌面双层悬浮导航 + 窄屏底部标签栏响应式适配，纯 Rust + <code>egui</code> 绘制，零 Electron。</p>
    </td>
    <td width="50%" valign="top">
      <h3>🖼️ 静态 / 动态壁纸全栈管理</h3>
      <p>聚合必应每日 4K、彼岸图网与 MoeWalls、MotionBGs，一次搜索全部站点；支持桌面图标层之下自建宿主 + <code>mpv</code> 循环播放动态壁纸（Win / macOS / Linux-X11）及 Android <code>VideoWallpaperService</code>。</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🎵 音乐馆 · 视频 · 51 路电视直播</h3>
      <p>本地音视频库 + 咪咕 / 米兔 / 歌曲宝免费在线音乐库（独立 <code>mpv</code> 实例）。Windows 提供 51 路央视 / 卫视直播，隐藏 WebView2 官方鉴权 + 原生 <code>mpv</code> 播放与自动回退。</p>
    </td>
    <td width="50%" valign="top">
      <h3>🎮 硬件灯效与外设直连（Windows）</h3>
      <p>华硕 Aura COM 灯效与 Fan Xpert（只读 + UAC 授权入口）；私有 HID 直连 <b>ATK YOGO75 PRO</b> 键盘（8 页签 + 宏写入）与 <b>达尔优 EM915</b> 鼠标（6 档 DPI / 灯效 / 回报率 / 7 键映射）。</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🧠 本地双模型人脸感知</h3>
      <p>内嵌 <b>YuNet</b> 检测 + 按需下载 <b>SFace 128 维</b> &amp; <b>ArcFace 512 维</b> 双模型多帧融合；Windows 优先 ONNX Runtime DirectML GPU，失败自动回退纯 Rust <code>tract-onnx</code> CPU。</p>
    </td>
    <td width="50%" valign="top">
      <h3>🧱 17-Crate 并行 Workspace</h3>
      <p>按基础/平台/壁纸/感知/外设/直播及 7 个集成的 Aurora 远程桌面 Crate 拆分为扁平 DAG，支持 <code>sense</code> / <code>peripherals</code> / <code>live</code> / <code>remote</code> 可选 feature 裁剪，大幅提升增量与跨端构建速度。</p>
    </td>
  </tr>
</table>

---

## 🖼️ 界面预览

<div align="center">
  <img src="assets/screenshot-online.png" width="100%" alt="网上壁纸库 — Aurora Glass 默认首页" />
  <br /><sub><b>网上壁纸库（默认首页）</b> · 聚合静态与动态多站点，一键搜索、预览与设置</sub>
</div>

<br />

<table>
  <tr>
    <td width="50%" align="center">
      <img src="assets/screenshot-library.png" width="100%" alt="本地壁纸库" />
      <br /><sub><b>本地壁纸库</b> · 按文件夹相册分组与分页懒加载</sub>
    </td>
    <td width="50%" align="center">
      <img src="assets/screenshot-slideshow.png" width="100%" alt="轮播与动态壁纸" />
      <br /><sub><b>轮播 · 动态壁纸</b> · 混入视频与海报缓存防闪烁</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="assets/screenshot-lighting.png" width="100%" alt="灯效与 Aura Sync" />
      <br /><sub><b>硬件域</b> · 灯效 &amp; Aura Sync / 外设驱动控制</sub>
    </td>
    <td width="50%" align="center">
      <img src="assets/screenshot-sense.png" width="100%" alt="本地人脸智能感知" />
      <br /><sub><b>智能感知</b> · 双模型本地人脸识别与锁屏策略</sub>
    </td>
  </tr>
</table>

<details>
<summary><b>📸 展开查看更多界面截图（音乐 / 视频 / 设置 / 移动端）</b></summary>

<br />

| 音乐播放器 | 视频播放器 |
| :---: | :---: |
| ![音乐](assets/screenshot-music.png) | ![视频](assets/screenshot-video.png) |

| 通用设置 | 壁纸设置（独立设置页） |
| :---: | :---: |
| ![通用设置](assets/screenshot-settings.png) | ![壁纸设置](assets/screenshot-settings-wallpaper.png) |

| 移动端 · 图库 | 移动端 · 音乐 | 移动端 · 设置 |
| :---: | :---: | :---: |
| ![移动图库](assets/screenshot-mobile-library.png) | ![移动音乐](assets/screenshot-mobile-music.png) | ![移动设置](assets/screenshot-mobile-settings.png) |

</details>

---

## 🏗️ 架构设计

**17-Crate 并行 Workspace 分层架构**

```mermaid
flowchart TB
    subgraph L0["L0 基础层（轻量快速输出 .rmeta）"]
        DOM["wp-domain"]
        KIT["wp-ui-kit"]
        APROTO["aurora-proto"]
        ACCORE["aurora-client-core"]
        KIT --> DOM
    end

    subgraph L1["L1 平台适配与并行领域引擎层"]
        INF["wp-infra-platform"]
        EW["wp-engine-wallpaper"]
        ES["wp-engine-sense (opt)"]
        EP["wp-engine-peripherals (opt)"]
        EL["wp-engine-live (opt)"]
        subgraph Aurora["Aurora 远程桌面子栈（feature: remote）"]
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

    subgraph L2["L2 页面与多端入口层"]
        PAGES["wp-ui-pages (纯 egui 页面)"]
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

### 技术栈总览

| 层 | 技术 / 说明 |
| --- | --- |
| GUI 框架 | `eframe 0.29` / `egui 0.29`（`glow` + 内嵌中文字体，Aurora Glass v3 主题令牌） |
| 图像处理 | `image 0.25`（jpeg/png/webp/bmp/gif/tiff）、`zune-jpeg`、`moxcms`（热点依赖在 release profile 固定 `opt-level = 3`） |
| 推理 / 感知 | 内嵌 YuNet + 按需下载 SFace / ArcFace；Windows 优先 `ort 2.0.0-rc.10`（ONNX Runtime DirectML），回退纯 Rust `tract-onnx 0.23` CPU |
| 摄像头 / 媒体 / 直播 | `nokhwa 0.10`、外部 `mpv`（JSON IPC / `--wid`）、Windows `wry 0.57.3` + `tao 0.37.3`（WebView2） |
| 网络 / 序列化 | `ureq 2`（TLS + native-certs + cookies）、`serde` / `serde_json`、`sha2 0.10`、`url 2`、`semver 1` |
| 系统集成 | `tray-icon 0.26`、`global-hotkey 0.6`、`rfd 0.14`、`windows 0.62` / `winreg 0.52`、`objc 0.2`、`gtk 0.18` |
| 移动端 | `winit 0.30`（`android-native-activity`）、`jni 0.22`、`android_logger`、`ios/`（XcodeGen） |

<details>
<summary><b>🧩 展开查看 17-Crate 编译拆分原理、依赖图与目录结构</b></summary>

#### 为什么按 Crate（包）划分 —— Cargo Workspace 多 Crate 并行

Cargo 的并行编译与增量缓存粒度是 **Crate**，而不是单个 `.rs` 文件。在单一 Crate 内，类型检查、借用检查与过程宏展开均为单线程串行执行，改动一行代码也会导致整个 Crate 失效重编。拆分出宽而扁平的 DAG Workspace 后，薄基础 Crate 一旦产出 `.rmeta`（无需等待 LLVM 代码生成），Cargo 即可在所有 CPU 核心上并行编译互不依赖的下游 Crate；再配合 `default-members`、`[target.'cfg(...)'.dependencies]`、可选 feature 与分层构建 profile（`[profile.dev]` 使用 `debug = "line-tables-only"` 并预优化热点依赖、`[profile.release-fast]` 快速验证、`[profile.release]` 启用 `lto = "thin"` / thin LTO），可显著缩短日常迭代与全量构建耗时。

**为什么 `wallpaper-rs` 拆分为这 17 个 Crate：** 彻底消除旧版约 1.98 MB 的单文件巨石（其中 `application.rs` 约 700 KB 混杂 5 个重型领域）以及每次构建桌面 `bin` 都重复链接 `cdylib` 的额外开销。

```mermaid
flowchart BT
    subgraph L0["L0: 薄基础层（1–2s 产出 .rmeta）"]
        wp_domain["wp-domain (领域模型)"]
        wp_ui_kit["wp-ui-kit (主题控件)"]
        aurora_proto["aurora-proto (协议定义)"]
        aurora_client_core["aurora-client-core (客户端核心)"]
    end

    subgraph L1["L1: 多核并行引擎（隔离重型依赖）"]
        wp_infra_platform["wp-infra-platform (windows/gtk/objc)"]
        wp_engine_wallpaper["wp-engine-wallpaper (ureq/image)"]
        wp_engine_sense["wp-engine-sense (tract-onnx/ort/nokhwa)"]
        wp_engine_peripherals["wp-engine-peripherals (Aura/ATK/EM915)"]
        wp_engine_live["wp-engine-live (wry/tao WebView2)"]

        subgraph L1R["L1R: Aurora 远程桌面并行栈（feature: remote）"]
            aurora_p2p["aurora-p2p (quinn)"]
            aurora_video["aurora-video (wgpu/mozjpeg)"]
            aurora_viewer["aurora-viewer (远程查看端)"]
            aurora_host["aurora-host (xcap/enigo)"]
            wp_engine_remote["wp-engine-remote (远程引擎封装)"]
        end
    end

    subgraph L2["L2: 纯 UI 页面与按目标端拆壳"]
        wp_ui_pages["wp-ui-pages (纯 egui 页面)"]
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

| 层级 / Crate | 隔离的重型依赖或解耦边界 | 直接的构建与维护收益 |
| --- | --- | --- |
| **薄 L0 基础层**：`wp-domain`、`wp-ui-kit`、`aurora-proto`、`aurora-client-core` | 零重型系统 / 网络依赖（仅领域模型、主题控件、协议与客户端核心） | 1–2 秒即可产出 `.rmeta`，打断配置 → 服务与 Android JNI 的反向依赖 |
| **并行 L1 引擎与 UI**：`wp-infra-platform` | `windows` / `gtk` / `objc` / 托盘 / 全局热键 / 电源与窗口材质 | 平台条件依赖隔离在单一 Crate，跨平台编译互不污染 |
| `wp-engine-wallpaper` | `ureq` / `image` / 静态与动态壁纸宿主机、相册、缩略图 | 壁纸主链路独立增量编译，与其它重引擎解耦 |
| `wp-engine-sense` | `tract-onnx` / `ort` DirectML / `nokhwa` 摄像头推理 | 最重的 ML 依赖被独立隔离，可用 `sense` feature 整块裁剪 |
| `wp-engine-peripherals` | Aura COM / ATK 与 EM915 HID / 本地与在线音乐及视频 | 硬件驱动与媒体逻辑并行编译，可用 `peripherals` feature 裁剪 |
| `wp-engine-live` | `wry` / `tao` WebView2 与直播鉴权宿主 | 仅 Windows 直播引入 WebView2 栈，可用 `live` feature 裁剪 |
| Aurora 远程桌面子栈：`aurora-p2p`、`aurora-video`、`aurora-viewer`、`aurora-host`、`wp-engine-remote` | `quinn` / `wgpu` / `mozjpeg` / `xcap` / `enigo` | 7 个远程桌面 Crate（含 L0 协议/核心）按职责隔离，可用 `remote` feature 整块裁剪 |
| `wp-ui-pages` | 仅依赖 `wp-domain`、`wp-ui-kit`、可选 `wp-engine-remote` 及 `eframe`/`egui` | 纯 `egui` 页面层与其余 5 个后端引擎完全解耦 |
| **按目标端拆壳**：`wallpaper-app` | 纯桌面 `bin`（`wallpaper-rs`，lib: `wallpaper_app`），无 `cdylib` | 可选 feature：`sense` / `peripherals` / `live` / `remote`（默认全开） |
| `wallpaper-android` | 独立 `cdylib`（导出 `libwallpaper_rs.so`）与 JNI 桥接 | 启用 `sense` / `peripherals` / `live`，自动跳过 `remote` 远程桌面栈 |

**增量与跨端构建收益：**
- 修改 UI / 页面层（`wp-ui-pages`）时，无需重编各后端引擎 Crate。
- 使用 `--no-default-features` 可直接跳过 ONNX、WebView2、HID 与 `remote` 远程桌面全部重依赖。
- 桌面默认构建（`default-members = ["crates/wallpaper-app"]`）完全跳过 Android `cdylib`。
- Android APK 构建自动跳过 `remote` 远程桌面子栈。

#### 目录结构

```text
wallpaper-rs/
├─ Cargo.toml                     # Workspace 根清单（default-members: crates/wallpaper-app）
├─ Cargo.lock
├─ README.md                      # 简体中文说明（另有 README.en / zh-TW / ja / ko / ru / es / fr / de / pt-BR）
├─ crates/
│  ├─ wp-domain/                  # L0 领域层：配置（config）、契约（contracts）、模型（domain）、路径（paths）、诊断（diag）
│  ├─ wp-ui-kit/                  # L0 公共 UI 组件层：主题（theme）、星雾玻璃控件（kit）、多尺寸截图（shot）
│  ├─ aurora-proto/               # L0 远程桌面协议定义（零重型 OS/网络依赖）
│  ├─ aurora-client-core/         # L0 远程桌面客户端核心状态与逻辑
│  ├─ wp-infra-platform/          # L1 平台基础设施层：自启 / 提权 / 热键 / 权限 / 电源 / 托盘 / 窗口材质 / 外链打开
│  ├─ wp-engine-wallpaper/        # L1 壁纸引擎：静态/动态壁纸设置、相册、全盘扫描、缩略图与在线壁纸源（provider）
│  ├─ wp-engine-sense/            # L1 智能感知引擎（feature: sense）：YuNet + SFace/ArcFace、摄像头、ONNX/tract、离开虚化
│  ├─ wp-engine-peripherals/      # L1 外设与媒体引擎（feature: peripherals）：Aura COM、ATK、EM915、音乐/视频与上报
│  ├─ wp-engine-live/             # L1 直播引擎（feature: live）：频道目录、节目单、WebView2 鉴权宿主与 mpv 播放器
│  ├─ aurora-p2p/                 # L1 Aurora 远程桌面 P2P 传输层（quinn）
│  ├─ aurora-video/               # L1 Aurora 远程桌面视频编解码层（mozjpeg）
│  ├─ aurora-viewer/              # L1 Aurora 远程桌面观看端（wgpu 渲染）
│  ├─ aurora-host/                # L1 Aurora 远程桌面被控端（xcap 采集 / enigo 输入）
│  ├─ wp-engine-remote/           # L1 远程桌面引擎桥接层（feature: remote），集成 aurora-* 子栈
│  ├─ wp-ui-pages/                # L2 页面层：依赖 wp-domain / wp-ui-kit / 可选 wp-engine-remote（不直接依赖其它后端引擎）
│  ├─ wallpaper-app/              # L2 桌面主入口（bin: wallpaper-rs, lib: wallpaper_app）、单实例协调与 CLI 诊断
│  └─ wallpaper-android/          # L2 Android 独立 cdylib（libwallpaper_rs.so）与 JNI 桥接（无 remote）
├─ ios/                           # iOS XcodeGen 工程与 Windows 侧载说明
├─ packaging/                     # windows / macos / linux / android 打包脚本与资源
├─ assets/                        # 应用截图与资源
├─ tests/                         # 集成测试
├─ docs/                          # 用户操作手册（中/英）、反馈指南与文档索引
├─ Dockerfile                     # 容器镜像构建（默认运行 --selftest）
├─ .github/workflows/release.yml  # 统一多端发布工作流（Release Build）
└─ CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md / MOBILE.md / LICENSE
```

</details>

---

## 🚀 快速开始

### 预编译产物下载（推荐）

前往 [最新 Release](https://github.com/shuying-code/wallpaper-rs/releases/latest) 下载对应平台产物：

| 平台 | 便携版 | 安装包 / 附加包 |
| --- | --- | --- |
| Windows (x64) | [.zip](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-windows-x64.zip) · [单文件 exe](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-windows-x64.exe) | [安装器 setup.exe](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-windows-x64-setup.exe) · [离线人脸模型包](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-face-model-pack.zip) · [可选 DirectML 运行库](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-directml-runtime.zip) |
| macOS (Universal, Intel+M 芯片) | [.tar.gz](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-macos-universal.tar.gz) | [.dmg](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-macos-universal.dmg) |
| Linux / Ubuntu (x64) | [.tar.gz](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-linux-x64.tar.gz) | [.deb](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-linux-x64.deb) · [.AppImage](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-linux-x64.AppImage) |
| Android | — | [.apk](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-android-universal.apk)（arm64 / armv7 / x86_64） |
| iOS | — | `WallpaperStudio-unsigned.ipa`（未签名，需自签侧载） |

### 源码构建 & 容器自检

需要 Rust **1.85+**（`wry` / `tao` 要求 1.85+）。`default-members = ["crates/wallpaper-app"]`，默认启用 `["sense", "peripherals", "live", "remote"]`。

```bash
# 桌面端全功能构建（产物：target/release/wallpaper-rs[.exe]）
cargo build --release

# 精简构建（跳过人脸识别 / 外设 / 直播 / 远程桌面可选引擎）
cargo build --release --no-default-features

# Docker 容器镜像（默认执行 --selftest）
docker pull ghcr.io/shuying-code/wallpaper-rs:latest
docker run --rm ghcr.io/shuying-code/wallpaper-rs:latest --selftest
```

> Linux 需安装：`libxkbcommon-dev libgtk-3-dev libgl1-mesa-dev libayatana-appindicator3-dev libx11-dev libxi-dev libxrandr-dev libxcursor-dev libxinerama-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev`。  
> 移动端构建见 [MOBILE.md](MOBILE.md)、[ios/README.md](ios/README.md) 与 [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md)。

### 上手使用

1. 打开程序默认进入「**网上壁纸库**」，可在「静态壁纸 / 动态壁纸」两大类间切换；关键词一次搜索当前大类全部站点，点开大图设为桌面 / 锁屏 / 下载原图，动态类还能下载 MP4 或**设为动态壁纸**。
2. 本地管理：进入「**本地壁纸库**」选择文件夹（自动按目录分组为相册）；点击缩略图设为固定壁纸（视频设为动态壁纸）。
3. 轮播模式：进入「**轮播**」选择间隔与顺序后点「开始」（轮播模式启动时自动开始并在打开瞬间先换一张）；支持混入本地视频。
4. 常用快捷键：<kbd>←</kbd> / <kbd>→</kbd> 切换上一张 / 下一张；全局热键 <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>W</kbd> 显示/隐藏窗口；电视直播中按 <kbd>Esc</kbd> 或 <kbd>Ctrl</kbd>+<kbd>Q</kbd> 结束播放。

---

## 💻 支持的平台

| 平台 | 状态 | 设置壁纸的实现 |
| --- | --- | --- |
| Windows x64 | ✅ 已构建验证 | `SystemParametersInfoW` + 注册表 `Control Panel\Desktop`；**动态壁纸**：桌面图标层之下自建宿主窗口 + `mpv` 循环播放 MP4（mpv 缺失时按需下载） |
| macOS（Intel / Apple Silicon） | ✅ 源码支持 & CI 构建 | `osascript` 调用 System Events 设置桌面图片；**动态壁纸**：桌面层（`kCGDesktopWindowLevel`）无边框窗口 + `mpv` |
| Linux / Ubuntu (x64) | ✅ 源码支持 & CI 构建 | GNOME/Ubuntu `gsettings`（含 `picture-options`），或回退到 `feh`；**动态壁纸**：X11 `_NET_WM_WINDOW_TYPE_DESKTOP` 窗口 + `mpv`（Wayland 会话暂不支持） |
| Android | ✅ 已真机验证 | 静态壁纸经 `WallpaperManager` 设置；动态壁纸由 `VideoWallpaperService` + OpenGL 等比完整显示；开机自启由 `BootReceiver` 恢复 |
| iOS / iPadOS | 🧩 未签名 IPA（需自签） | CI 构建未签名 `WallpaperStudio-unsigned.ipa`（需 macOS + Xcode + 签名侧载）；受系统限制需「导出到相册」后手动设为墙纸 |

> [!NOTE]
> **Windows 兼容性与单文件说明**  
> 发行版为 x64，最低要求 **Windows 10**（建议 Windows 10 1803 及以上；mpv 自动解压依赖系统自带 `tar.exe`，更旧系统需自行安装并设置 `WALLPAPER_MPV`）。Windows **单文件 exe** 不内嵌 mpv、WebView2 Runtime、ONNX Runtime、DirectML 或 VC++ 运行库：mpv 缺失时并发测速自动下载至 `%LOCALAPPDATA%\wallpaper-rs\mpv-runtime\<版本>`；ONNX Runtime + DirectML 缺失时按需下载（失败回退 CPU）。便携 zip 与安装器额外随包附带 `vcruntime140*.dll`。mpv 为第三方 GPL 组件，详见随包 `THIRD-PARTY-NOTICES.md`。

- **统一发布工作流**：[`.github/workflows/release.yml`](.github/workflows/release.yml)（`Release Build`）支持 `workflow_dispatch` 手动触发与 `vXX.XX.XX` 标签触发，自动同步 `Cargo.toml` 版本号、并行构建全平台安装包与 GHCR 镜像，并生成 `SHA256SUMS.txt` 附加到 Release。

---

## 📖 功能详解

<details>
<summary><b>展开查看全部五大功能域与细分能力说明（壁纸 / 音乐 / 视频与直播 / 外设硬件 / 人脸感知）</b></summary>

- **Aurora Glass · 星雾玻璃科幻界面**：v3 视觉皮肤提供深色「深空驾驶舱」与浅色「月雾玻璃」两套主题。深色模式以近黑蓝底、青蓝 / 紫罗兰极光、细网格与星点构成环境背景，卡片与面板采用半透明玻璃、顶部高光、冷色描边与柔和边缘光；顶栏使用 `WALLPAPER //`、`SYS //` 等 HUD 微标签，品牌标记带发光徽记，页面边界带驾驶舱角标。所有页面共享同一套主题令牌，可在「通用设置 → 外观」即时切换浅色 / 深色，并调节界面皮肤（星雾玻璃 / 经典）、玻璃质感（高 / 标准 / 关闭）、减少动效与 Windows 系统材质（Win11 22H2+ Mica，需重启生效，失败自动回退），不影响任何壁纸、音乐、视频、硬件或感知功能。
- **网上壁纸库（多站点在线汇总，默认首页）**：自动汇总四个真实壁纸站点，并分为**静态壁纸 / 动态壁纸两大类**——静态类聚合**微软必应每日壁纸 4K**（`bing.ioliu.cn`，每日更新，可下载 3840×2160 原图）与**彼岸图网**（`pic.netbian.com`，4K / 5K / 8K）；动态类聚合 **MoeWalls**（`moewalls.com`）与 **MotionBGs**（`motionbgs.com`）。界面不再显示「壁纸来源」，**关键词一次搜索当前大类全部站点**，分类与分页统一浏览。缩略图懒加载，点开大图预览后可**下载原图 / 设为桌面壁纸 / 设为锁屏**，原图下载完成后自动执行所选操作。动态壁纸除可下载封面静图外，还额外提供**「下载动态壁纸 MP4」**按钮（保存到 `图片/网上壁纸库/<站点>`）；还提供**「设为动态壁纸」**（Windows / macOS / Linux-X11 自建桌面宿主，Android 使用系统动态壁纸服务）。列表支持**收藏 / 仅看收藏**与「清理缩略图缓存」，预览里还提供「打开图片页面」「设为锁屏」「**轮播(原图)**」「上一张 / 下一张」。
- **动态壁纸（Windows / macOS / Linux-X11 / Android）**：在动态壁纸站（MoeWalls / MotionBGs）的预览里点「**设为动态壁纸**」。Windows / macOS / Linux-X11 会在桌面**图标层之下**自建宿主窗口（Windows `WorkerW` / `Progman`；macOS 桌面层 `NSWindow`；Linux X11 `_NET_WM_WINDOW_TYPE_DESKTOP`），用 **mpv** 循环播放 MP4（`--wid`），按原始宽高比完整显示、不裁剪边缘。Android 通过内置 `VideoWallpaperService` 循环播放，并经 OpenGL 等比适配完整画面；视频比例与屏幕不一致时会留黑边，而不是裁切或拉伸，首次设置需在系统预览页点「设为壁纸」确认。**笔记本合盖 / 系统休眠**：动态壁纸不会阻止系统息屏或休眠；唤醒、开盖或分辨率变化后会自动重建桌面宿主与 mpv，并重新应用当前壁纸，避免黑屏或卡帧。点「**停止动态壁纸**」或退出程序即恢复。**mpv 不随发行包分发**——Windows 会检测本机 mpv，缺失时从上游按需下载到 `%LOCALAPPDATA%\wallpaper-rs\mpv-runtime\<版本>`，已有缓存时自动检查更新；macOS / Linux 需本机已安装 mpv（`brew install mpv` / `apt install mpv`）。mpv 为第三方 GPL 组件，见随包 `THIRD-PARTY-NOTICES.md`。
- **本地壁纸库（按文件夹相册）**：从本地文件夹批量扫描**图片与视频**（可含子文件夹），自动按所在文件夹分组为相册；每个相册可单独**展开 / 折叠**，顶部提供「全部展开 / 全部折叠」，并支持按文件名搜索过滤。视频卡片提供「**设为动态壁纸** / 设为锁屏」，也可加入轮播。
- **五个一级菜单**：界面为**壁纸 / 音乐 / 视频 / 硬件 / 人脸识别**并列的多域工作台，各带独立二级页（壁纸：网上壁纸库 / 本地壁纸库 / 轮播 / 每日壁纸 / 壁纸设置；音乐：音乐播放器 / 音乐库 / 音乐设置；视频：视频播放器 / 电视直播 / 视频设置；硬件：控制面板 / 设备清单 / 键盘 / 鼠标 / 灯效 & Aura Sync / 散热 Fan Xpert / 硬件设置；人脸识别：实时感知 / 锁屏策略 / 识别设置），底部固定「通用设置 / 关于」。**每个一级菜单的设置彼此独立**。桌面端是左栏双层悬浮导航，窗口宽度 `< 900pt` 时自动折成移动端紧凑布局。
- **音乐播放器**：选择本地音乐文件夹后后台枚举音频（mp3 / flac / wav / m4a / aac / ogg / opus / wma / aiff / ape / wv / mka，单次上限 4000 首），支持列表点播、上一首 / 下一首、进度拖动、音量与静音、循环；播放复用 mpv 的 JSON IPC，切换页面不打断播放，状态栏持续显示当前曲目。
- **音乐库 / 音乐馆（咪咕音乐 · 米兔音乐 · 歌曲宝）**：聚合咪咕音乐官方在线乐库 `https://music.migu.cn/v5/#/musicLibrary`、免登录可在线收听的米兔音乐 `https://www.qqmp3.vip/` 与歌曲宝 `https://www.gequbao.com/` 三个免费渠道，所有歌曲合并成同一个列表，不按来源分栏。每首歌都带「全渠道搜歌」，可按歌名 / 歌手同时搜索所有渠道并直接播放其它可播放版本。页面为原生界面，只展示分类歌曲与可免费完整收听的曲目，自动过滤 Banner、专辑、电台、会员推广以及 VIP / 付费 / 试听曲目；每首歌都带封面，支持**卡片 / 列表**双视图，卡片按窗口宽度自适应 2–7 列。点击歌曲由音乐库专用的内置 mpv 播放器播放，不打开网页播放器，也不会进入本地「音乐播放器」的播放列表；当前歌曲下方显示「音乐来源：音乐馆 · 在线免费」。音乐库拥有独立的 mpv 实例、播放状态、音量与循环，本地播放器的播放 / 上一首 / 下一首不会控制音乐库，反之亦然。汽水音乐暂无免登录公开音频地址，`music.haom.ren`、`pjmp3.de`、`www.9ku.com` 当前不可访问，均未接入。
- **视频播放器**：独立的本地视频库（mp4 / webm / mkv / mov / m4v / avi / wmv / flv / ts / mpg / mpeg / ogv / 3gp），支持列表点播、进度 / 音量控制，以及**独立窗口全屏播放**。
- **电视直播（Windows）**：内置 64 路频道目录并只展示 51 路免费频道，可按全部 / 央视 / 卫视筛选和搜索。隐藏 WebView2 加载央视频官方页面完成鉴权，可原生解码的清晰流交给独立 mpv 窗口；加密、非 HTTPS 或 mpv 不可用时自动回退官方播放器。播放时移动鼠标或按任意键会在画面左侧呼出**悬浮控制面板**：左栏直接切台，右栏显示该频道的**今日节目单**并高亮当前节目，也可按官方返回的档位切换清晰度、切换全屏 / 窗口或退出；鼠标与键盘静止约 5 秒后面板自动收起，再次移动鼠标或按键即可重新呼出。切台时先显示全屏「正在切换频道」提示页，等新频道画面就绪后再撤下，不暴露旧频道原始画面。按 <kbd>Esc</kbd> 或 <kbd>Ctrl</kbd>+<kbd>Q</kbd> 直接结束直播。关闭播放器窗口同样结束直播；不提供内容源、不绕过会员 / DRM，需联网并可能要求官方登录。Windows 需要 Microsoft Edge WebView2 Runtime（Windows 11 通常已内置）。WebView2 数据默认写入 `%LOCALAPPDATA%\wallpaper-rs\webview2`，不会在 exe 旁生成 `<exe>.WebView2`；可用 `WALLPAPER_WEBVIEW_DATA_DIR` 指向内存盘。WebView2 本身不支持纯内存 profile，内存盘重启后需重新登录官方账号。
- **硬件域（Windows）**：通过华硕官方 Aura COM 服务（`AsRogAuraService.ServiceMediator.1`）读取灯效设备、灯珠数量与可用模式，可分区开关、调色 / 亮度 / 速度并下发灯效；「控制面板 / 设备清单 / 键盘 / 鼠标 / 灯效 & Aura Sync / 散热 Fan Xpert」六页分别展示整机状态、风扇通道与温度曲线。设备清单、设备详情卡与灯效页还为每台 Aura 设备提供**独立灯光开关**：关闭时只把该设备在 Group S0 的 LED 软件熄灭，其他设备保持当前效果；没有独立 LED 节点的设备明确标为「不可独立控制」。Fan Xpert 本版**只读**（标定表与曲线可看可编辑并保存到本地，但普通权限无法下发），因为 `AsusFanControlService` 对普通会话返回 `E_ACCESSDENIED`，程序不会假装已经写入。**硬件设置 / Fan Xpert 可直接发起系统 UAC 管理员授权并以管理员模式重启**，用于访问仅限 Administrators 的硬件通道；非 Windows 或未安装 Aura 服务时页面显示明确的空状态说明，不会阻塞界面。
- **ATK 键盘（Windows）**：「硬件 › 键盘」通过 ATK Evision V2 私有 HID 协议读取并控制 **ATK YOGO75 PRO**（VID `373B` / PID `119B`），不需要 ATK HUB 常驻。页面按真实 75% 配列绘制键盘，内置灯效 / 改键 / 高级键 / 点阵屏 / 性能 / 宏 / 配置 / 键盘测试八个页签：灯效支持 21 种模式与亮度 / 速度 / 颜色 / 全彩；改键支持基础层与 Fn 层并可将 M1–M16 宏绑到任意键；高级键支持连发（间隔 / 次数）与组合键（Ctrl / Shift / Alt / Win + 基础键）；点阵屏支持模式、亮度、速度、颜色和全灭；性能页支持 Win 锁 / WASD 互换 / Win-Mac / 六键无冲 / 低延迟 / 睡眠时间；宏最多 16 个槽位，按 ATK HUB v3 的 `0x2D` 数据包真实写入键盘。所有写入都必须点击「应用到键盘 / 下发当前键位 / 下发宏到键盘」，写入前自动把原矩阵或本地宏定义备份到 `%APPDATA%\wallpaper-rs\armoury\keyboard\*.json`。Evision V2 高级键只支持连发与组合键，不伪造 TGL / MT / SOCD / DKS；自定义点阵图像 / 动画、自定义灯效（253）、音乐律动（254）与固件升级明确引导至 ATK HUB v3；不调用复位、Bootloader 或工厂重置命令。
- **EM915 鼠标（Windows）**：「硬件 › 鼠标」通过达尔优私有 HID 协议（VID `260D` / PID `1010`，UsagePage `FF00` / Interface `MI_02`）读取并控制 **达尔优 EM915**，官方驱动无需常驻。设备中心显示 HID 版本、VID / PID、当前配置、回报率与最近采样时间，并提供鼠标外观与 7 键位置示意。内部页签：**DPI** 支持 6 个档位（100–9800 DPI，按官方分段编码）各自启用 / 颜色与 DPI+ / DPI- 循环；**灯效**支持常亮 / 呼吸 / 霓虹 / 指动四种模式与亮度 / 速度滑杆，常亮亮度拉到 0% 会按官方协议关闭灯光；**性能**支持 125 / 250 / 500 / 1000Hz 回报率、X / Y 灵敏度与 Windows 指针速度 / 双击速度 / 滚轮行数；**按键**支持前 7 个按键的真实功能映射，可选鼠标动作、DPI、多媒体、快捷键、Windows、火力键等官方动作或键盘单键，写入时完整回写 16 项矩阵并保留滚轮上下等固定项；**配置**支持 6 个设备内置配置切换与本机配置保存 / 应用 / 删除。所有 HID 读写都在后台线程执行，页面只在点击「应用…」后下发，并显示「本地待下发 / 与设备一致」状态。宏 / 压枪管理与固件升级、恢复出厂明确引导至官方驱动，不调用未验证的 `0x13` 宏写入或复位 / 刷机命令。
- **智能感知（本地人脸识别）**：通过系统摄像头（Windows Media Foundation）做在场检测，内嵌 **YuNet** 检测模型；**SFace 128 维**（约 36.9 MB）与 **ArcFace 512 维**（约 249 MB，Apache-2.0）两套特征模型同时参与识别，无需切换，录入一次即可同时生成两套特征。已录入人脸或首次录入时，软件会在后台自动下载缺失的模型与推理运行库，失败每 **10 分钟**自动重试，也可在「识别设置 → 双模型识别」手动下载或离线导入。日常陌生人巡检只跑轻量 SFace，定时验证与解锁仍同时使用两套模型。模型下载会从**多个国内可用镜像 / GitHub 加速渠道中并发测速、自动选最快地址**，失败顺序回退，并做大小与 SHA-256 校验。**Windows 有可用 GPU 时优先使用 ONNX Runtime DirectML**，同一后端兼容 NVIDIA / AMD / Intel 的 DirectX 12 显卡；GPU 运行库会先查找 exe 同目录、应用缓存或 `ORT_DYLIB_PATH` 指定的 `onnxruntime.dll`，缺失时再从多个 GitHub 加速渠道后台下载 ONNX Runtime + DirectML，缓存到 `%LOCALAPPDATA%\wallpaper-rs\runtimes\onnxruntime-directml\1.22.0-dml1.15.4`，成功后清理旧版本；DirectML 初始化、建会话或推理失败时自动回退纯 Rust `tract-onnx` CPU，其他平台也使用 tract CPU，不依赖 OpenCV，也不需要用户单独安装 CUDA / ROCm / OpenVINO。识别设置与实时感知页会显示双模型状态和当前实际后端。运行时优先申请 **1280×720 MJPEG** 采集，失败自动降级到 960×540 / 640×480，提高人脸裁剪的真实像素量。可在「锁屏策略 → 授权人脸」中录入姓名，摄像头画面内会直接显示当前步骤和动作提示，按提示依次完成正面、左侧、右侧、抬头、低头 **5 个角度**；每个角度只采样一帧，并同时生成 128 / 512 特征，同时检查尺寸、清晰度和姿态。特征与对齐缩略图只保存在本机 `%APPDATA%\wallpaper-rs\faces\gallery.json` 与 `faces/thumbs/`，不上传云端。**解锁状态下约每秒巡检画面中的多张人脸**，若画面中没有已录入本人，未授权人脸确认后 2–3 秒内锁定；定时身份验证默认 **3 分钟**（可调 1/3/5/10 分钟），手动解锁后重新计时。验证不再取单张最高分，而是对最近 **3–4 秒**的多帧相似度做稳健融合，至少两帧命中同一姓名且融合分数过阈值才授权；融合按人脸尺寸、检测分和清晰度降权模糊帧，且至少一帧质量达标才允许授权。两套模型使用各自分数分布分别判定，任意一套稳定命中已录入本人即可解锁；单帧高分只显示提示，不会触发解锁或验证通过。SFace 默认 **45%**（推荐 40%–50%，可调 30%–80%），ArcFace 默认 **36%**（可调 20%–65%）；解锁期间连续验证失败达到设定次数（默认 **5 次**，可调 3/5/10/20 次）会立即锁屏，验证成功或手动解锁后重新计数。人脸消失达到设定秒数后自动锁屏；人回来后识别到已录入本人即自动解除**应用内全屏锁屏**，画面中有其他未授权人脸也不会阻止本人解锁。锁屏方式可选「应用锁屏（可自动解锁）」或「系统锁屏 / Win+L」：应用锁屏会主动跳过息屏和 Win+L，避免解锁黑屏或进入 Windows 验证界面；系统锁屏进入安全桌面，第三方程序不能注入凭据，只能点亮屏幕、不模拟输入，仍需 Windows 认证。**没有摄像头时完全不进行智能感知，也不会改用键鼠空闲检测锁屏**。识别设置与实时感知页可打开系统摄像头隐私授权页。可选陌生人快照（默认关）保存在 `faces/strangers/`。实时感知 / 锁屏策略 / 识别设置页均提供**智能感知总开关**：关闭会立即停止摄像头采集、取消模型与运行库下载、还原被虚化的壁纸并停止一切自动锁屏判定。
- **侧栏显隐 / 权限请求 / 固定壁纸 / 轮播 / 显示方式 / 主题 / 配置持久化 / 开机自启 / 全盘扫描 / 托盘 / 全局热键 / 锁屏壁纸 / 看门狗上报**：完整支持按文件夹分组相册、大图库分页懒加载（每页 48 张）、轮播混入动态视频（mpv 首帧海报缓存防闪烁）、`Fill / Fit / Stretch / Center / Tile` 显示方式、开机自启（Windows `Run` 注册表 / macOS `LaunchAgent` / Linux autostart `.desktop` / Android `BootReceiver`）、关闭到系统托盘（Windows 尝试 `IsPromoted` 常显）、全局热键 <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>W</kbd>（回退 <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Shift</kbd>+<kbd>W</kbd> / <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>F9</kbd>）、<kbd>←</kbd> / <kbd>→</kbd> 切图、在线 Bing 每日壁纸（`cn.bing.com`）、Windows `PersonalizationCSP` 锁屏（含视频动态海报缓存）以及问题看门狗（**默认不内置任何 Token**，打开预填 GitHub Issue 页面；显式设置 `WALLPAPER_REPORT_TOKEN` 才静默提交）。

</details>

---

## ⚙️ 配置与目录

<details>
<summary><b>展开查看环境变量、数据目录、CLI 诊断参数与在线数据源</b></summary>

### 常用环境变量

| 变量 | 说明 |
| --- | --- |
| `WALLPAPER_MPV` | 指定自定义 `mpv` 可执行文件路径 |
| `WALLPAPER_MPV_LOG` / `WP_MPV_LOG` | 输出 `mpv` 调试日志文件路径 |
| `ORT_DYLIB_PATH` | 指定已有的 `onnxruntime.dll` 路径（用于 DirectML GPU 推理） |
| `WALLPAPER_WEBVIEW_DATA_DIR` | 自定义 Windows 电视直播 WebView2 数据目录（可指向内存盘） |
| `WALLPAPER_UI_STYLE` | 覆盖界面皮肤风格 |
| `WALLPAPER_REPORT_TOKEN` | 显式提供后才允许问题看门狗静默提交 GitHub Issue（默认不内置任何 Token） |
| `WALLPAPER_REPORT_NO_SUBMIT` | 禁用问题上报自动提交 |
| `WALLPAPER_RS_AUTOSTART` | 开机自启启动标记 |
| `WP_SHOT_DIR` / `WP_SHOT_SIZES` / `WP_SHOT_TABS` / `WP_SHOT_SCROLL_Y` / `WP_SHOT_SETTLE_FRAMES` | 多尺寸适配截图参数 |
| `WP_FACE_TEST_IMAGE` | 人脸识别测试图片路径 |

### 工作区与数据目录

| 平台 | 配置文件路径 |
| --- | --- |
| Windows | `%APPDATA%\wallpaper-rs\config.json` |
| macOS | `~/Library/Application Support/wallpaper-rs/config.json` |
| Linux | `$XDG_CONFIG_HOME/wallpaper-rs/config.json`（默认 `~/.config/wallpaper-rs/config.json`） |

其它本地运行目录（Windows）：
- 动态壁纸按需下载的 mpv：`%LOCALAPPDATA%\wallpaper-rs\mpv-runtime\<版本>`
- ONNX Runtime + DirectML 运行库：`%LOCALAPPDATA%\wallpaper-rs\runtimes\onnxruntime-directml\1.22.0-dml1.15.4`
- WebView2 电视直播缓存：`%LOCALAPPDATA%\wallpaper-rs\webview2`
- 人脸库与对齐缩略图：`%APPDATA%\wallpaper-rs\faces\gallery.json`、`faces/thumbs/`（可选陌生人快照：`faces/strangers/`）
- 键盘备份：`%APPDATA%\wallpaper-rs\armoury\keyboard\*.json`
- 动态/锁屏首帧海报：`%APPDATA%\wallpaper-rs\live_posters\`、`lock_posters\`
- 问题看门狗日志：`%APPDATA%\wallpaper-rs\logs\report.log`

### 命令行诊断参数（`crates/wallpaper-app/src/main.rs`）

| 参数 | 说明 |
| --- | --- |
| `--selftest` | 配置序列化往返 + 图像解码器自检，打印配置目录、平台与显示器信息 |
| `--version` / `-V` | 打印应用版本号 |
| `--getwp` | 输出当前系统桌面壁纸路径 |
| `--managers` | 检测本机是否存在冲突的第三方壁纸管理器 |
| `--apply <PATH>` | 直接以 `Fill` 模式应用指定图片为桌面壁纸并回读确认 |
| `--shots <DIR>` | 自动在手机/平板/笔记本/桌面多尺寸下逐页导出 UI 适配截图到 `<DIR>` |

### 在线数据源与硬件协议

| 域 | 集成站点 / 协议说明 |
| --- | --- |
| 静态壁纸聚合 | 微软必应每日壁纸 4K（`bing.ioliu.cn` / `cn.bing.com`）、彼岸图网（`pic.netbian.com`） |
| 动态壁纸聚合 | MoeWalls（`moewalls.com`）、MotionBGs（`motionbgs.com`） |
| 在线音乐库 | 咪咕音乐（`music.migu.cn`）、米兔音乐（`qqmp3.vip`）、歌曲宝（`gequbao.com`）；独立 mpv 实例 |
| 电视直播（Windows） | 64 路央视频频道目录（51 路免费），隐藏 WebView2 官方页鉴权 + 独立 mpv / 官方播放器回退 |
| 硬件协议（Windows） | 华硕 Aura COM（`AsRogAuraService.ServiceMediator.1`）、Fan Xpert（只读）、ATK YOGO75 PRO HID（`373B:119B`）、达尔优 EM915 HID（`260D:1010`） |

### 验收

- 自检命令 `wallpaper-rs --selftest` 输出 `[PASS] config serialize + roundtrip` 与 `[PASS] image decoder available` 并返回退出码 `0`。
- Docker 镜像默认执行 `--selftest`，可在无显示环境验证基础链路。
- 多尺寸响应式截图 `cargo run --release -- --shots ./shots` 核对手机 / 平板 / 笔记本 / 桌面各页面布局。
- 统一工作流 `.github/workflows/release.yml` 自动构建 Windows / macOS / Linux / Android / iOS（未签名 IPA）与 GHCR 镜像并生成校验和。

</details>

---

## ❓ 常见问题

<details>
<summary><b>Windows 单文件版缺少 <code>mpv</code> 或 <code>onnxruntime.dll</code> 怎么办？</b></summary>
无需手动安装。首次使用动态壁纸/视频/直播时会自动并发测速下载 mpv；首次启用 GPU 人脸推理时会自动按需下载 ONNX Runtime + DirectML（失败回退纯 Rust CPU 推理）。
</details>

<details>
<summary><b>没有摄像头会触发人脸锁屏或空闲锁屏吗？</b></summary>
不会。没有摄像头时智能感知完全不运行，也绝不会改用键鼠空闲检测锁屏。
</details>

<details>
<summary><b>为什么电视直播无法观看某些频道或提示登录？</b></summary>
内置目录仅展示 51 路免费频道；直播通过隐藏 WebView2 加载官方页面完成鉴权，不提供内容源、不绕过会员或 DRM，部分清晰度可能要求官方账号登录。
</details>

<details>
<summary><b>如何彻底退出程序而不是最小化到托盘？</b></summary>
点击窗口右上角 `×` 默认隐藏到系统托盘；请右键托盘图标选择「退出 wallpaper-rs」，该操作会一并结束本机其它实例。
</details>

<details>
<summary><b>问题上报会偷偷上传我的数据或内置 GitHub Token 吗？</b></summary>
不会。默认不内置任何 Token，仅在本地写入 `report.log` 并打开预填好的 GitHub Issue 页面由用户确认；只有显式设置 `WALLPAPER_REPORT_TOKEN` 才会静默提交。
</details>

---

## 📚 文档与更新摘要

- **17-Crate 并行 Cargo Workspace**：集成 7 个 Aurora 远程桌面 Crate 及可选 `remote` feature，桌面默认全开，Android 跳过 `remote`。
- **统一发布工作流**：[`.github/workflows/release.yml`](.github/workflows/release.yml)（`Release Build`）自动递增 `vXX.XX.XX` 标签并产出全平台包、离线模型包、可选 DirectML 运行库包、Android APK、未签名 iOS IPA、GHCR 镜像与 `SHA256SUMS.txt`。
- **源码逐行中文注释**：工作区 Rust 源码均已补充中文注释，方便阅读与二次开发。

<details>
<summary><b>展开查看完整文档索引</b></summary>

| 文件 | 内容 |
| --- | --- |
| [docs/用户操作手册.md](docs/用户操作手册.md) | 中文用户操作手册（安装、界面、网上/本地壁纸库、轮播、设置、FAQ） |
| [docs/用户操作手册.en.md](docs/用户操作手册.en.md) | English user manual |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | 使用反馈指南 |
| [docs/README.md](docs/README.md) | 文档索引 |
| [MOBILE.md](MOBILE.md) | Android / 移动端构建与说明 |
| [ios/README.md](ios/README.md) | iOS 工程说明 |
| [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) | Windows 侧载 iOS IPA 说明 |
| [CHANGELOG.md](CHANGELOG.md) | 版本变更记录 |
| [CONTRIBUTING.md](CONTRIBUTING.md) | 贡献指南 |
| [SECURITY.md](SECURITY.md) | 安全政策 |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | 行为准则 |

</details>

---

## 🤝 参与贡献与反馈

遇到问题或有建议？欢迎通过 [GitHub Issues](https://github.com/shuying-code/wallpaper-rs/issues/new/choose) 反馈，提交前请先阅读 [使用反馈指南](docs/FEEDBACK.md)。程序也内置「问题看门狗」，异常日志保存在 `%APPDATA%\wallpaper-rs\logs\report.log`，可在「通用设置 → 问题上报」开关。

- 🐞 **Bug 反馈** · 💡 **功能建议** · ❓ **使用咨询**（维护者通常每周集中处理一次）
- 📜 [更新日志](CHANGELOG.md) · 🤝 [贡献指南](CONTRIBUTING.md) · 🔐 [安全政策](SECURITY.md) · ⚖️ [行为准则](CODE_OF_CONDUCT.md) · 📄 [MIT License](LICENSE)

---

<a id="contributors-trends"></a>

## 👥 贡献者与趋势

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
  <p>⭐ 如果 <b>wallpaper-rs</b> 对你有帮助，欢迎点一颗 Star 支持开源开发！</p>
  <p>
    <a href="https://github.com/shuying-code/wallpaper-rs/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/wallpaper-rs/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">更多开源项目 (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ 返回顶部</a>)</p>
