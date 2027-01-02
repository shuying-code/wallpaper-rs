# wallpaper-rs

<p align="center">🌐 <b>语言 / Language</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

**Rust + egui/eframe**로 만든 **크로스 플랫폼 데스크톱 배경화면 및 통합 워크벤치 앱**(Windows / macOS / Linux / Android)입니다. 하나의 UI에서 **고정 배경화면**, **슬라이드쇼**, **라이브(동영상) 배경화면**, **로컬/온라인 음악 라이브러리**, **로컬 동영상/TV 라이브**, **주변기기 LED/HID 제어**, **로컬 얼굴 인식 감지**를 제공합니다. 기본 화면은 **온라인 라이브러리**이며, **로그인·구독·원격측정 없음**. TV 라이브는 공식 페이지를 이용하므로 공식 로그인이 필요할 수 있습니다.

<p>
  <img alt="Release Build" src="https://github.com/shuying-code/wallpaper-rs/actions/workflows/release.yml/badge.svg">
  <img alt="Rust" src="https://img.shields.io/badge/rust-1.85%2B-orange">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux%20%7C%20Android%20%7C%20iOS-2f6fed">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green">
  <img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/wallpaper-rs?display_name=tag">
  <img alt="Downloads" src="https://img.shields.io/github/downloads/shuying-code/wallpaper-rs/total?color=green">
</p>

<p align="center"><img src="assets/screenshot-online.png" width="100%" alt="온라인 라이브러리"></p>
<p align="center"><img src="assets/screenshot-library.png" width="49%" alt="라이브러리"> <img src="assets/screenshot-slideshow.png" width="49%" alt="슬라이드쇼"></p>

---

## wallpaper-rs를 선택하는 이유

- **가벼운 네이티브 UI, Electron 미사용**: Rust + egui/eframe 및 내장 CJK 폰트. Windows TV 라이브만 필요 시 WebView2/mpv 사용.
- **5개 섹션 통합 워크벤치**: 배경화면·음악·동영상·하드웨어·얼굴 인식을 한 앱에 통합하고 좁은 화면은 하단 탭으로 자동 전환.
- **로컬·프라이버시 우선**: 계정/텔레메트리 없음. 얼굴 특징은 로컬에만 저장되며 카메라가 없으면 유휴 잠금을 사용하지 않습니다.
- **17-Crate 병렬 Cargo Workspace**: 기반/플랫폼/4개 도메인 엔진, 통합된 7개 Aurora 원격 데스크톱 crate(`aurora-proto`, `aurora-p2p`, `aurora-client-core`, `aurora-video`, `aurora-viewer`, `aurora-host`, `wp-engine-remote`), 그리고 `wp-ui-pages`, `wallpaper-app`, `wallpaper-android`로 구성하며 `sense` / `peripherals` / `live` / `remote` feature로 선택적 빌드 지원.

---

## 기능

- **Aurora Glass v3 UI**: 다크/라이트 테마, 유리 효과, 모션 줄이기, Windows 11 22H2+ Mica 지원.
- **온라인 라이브러리(기본 홈)**: Bing 4K(`bing.ioliu.cn`), Netbian, MoeWalls, MotionBGs를 정적/라이브 탭으로 통합 검색, 즐겨찾기, 원본/MP4 다운로드 및 배경/잠금/라이브 적용.
- **라이브 배경화면(Windows / macOS / Linux-X11 / Android)**: 아이콘 아래 호스트 + `mpv`(Android는 `VideoWallpaperService` + OpenGL). 절전 복귀 재구성 및 첫 프레임 포스터 캐시. **mpv 미포함**(Windows는 필요 시 자동 다운로드).
- **로컬 라이브러리·슬라이드쇼**: 폴더별 앨범, 페이지당 48개 지연 로딩, 동영상 혼합 슬라이드쇼, 채우기/맞추기/늘리기/가운데/바둑판.
- **음악·동영상·TV 라이브**: 로컬 음악(최대 4000곡) + 독립 mpv 온라인 음악 라이브러리(Migu/QQMP3/Gequbao); 로컬 동영상; Windows 64채널(무료 51) TV 라이브(DRM 우회 없음).
- **하드웨어(Windows)**: ASUS Aura COM(개별 LED 제어), Fan Xpert(읽기 전용 + UAC 재시작), ATK YOGO75 PRO HID(`373B:119B`, 백업 후 쓰기), Dareu EM915 HID(`260D:1010`).
- **얼굴 인식 감지**: 내장 YuNet + 자동 다운로드 SFace 128D / ArcFace 512D. Windows DX12 GPU에서는 ONNX Runtime DirectML 우선(실패 시 `tract-onnx` CPU). 5각도 등록, 다중 프레임 융합, 전체 스위치 제공.
- **시스템 통합·워치독**: 자동 시작, 트레이 최소화(Win11 `IsPromoted`), `Ctrl+Alt+W`, `←`/`→`, Bing 일일 배경, 잠금 화면 설정, 크래시 워치독(기본 토큰 내장 없음).

