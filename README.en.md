# wallpaper-rs

<p align="center">🌐 <b>Language</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

A **cross-platform desktop wallpaper app** built with **Rust + egui/eframe**
(Windows / macOS / Linux). One UI covers **fixed wallpaper**, **timed slideshow**
and **live wallpaper** (video). It opens on the **Online library** by default;
**no login, no subscription, no telemetry.**

<p>
  <img alt="build" src="https://github.com/shuying-code/wallpaper-rs/actions/workflows/build.yml/badge.svg">
  <img alt="Rust" src="https://img.shields.io/badge/rust-1.85%2B-orange">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-2f6fed">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green">
  <img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/wallpaper-rs?color=blue">
  <img alt="Downloads" src="https://img.shields.io/github/downloads/shuying-code/wallpaper-rs/total?color=green">
</p>

<p align="center">
  <img src="assets/screenshot-online.png" width="100%" alt="Online library">
</p>

<p align="center">
  <img src="assets/screenshot-library.png" width="49%" alt="Library">
  <img src="assets/screenshot-slideshow.png" width="49%" alt="Slideshow · live wallpaper">
</p>

---

## Download

Get the latest build from the [latest Release](https://github.com/shuying-code/wallpaper-rs/releases/latest):

| Platform | Portable | Installer |
|---|---|---|
| Windows (x64) | [.zip](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-windows-x64.zip) · [single-file exe](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-windows-x64.exe) | [setup.exe](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-windows-x64-setup.exe) |
| macOS (Universal, Intel + Apple Silicon) | [.tar.gz](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-macos-universal.tar.gz) | [.dmg](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-macos-universal.dmg) |
| Linux / Ubuntu (x64) | [.tar.gz](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-linux-x64.tar.gz) | [.deb](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-linux-x64.deb) · [.AppImage](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-linux-x64.AppImage) |
| Android | — | [.apk](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-android-universal.apk) |
| All versions |  | [Releases page](https://github.com/shuying-code/wallpaper-rs/releases/latest) |

> **Windows compatibility:** the Windows build is x64 and requires **Windows 10 or later** (Windows 10 1803+ recommended). Current Rust toolchains no longer support Windows 7 / 8 / 8.1; automatic mpv extraction also relies on the `tar.exe` bundled with Windows 10 1803+. On older builds, install mpv manually and set `WALLPAPER_MPV`. GPUs without DirectX 12 automatically fall back to CPU face inference; presence sensing is off by default, and basic wallpaper, slideshow and local video playback do not require a discrete GPU.

> Windows also ships a **single-file exe** (`wallpaper-rs-windows-x64.exe`) that **does not bundle mpv, WebView2 Runtime, ONNX Runtime, DirectML, or the VC++ runtime**. On first use of live wallpaper / lock screen the app **checks for a local mpv**, and if missing it **speed-tests several mirrors and downloads the fastest** portable mpv to `%LOCALAPPDATA%\wallpaper-rs\mpv-runtime\<version>`; an app-managed cache is checked in the background and switched atomically after a successful update. Face GPU acceleration reuses an existing `onnxruntime.dll` (next to the exe, in the app cache, or via `ORT_DYLIB_PATH`) when available; otherwise the app downloads ONNX Runtime + DirectML from the Release through multiple GitHub accelerators into `%LOCALAPPDATA%\wallpaper-rs\runtimes\onnxruntime-directml\1.22.0-dml1.15.4`, removes older versions, and falls back to CPU if that fails. mpv is a third-party GPL component. The VC++ runtime should come from Windows or another installed application; the portable ZIP and installer additionally carry `vcruntime140*.dll`, and the optional GPU runtime pack carries the MSVC runtime required by ONNX Runtime. See `THIRD-PARTY-NOTICES.md`.

You can also click the download links in the in-app **About** page.

## Features

- **Online wallpaper library (multi-site aggregate, default home)**: automatically aggregates four real wallpaper sites into **two major groups — static wallpapers and live wallpapers**. The static group combines **Bing Daily Wallpaper 4K** (`bing.ioliu.cn`, updated daily, download the 3840×2160 original) and **Netbian** (`pic.netbian.com`, 4K / 5K / 8K); the live group combines **MoeWalls** (`moewalls.com`) and **MotionBGs** (`motionbgs.com`). The UI no longer shows a "wallpaper source" selector. **One keyword search covers every site in the current group**, while categories and pagination are browsed as one combined list. Thumbnails lazy-load, and opening the preview lets you **download the original / set as desktop / set as lock screen**, with the chosen action running automatically once the original finishes downloading. Live wallpapers additionally offer **"Download live wallpaper MP4"** (saved to `Pictures/网上壁纸库/<site>`). The list supports **favorites / favorites-only** and "Clear thumbnail cache"; the preview also has "Open image page", "Set lock screen", **"Add to slideshow (original)"** and previous / next.
- **Live wallpaper (Windows / macOS / Linux-X11, self-hosted desktop layer)**: on a live site (MoeWalls / MotionBGs) click **"Set as live wallpaper"** — the app creates a host window **behind the desktop icons** (Windows `WorkerW` / `Progman`; macOS `NSWindow` at the desktop level; Linux X11 `_NET_WM_WINDOW_TYPE_DESKTOP`) and plays the MP4 on loop with **mpv** (`--wid`), while icons and the taskbar keep working; **"Stop live wallpaper"** or quitting restores everything. **mpv is not bundled** — Windows checks for a local mpv and downloads it on demand to `%LOCALAPPDATA%\wallpaper-rs\mpv-runtime\<version>`, updating an app-managed cache in the background; macOS / Linux need a system mpv (`brew install mpv` / `apt install mpv`). mpv is a third-party GPL component — see `THIRD-PARTY-NOTICES.md`.
- **Library (folder albums)**: scan a local folder (optionally recursive) and group **images and videos** into albums by their containing folder; each album can be **expanded / collapsed**, with "Expand all / Collapse all" in the toolbar and filename search. Video cards offer **"Set as live wallpaper" / "Set lock screen"** and can join the slideshow.
- **TV live (Windows)**: the Video section includes **TV live** with a built-in 64-channel CCTV / satellite catalog (51 free channels, with All / CCTV / Satellite filters and search). A hidden WebView2 host authenticates the official Yangshipin page; clear HLS streams go to an external **mpv** window, while encrypted / non-HTTPS / mpv-missing cases fall back to the official player. Move the mouse or press a key while watching to open the **floating control panel**: switch channels, browse **today's program guide** for the selected channel (the current programme is highlighted), choose a quality reported by the official page, toggle fullscreen / window, or exit. The panel auto-hides after about five seconds without mouse or keyboard activity. While switching channels a full-screen placeholder covers the player until the new stream is ready, so the previous channel's raw frames are never exposed. **Esc** or **Ctrl+Q** ends the session immediately. Closing the player window also ends it. No content sources, membership bypass or DRM circumvention is provided; Windows needs the WebView2 Runtime.
- **Collapsible sidebar**: the `☰` button in the title bar hides / shows the left navigation to focus on the images; the state is remembered.
- **Permission request & authorization guidance**: when a scan hits folders it cannot read, instead of silently skipping them the app shows a banner with "Request permission / Retry" (on macOS this triggers the system privacy prompt) and "Open folder location / Open authorization settings" to jump to the OS authorization page or the file manager, letting the operator grant access.
- **Fixed wallpaper**: click a thumbnail or "Set as wallpaper" to apply instantly.
- **Slideshow**: auto-change on an interval, sequential or random, with a progress bar showing time to the next change. **If the mode is Slideshow the app starts rotating on launch**, and it **swaps one image immediately on open** before the first interval.
- **Live wallpapers join the slideshow**: the playlist can mix in **videos (live wallpapers)**; when a video comes up the app hands the desktop to mpv and restores on the next item.
- **No flash when switching into a live wallpaper**: before the video starts, mpv grabs the **first-frame poster** and lays it on the desktop (cached under `<config dir>/live_posters/`), so the frame is identical before/after mpv renders — a seamless switch.
- **Display mode**: Fill / Fit / Stretch / Center / Tile (Windows registry; Linux via GNOME `picture-options`).
- **Theme**: light / dark toggle with instant restyle.
- **Persistent config**: folder, mode, interval, fit, theme and last wallpaper are saved locally.
- **Launch at login**: one toggle — Windows `Run` key, macOS `LaunchAgent`, Linux autostart `.desktop`.
- **Full-disk scan**: background scan of all drives for images (skips system/cache dirs, bounded).
- **Close to system tray (icon kept visible)**: the top-right "X" hides the window to the system tray (Windows notification area / macOS menu bar / Linux status area) instead of quitting; the taskbar button disappears and rotation keeps running. On Windows the app tries to pin its tray icon as always-visible (`IsPromoted` in `NotifyIconSettings`) so Win11 doesn't tuck it into the hidden-icons overflow; Settings also has an "Open tray settings" button to pin it manually. Single-click the tray icon to restore the window centered; the tray menu's Quit is a real exit — it ends this process and also closes every other running wallpaper-rs instance on the machine.
- **Global hotkey**: `Ctrl+Alt+W` toggles show/hide of the window (auto-fallback to `Ctrl+Alt+Shift+W` / `Ctrl+Alt+F9` if taken).
- **Display aware**: detects monitor count and primary resolution; HiDPI handled by the OS; applies to all monitors.
- **Redesigned, responsive UI**: a cool-neutral look with indigo accents (porcelain / near-black surfaces, colour reserved for status); on narrow windows (phone / tablet, width < 820pt) it collapses the sidebar into a bottom bar of the five primary sections, wraps controls, uses fluid 2–3 column cards and larger touch targets. Adapts across desktop, iOS and Android.
- **Presence sensing (local face recognition)**: the system webcam is used for presence detection with an embedded **YuNet** model. The **SFace 128-D** (~36.9 MB) and **ArcFace 512-D** (~249 MB, Apache-2.0) embedding models always run together, so switching models or enrolling twice is no longer required; one enrollment produces both embeddings. At startup the app downloads any missing models and inference runtime in the background, retries failures every **10 minutes**, and also offers manual download or offline import under **Presence settings → Dual-model recognition**. Model downloads probe multiple domestic mirrors and GitHub accelerators in parallel, use the fastest one, fall back on failure, and verify size plus SHA-256. **On Windows with a usable GPU, inference prefers ONNX Runtime DirectML**, which covers NVIDIA, AMD and Intel DirectX 12 GPUs through one backend. The app first reuses an existing `onnxruntime.dll` (next to the exe, in the app cache, or via `ORT_DYLIB_PATH`); if absent it downloads ONNX Runtime + DirectML through multiple GitHub accelerators into `%LOCALAPPDATA%\wallpaper-rs\runtimes\onnxruntime-directml\1.22.0-dml1.15.4`, removes older versions, and falls back to pure-Rust `tract-onnx` on the CPU if DirectML initialization, session creation or inference fails. Other platforms use tract CPU. No OpenCV, CUDA, ROCm or OpenVINO installation is required. Presence settings and the live monitor show both model states and the backend actually in use. Runtime capture prefers **1280×720 MJPEG** and falls back to 960×540 / 640×480, increasing the real pixel detail available for face crops. Under **Lock policy → Authorized faces**, enter a name and follow the on-camera step and action overlay through five poses — front, left, right, chin up and chin down. Each pose is sampled exactly once and produces both the 128-D and 512-D embeddings while checking face size, sharpness and head orientation. Embeddings and aligned thumbnails stay on this PC in `%APPDATA%\wallpaper-rs\faces\gallery.json` and `faces/thumbs/` and are never uploaded. **While unlocked, all detected faces are checked about once per second**; if no enrolled owner is in frame, an unauthorized face triggers a lock within roughly 2–3 seconds after confirmation. Timed identity checks still run on an interval (default **3 minutes**, options 1/3/5/10 minutes), and a manual unlock restarts the timer. Verification no longer takes the single highest frame score: it robustly fuses the recent **3–4 seconds** of frames and requires at least two frames with the same name plus a fused score above the threshold. Fusion down-weights blurry frames using face size, detector score and sharpness, and at least one frame must meet the quality floor. Each model is judged against its own score distribution; a stable match from either model is enough to unlock, and a single lucky frame is shown as a hint only and never authorizes an unlock or a timed check. The SFace threshold defaults to **45%** (recommended 40%–50%, adjustable 30%–80%); ArcFace defaults to **36%** (adjustable 20%–65%). After the configured number of consecutive failed checks (default **5**, options 3/5/10/20), the app locks immediately; a successful check or manual unlock resets the counter. When no face is seen for the configured delay the app locks. When an enrolled owner is recognized again, the **in-app fullscreen lock** is dismissed immediately and other faces in frame do not block that unlock. Lock mode can be **App lock** (auto-unlock supported) or **System lock / Win+L**: app lock deliberately skips monitor-off and Win+L so unlocking cannot flash black or enter the Windows verification screen; system lock uses the Windows secure desktop, which a normal process cannot bypass, so returning can only turn the display on without injecting input and Windows still requires authentication. **Without a camera no sensing runs at all, and keyboard/mouse idle is never used as a fallback lock trigger.** Optional stranger snapshots (off by default) go to `faces/strangers/`.
- **Paged lazy loading for large libraries**: an album with many images renders one page (48) at a time with a "Load more" button, on top of on-demand thumbnail decoding — thousands of images stay smooth and stay off your VRAM.
- **Multi-size adaptation screenshots (`--shots`)**: one command renders the UI at **phone / tablet / laptop / desktop** sizes for **each page (Library / Online / Slideshow / General settings / About plus the five section settings pages)** and saves PNGs, for quick responsive review.
- **Online daily wallpaper**: fetch the Bing daily image (`cn.bing.com`, reachable in China) with "Learn about this picture", like / dislike, previous / next, set as desktop / lock screen, and daily auto-rotate.
- **Lock screen**: also set the current wallpaper as the system lock screen (Windows writes `PersonalizationCSP`, raising the UAC elevation prompt automatically — click Yes to finish, no need to run as administrator manually; Ubuntu/GNOME `gsettings` lock-screen `picture-uri`; macOS lock screen follows the system wallpaper).
- **Cross-platform global hotkey**: Windows `RegisterHotKey`; macOS / Linux(X11) via `global-hotkey`; toggle show/hide.
- **Keyboard shortcuts**: `←` previous, `→` next.
- **Crash watchdog + auto-report**: a built-in monitor thread watches for hangs / crashes /
  functional errors (**network errors excluded**), writes a local log to
  `%APPDATA%\wallpaper-rs\logs\report.log`, and opens a **pre-filled GitHub Issues page** for the
  user to submit. **No token or credential is built in by default**; silent submission happens only
  when `WALLPAPER_REPORT_TOKEN` is explicitly provided. Toggleable, plus a manual "report now" button.
- **Single binary, pure Rust**: no WebView or runtime; embedded CJK font, no missing-glyph boxes.

## Screens

Cool-neutral look with indigo accents. Desktop uses a two-level sidebar — five sections (**Wallpaper / Music / Video / Hardware / Face**) plus their pages (Wallpaper: Online library / Library / Slideshow / Daily / Settings; Music: player / Settings; Video: player / Settings; Hardware: Dashboard / Devices / Lighting & Aura Sync / Fan Xpert / Settings; Face: Monitor / Lock policy / Settings) — with General settings and About pinned at the bottom. **Each section owns a separate settings page** for its own options — music and video even keep separate volume and repeat values — while General settings keeps theme, autostart, tray and hotkey, issue reporting and the config file. It opens on the **Online library** by default (toggle with `☰`); narrow/mobile widths switch to a bottom bar of the five sections plus General settings, and page tabs wrap onto a second line when they do not fit.

| Library | Slideshow |
|---|---|
| ![Library](assets/screenshot-library.png) | ![Slideshow](assets/screenshot-slideshow.png) |

| Music player | Video player |
|---|---|
| ![Music](assets/screenshot-music.png) | ![Video](assets/screenshot-video.png) |

| Face sensing | Lighting & Aura Sync |
|---|---|
| ![Face sensing](assets/screenshot-sense.png) | ![Lighting](assets/screenshot-lighting.png) |

| General settings |
|---|
| ![Settings](assets/screenshot-settings.png) |

| Wallpaper settings (each section has its own settings page) |
|---|
| ![Wallpaper settings](assets/screenshot-settings-wallpaper.png) |

Mobile compact layout (five-section bottom bar):

| Library | Music |
|---|---|
| ![Mobile library](assets/screenshot-mobile-library.png) | ![Mobile music](assets/screenshot-mobile-music.png) |

## Platforms

| Platform | Status | How the wallpaper is set |
|---|---|---|
| Windows x64 | ✅ Built & verified | `SystemParametersInfoW` + registry `Control Panel\Desktop`; **live wallpaper**: self-hosted window behind the desktop icons + `mpv` looping the MP4 |
| macOS | ✅ Source supported | `osascript` via System Events |
| Linux | ✅ Source supported | GNOME `gsettings`, falling back to `feh` |
| Android | 🧩 UI adapted (mobile toolchain required) | mobile host applies via `WallpaperManager` (needs `SET_WALLPAPER`); touch/narrow layout supported |
| iOS / iPadOS | 🧩 UI adapted (browse only) | iOS forbids programmatic wallpaper changes; export to Photos and set manually; touch/narrow layout supported |

## Config location

| Platform | Path |
|---|---|
| Windows | `%APPDATA%\wallpaper-rs\config.json` |
| macOS | `~/Library/Application Support/wallpaper-rs/config.json` |
| Linux | `$XDG_CONFIG_HOME/wallpaper-rs/config.json` (default `~/.config/wallpaper-rs/config.json`) |

## Build

Requires Rust 1.75+ (stable recommended).

```bash
cargo build --release
```

Output: `target/release/wallpaper-rs` (`wallpaper-rs.exe` on Windows).

### Run

```bash
cargo run --release
```

### Self-test

```bash
cargo run -- --selftest      # config serialization + image decoder check
cargo run -- --version       # print version
```

### Multi-size adaptation screenshots

```bash
cargo run --release -- --shots ./shots
# Renders phone(390×844) / tablet(834×1112) / laptop(1366×768, 1536×864) / desktop(1440×900)
# for each page (Library / Online / Slideshow / General settings / About + 5 section settings pages).
```

## Quick start

1. The app opens on the **Online library**: switch between four sites, search, page through, then set desktop / lock screen / download the original; live sites can also download the MP4 or **set a live wallpaper**.
2. For local images, open **Library** and click **Choose folder…**; click any thumbnail to set a fixed wallpaper (a video becomes a live wallpaper).
3. Open **Slideshow** to pick an interval/order and press **Start** (Slideshow mode starts automatically on launch); change the display mode and theme in **Settings** — configuration is saved automatically.

## License

[MIT](LICENSE) © shuying-code