---

## 기술 스택 및 아키텍처

| 계층 | 기술 |
| --- | --- |
| GUI / 이미지 | `eframe 0.29` / `egui 0.29`, `image 0.25`, `zune-jpeg`, `moxcms` |
| 추론 / 감지 | YuNet + SFace/ArcFace, `ort 2.0.0-rc.10` (DirectML), `tract-onnx 0.23`, `nokhwa 0.10` |
| 미디어 / 라이브 / 네트워크 | 외부 `mpv`, `wry 0.57.3` + `tao 0.37.3` (WebView2), `ureq 2`, `serde`, `sha2` |
| OS / 모바일 | `tray-icon 0.26`, `global-hotkey 0.6`, `rfd 0.14`, `windows 0.62`, `winit 0.30`, `jni 0.22` |

```mermaid
flowchart TB
    subgraph L0["L0 기반 계층 (경량 고속 .rmeta)"]
        DOM["wp-domain"]
        KIT["wp-ui-kit"]
        APROTO["aurora-proto"]
        ACCORE["aurora-client-core"]
        KIT --> DOM
    end

    subgraph L1["L1 플랫폼 및 병렬 엔진 계층"]
        INF["wp-infra-platform"]
        EW["wp-engine-wallpaper"]
        ES["wp-engine-sense (opt)"]
        EP["wp-engine-peripherals (opt)"]
        EL["wp-engine-live (opt)"]
        subgraph Aurora["Aurora 원격 데스크톱 스택 (feature: remote)"]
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

    subgraph L2["L2 UI 페이지 및 타깃 셸 계층"]
        PAGES["wp-ui-pages (순수 egui 페이지)"]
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
        AND -.->|"live (remote 제외)"| EL
    end
```

### 왜 Crate 단위로 나누는가 — Cargo Workspace 멀티 Crate 병렬 빌드

**왜 Cargo Workspace 멀티 Crate 병렬화인가(가장 보편적, 최고 ROI):** Cargo의 병렬 컴파일 및 증분 캐시 단위는 `.rs` 파일이 아니라 **Crate**입니다. 단일 Crate 내부에서는 타입 검사, 빌림 검사, proc-macro 확장이 단일 스레드로 실행되며 한 줄만 수정해도 Crate 전체가 무효화됩니다. 넓고 평탄한 DAG Workspace를 구성하면 얇은 기반 Crate가 `.rmeta`를 출력하는 즉시(LLVM 코드 생성을 기다리지 않고) 독립적인 하위 Crate들을 모든 CPU 코어에서 병렬 컴파일합니다. `default-members`, `[target.'cfg(...)'.dependencies]`, 선택적 feature, 계층형 프로필(`[profile.dev]` `debug = "line-tables-only"` + 사전 최적화 의존성, `[profile.release-fast]`, `[profile.release]` `lto = "thin"` / thin LTO)과 결합해 빌드 효율을 극대화합니다.

**`wallpaper-rs`를 이 17개 Crate로 나눈 이유:** 기존 약 1.98 MB 단일 모놀리스(`application.rs` 약 700 KB에 5개 무거운 도메인 혼재)를 제거하고 데스크톱 `bin` 빌드마다 Android `cdylib`가 이중 링크되는 문제를 방지합니다.

```mermaid
flowchart BT
    subgraph L0["L0: 얇은 기반 계층 (1–2s .rmeta)"]
        wp_domain["wp-domain<br/>도메인 모델"]
        wp_ui_kit["wp-ui-kit<br/>테마 위젯"]
        aurora_proto["aurora-proto<br/>프로토콜"]
        aurora_client_core["aurora-client-core<br/>클라이언트 코어"]
    end

    subgraph L1["L1: 멀티코어 병렬 엔진 (무거운 의존성 격리)"]
        wp_infra_platform["wp-infra-platform<br/>windows / gtk / objc"]
        wp_engine_wallpaper["wp-engine-wallpaper<br/>ureq / image"]
        wp_engine_sense["wp-engine-sense<br/>tract-onnx / ort / nokhwa<br/>opt: sense"]
        wp_engine_peripherals["wp-engine-peripherals<br/>Aura / ATK / EM915 HID<br/>opt: peripherals"]
        wp_engine_live["wp-engine-live<br/>wry / tao WebView2<br/>opt: live"]

        subgraph L1R["L1R: Aurora 원격 데스크톱 병렬 스택 (opt feature: remote)"]
            aurora_p2p["aurora-p2p<br/>quinn"]
            aurora_video["aurora-video<br/>wgpu / mozjpeg"]
            aurora_viewer["aurora-viewer<br/>원격 뷰어"]
            aurora_host["aurora-host<br/>xcap / enigo"]
            wp_engine_remote["wp-engine-remote<br/>원격 엔진 래퍼"]
        end
    end

    subgraph L2["L2: 순수 UI 페이지 및 타깃별 셸"]
        wp_ui_pages["wp-ui-pages<br/>순수 egui 페이지"]
        wallpaper_app["wallpaper-app<br/>bin: wallpaper-rs<br/>default-members / cdylib 없음"]
        wallpaper_android["wallpaper-android<br/>cdylib: libwallpaper_rs.so<br/>remote 제외"]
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

| 계층 / Crate | 격리된 무거운 의존성 또는 디커플링 경계 | 직접적인 빌드·유지보수 이점 |
| --- | --- | --- |
| **얇은 L0 기반**: `wp-domain`, `wp-ui-kit`, `aurora-proto`, `aurora-client-core` | 무거운 OS/네트워크 의존성 제로 | 1–2초 내 `.rmeta` 출력, 설정→서비스 및 Android JNI 역방향 의존성 차단 |
| **병렬 L1**: `wp-infra-platform` | `windows` / `gtk` / `objc` / 트레이 / 단축키 | 플랫폼 의존성을 단일 Crate로 격리 |
| `wp-engine-wallpaper` | `ureq` / `image` / 정적·라이브 배경화면 | 핵심 배경화면 엔진 독립 증분 컴파일 |
| `wp-engine-sense` | `tract-onnx` / `ort` DirectML / `nokhwa` | 무거운 ML 스택을 `sense` feature로 분리 |
| `wp-engine-peripherals` | Aura COM / ATK / EM915 HID / 미디어 | 주변기기·미디어 로직을 `peripherals` feature로 분리 |
| `wp-engine-live` | `wry` / `tao` WebView2 | WebView2를 `live` feature로 분리 |
| Aurora 원격 데스크톱 스택: `aurora-p2p`, `aurora-video`, `aurora-viewer`, `aurora-host`, `wp-engine-remote` | `quinn` / `wgpu` / `mozjpeg` / `xcap` / `enigo` | 7개 원격 데스크톱 Crate(L0 포함)를 `remote` feature로 일괄 제어 |
| `wp-ui-pages` | `wp-domain`, `wp-ui-kit`, 선택적 `wp-engine-remote`, `eframe`/`egui`만 의존 | 순수 `egui` 페이지 계층으로 나머지 5개 백엔드 엔진과 완전 분리 |
| **타깃별 셸**: `wallpaper-app` / `wallpaper-android` | 순수 데스크톱 `bin`(`cdylib` 없음) / 독립 `cdylib`(`libwallpaper_rs.so`) | 데스크톱은 `sense`/`peripherals`/`live`/`remote`, Android는 `remote` 제외 |

**증분 및 크로스 타깃 빌드 이점:**
- UI/페이지 수정 시 백엔드 엔진 Crate를 다시 컴파일하지 않습니다.
- `--no-default-features`로 ONNX, WebView2, HID, `remote` 스택을 모두 생략합니다.
- 데스크톱 기본 빌드(`default-members`)는 Android `cdylib`를 생략합니다.
- Android APK 빌드는 `remote` 원격 데스크톱 스택을 생략합니다.

---

## GUI 개요

데스크톱은 2계층 사이드바(배경화면/음악/동영상/하드웨어/얼굴 인식 + 일반 설정/정보), 폭 `900pt` 미만에서는 하단 탭 바로 전환됩니다.

| 라이브러리 | 슬라이드쇼 |
| --- | --- |
| ![라이브러리](assets/screenshot-library.png) | ![슬라이드쇼](assets/screenshot-slideshow.png) |

| 음악 | 동영상 |
| --- | --- |
| ![음악](assets/screenshot-music.png) | ![동영상](assets/screenshot-video.png) |

| 얼굴 인식 | 조명 & Aura Sync |
| --- | --- |
| ![얼굴 인식](assets/screenshot-sense.png) | ![조명](assets/screenshot-lighting.png) |

| 일반 설정 | 배경화면 설정 |
| --- | --- |
| ![일반 설정](assets/screenshot-settings.png) | ![배경화면 설정](assets/screenshot-settings-wallpaper.png) |

---

## 지원 플랫폼

| 플랫폼 | 상태 | 구현 |
| --- | --- | --- |
| Windows x64 | ✅ 검증 완료 | `SystemParametersInfoW` + 레지스트리; 호스트 창 + 자동 다운로드 `mpv` |
| macOS (Universal) | ✅ 소스 & CI | `osascript`; `kCGDesktopWindowLevel` + 시스템 `mpv` |
| Linux / Ubuntu (x64) | ✅ 소스 & CI | `gsettings` / `feh`; X11 창 + `mpv` (Wayland 미지원) |
| Android | ✅ 실기 검증 | `WallpaperManager` + `VideoWallpaperService` + `BootReceiver` |
| iOS / iPadOS | 🧩 미서명 IPA | `WallpaperStudio-unsigned.ipa` (사이드로드 서명 필요) |

> Windows 단일 exe는 mpv/WebView2/ONNX Runtime/DirectML/VC++ 런타임을 내장하지 않습니다. `THIRD-PARTY-NOTICES.md` 참고.

---

## 빌드

Rust **1.85+**(`edition = "2021"`) 필요.

```bash
cargo build --release                        # 전체 기능
cargo build --release --no-default-features  # 최소 빌드
```

Android: [MOBILE.md](MOBILE.md), iOS: [ios/README.md](ios/README.md) / [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md).

---

## 사전 빌드 / 크로스 플랫폼 아티팩트

[최신 Release](https://github.com/shuying-code/wallpaper-rs/releases/latest)에서 다운로드(Windows `.zip`/`.exe`/`setup.exe`/모델/DirectML, macOS `.tar.gz`/`.dmg`, Linux `.tar.gz`/`.deb`/`.AppImage`, Android `.apk`, iOS 미서명 IPA).

통합 워크플로: [`.github/workflows/release.yml`](.github/workflows/release.yml) (`Release Build`).

```bash
docker pull ghcr.io/shuying-code/wallpaper-rs:latest
docker run --rm ghcr.io/shuying-code/wallpaper-rs:latest --selftest
```

---

## 사용법

1. 기본 화면인 온라인 라이브러리에서 검색·다운로드·적용.
2. 로컬 라이브러리에서 폴더 선택 후 썸네일 클릭.
3. 슬라이드쇼에서 동영상 혼합 자동 전환. `←`/`→`, `Ctrl+Alt+W`, TV 종료 `Esc`/`Ctrl+Q`. 상세: [docs/用户操作手册.en.md](docs/用户操作手册.en.md).

---

## 설정

환경 변수: `WALLPAPER_MPV`, `WALLPAPER_MPV_LOG` / `WP_MPV_LOG`, `ORT_DYLIB_PATH`, `WALLPAPER_WEBVIEW_DATA_DIR`, `WALLPAPER_UI_STYLE`, `WALLPAPER_REPORT_TOKEN`, `WALLPAPER_REPORT_NO_SUBMIT`, `WALLPAPER_RS_AUTOSTART`, `WP_SHOT_*`, `WP_FACE_TEST_IMAGE`.

---

## 워크스페이스 및 데이터 디렉터리

| 플랫폼 | 설정 파일 |
| --- | --- |
| Windows | `%APPDATA%\wallpaper-rs\config.json` |
| macOS | `~/Library/Application Support/wallpaper-rs/config.json` |
| Linux | `$XDG_CONFIG_HOME/wallpaper-rs/config.json` |

Windows 런타임 경로: `%LOCALAPPDATA%\wallpaper-rs\mpv-runtime\<버전>`, `runtimes\onnxruntime-directml\1.22.0-dml1.15.4`, `webview2`, `%APPDATA%\wallpaper-rs\faces\`, `armoury\keyboard\*.json`, `live_posters\`, `lock_posters\`, `logs\report.log`.

---

## API 개요 (CLI 진단 & 데이터 소스)

CLI: `--selftest`, `--version`/`-V`, `--getwp`, `--managers`, `--apply <PATH>`, `--shots <DIR>`.
소스: Bing 4K, Netbian, MoeWalls, MotionBGs, Migu/QQMP3/Gequbao, 64ch TV 라이브(51 무료), Aura COM / Fan Xpert, ATK YOGO75 PRO HID, Dareu EM915 HID.

---

## 프로젝트 구조

```text
wallpaper-rs/
├─ Cargo.toml                     # 17-crate Workspace (default-members: crates/wallpaper-app)
├─ README.md                      # + 9개 언어 README
├─ crates/                        # wp-domain / wp-ui-kit / aurora-proto / aurora-client-core / wp-infra-platform / wp-engine-wallpaper / wp-engine-sense / wp-engine-peripherals / wp-engine-live / aurora-p2p / aurora-video / aurora-viewer / aurora-host / wp-engine-remote / wp-ui-pages / wallpaper-app / wallpaper-android
├─ ios/  packaging/  assets/  tests/  docs/
├─ Dockerfile  .github/workflows/release.yml
└─ CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md / MOBILE.md / LICENSE
```

---

## 검증

- `wallpaper-rs --selftest`로 설정 왕복 및 이미지 디코더 검증(종료 코드 `0`).
- Docker 이미지는 기본 `--selftest` 실행.
- `--shots ./shots`로 다중 해상도 UI 레이아웃 검증.

---

## FAQ

- **mpv / onnxruntime.dll이 없다면?** Windows에서 첫 사용 시 미러 속도 측정 후 자동 다운로드(GPU 실패 시 CPU 폴백).
- **카메라가 없으면 잠기나요?** 아니요, 감지가 전혀 동작하지 않습니다.
- **완전 종료 방법은?** 트레이 아이콘 우클릭 → 종료.

---

## 이슈 및 피드백

<https://github.com/shuying-code/wallpaper-rs/issues/new/choose> ([docs/FEEDBACK.md](docs/FEEDBACK.md) 참고).

---

## 업데이트 요약

- **17-Crate 병렬 Cargo Workspace** (7개 Aurora 원격 데스크톱 crate: `aurora-proto`, `aurora-p2p`, `aurora-client-core`, `aurora-video`, `aurora-viewer`, `aurora-host`, `wp-engine-remote` 통합 및 `sense` / `peripherals` / `live` / `remote` feature 분리).
- **통합 워크플로** [`.github/workflows/release.yml`](.github/workflows/release.yml) (`Release Build`) 및 `SHA256SUMS.txt`.
- **전체 Rust 소스 중국어 주석** 및 Aurora Glass v3 통합 워크벤치. 상세: [CHANGELOG.md](CHANGELOG.md).

---

## 문서

| 파일 | 설명 |
| --- | --- |
| [docs/用户操作手册.md](docs/用户操作手册.md) | 중국어 매뉴얼 |
| [docs/用户操作手册.en.md](docs/用户操作手册.en.md) | 영어 매뉴얼 |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | 피드백 가이드 |
| [docs/README.md](docs/README.md) | 문서 색인 |
| [MOBILE.md](MOBILE.md) | Android 빌드 |
| [ios/README.md](ios/README.md) | iOS 프로젝트 |
| [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) | Windows 사이드로드 |
| [CHANGELOG.md](CHANGELOG.md) | 변경 이력 |
| [CONTRIBUTING.md](CONTRIBUTING.md) | 기여 가이드 |
| [SECURITY.md](SECURITY.md) | 보안 정책 |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | 행동 강령 |

---

## 라이선스

[MIT](LICENSE) © shuying-code
