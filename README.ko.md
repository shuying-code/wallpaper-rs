<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="wallpaper-rs" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <h1>wallpaper-rs</h1>

  <p><b>크로스 플랫폼 데스크톱 배경화면 &amp; 멀티 도메인 워크벤치 · Rust + egui/eframe · Zero Electron</b><br />
  정적/동적 배경화면, 온라인 음악 라이브러리, 라이브 TV, 주변기기 조명 드라이버, 로컬 얼굴 인식을 하나의 네이티브 UI로 통합했습니다.</p>

  <p>🌐 <b>Language</b>: <a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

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
    <a href="#highlights"><b>핵심 장점</b></a> ·
    <a href="#preview"><b>미리보기</b></a> ·
    <a href="#architecture"><b>아키텍처</b></a> ·
    <a href="#quick-start"><b>빠른 시작</b></a> ·
    <a href="#features"><b>기능 상세</b></a> ·
    <a href="#config"><b>설정 및 경로</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#community"><b>피드백</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/wallpaper-rs/releases/latest">📥 최신 버전 다운로드</a> ·
    <a href="https://github.com/shuying-code/wallpaper-rs/issues/new/choose">🐛 Issue 제보</a> ·
    <a href="docs/用户操作手册.md">📖 사용자 매뉴얼</a> ·
    <a href="CHANGELOG.md">📜 변경 로그</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 목차</kbd></summary>
  <ul>
  <li><a href="#highlights">핵심 장점</a></li>
  <li><a href="#preview">미리보기</a></li>
  <li><a href="#architecture">아키텍처</a></li>
  <li><a href="#quick-start">빠른 시작</a></li>
  <li><a href="#features">기능 상세</a></li>
  <li><a href="#config">설정 및 경로</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#community">피드백</a></li>
  <li><a href="#contributors-trends">기여자 및 트렌드</a></li>
  </ul>
</details>

---

> [!TIP]
> **로컬 우선 · 계정 불필요 · 구독 없음 · 텔레메트리 제로**  
> 기본 화면은 '온라인 배경화면 라이브러리'입니다. 얼굴 특징 벡터와 썸네일은 로컬에만 저장되며, 카메라가 없을 때 유휴 잠금을 절대 활성화하지 않습니다. 오류 워치독에는 기본 전송 토큰이 포함되어 있지 않습니다. 라이브 TV는 공식 페이지를 불러오므로 공식 계정 로그인이 필요할 수 있습니다.

---

<a id="highlights"></a>

## ✨ 핵심 장점

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>🌌 Aurora Glass v3 인터페이스</h3>
      <p>다크 '딥스페이스 콕핏'과 라이트 '문미스트 글래스' 듀얼 테마, Win11 Mica 배경, 글래스 품질 조절 및 모션 감소 지원. 순수 Rust + <code>egui</code>로 렌더링되며 Electron을 전혀 사용하지 않습니다.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🖼️ 정적·동적 배경화면 풀스택 관리</h3>
      <p>Bing Daily 4K, Netbian, MoeWalls, MotionBGs 통합 검색 지원. 데스크톱 아이콘 레이어 아래 전용 호스트 + <code>mpv</code>로 라이브 배경화면을 루프 재생(Win / macOS / Linux-X11)하며 Android는 <code>VideoWallpaperService</code>를 사용합니다.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🎵 음악 · 비디오 · 51개 라이브 TV 채널</h3>
      <p>로컬 미디어와 Migu / Mitu / Gequbao 무료 온라인 음악(독립 <code>mpv</code> 인스턴스). Windows에서는 51개 무료 TV 채널을 숨김 WebView2 공식 인증 + 네이티브 <code>mpv</code> 재생 및 자동 폴백으로 제공합니다.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🎮 하드웨어 조명 &amp; 주변기기 직접 제어 (Windows)</h3>
      <p>ASUS Aura COM 조명 및 Fan Xpert(읽기 전용 + UAC 상승 버튼). 전용 HID로 <b>ATK YOGO75 PRO</b> 키보드(8개 탭 + 매크로 기록)와 <b>Dareu EM915</b> 마우스(6단계 DPI / 조명 / 폴링레이트 / 7키 매핑)를 직접 제어합니다.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🧠 로컬 듀얼 모델 얼굴 인식</h3>
      <p>내장 <b>YuNet</b> 감지기 + 온디맨드 <b>SFace 128차원</b> &amp; <b>ArcFace 512차원</b> 다중 프레임 융합. Windows에서는 ONNX Runtime DirectML GPU를 우선 사용하고, 실패 시 순수 Rust <code>tract-onnx</code> CPU로 자동 폴백합니다.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🧱 17-Crate 병렬 Workspace</h3>
      <p>기반/플랫폼/배경화면/인식/주변기기/라이브TV 및 7개의 Aurora 원격 데스크톱 Crate로 구성된 평탄 DAG. 선택형 <code>sense</code> / <code>peripherals</code> / <code>live</code> / <code>remote</code> feature로 증분 및 크로스 플랫폼 빌드 속도를 높입니다.</p>
    </td>
  </tr>
</table>

---

<a id="preview"></a>

## 🖼️ 화면 미리보기

<div align="center">
  <img src="assets/screenshot-online.png" width="100%" alt="온라인 배경화면 라이브러리 — Aurora Glass 기본 홈" />
  <br /><sub><b>온라인 배경화면 라이브러리(기본 홈)</b> · 정적/동적 다중 사이트 통합 검색, 미리보기 및 원클릭 적용</sub>
</div>

<br />

<table>
  <tr>
    <td width="50%" align="center">
      <img src="assets/screenshot-library.png" width="100%" alt="로컬 배경화면 라이브러리" />
      <br /><sub><b>로컬 배경화면 라이브러리</b> · 폴더별 앨범 그룹화 및 페이지 지연 로딩</sub>
    </td>
    <td width="50%" align="center">
      <img src="assets/screenshot-slideshow.png" width="100%" alt="슬라이드쇼 및 동적 배경화면" />
      <br /><sub><b>슬라이드쇼 · 동적 배경화면</b> · 영상 혼합 및 포스터 캐시로 깜빡임 방지</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="assets/screenshot-lighting.png" width="100%" alt="조명 및 Aura Sync" />
      <br /><sub><b>하드웨어 영역</b> · 조명 &amp; Aura Sync / 주변기기 제어</sub>
    </td>
    <td width="50%" align="center">
      <img src="assets/screenshot-sense.png" width="100%" alt="로컬 얼굴 스마트 센싱" />
      <br /><sub><b>스마트 센싱</b> · 듀얼 모델 로컬 얼굴 인식 및 잠금 정책</sub>
    </td>
  </tr>
</table>

<details>
<summary><b>📸 추가 스크린샷 펼치기 (음악 / 비디오 / 설정 / 모바일)</b></summary>

<br />

| 음악 플레이어 | 비디오 플레이어 |
| :---: | :---: |
| ![음악](assets/screenshot-music.png) | ![비디오](assets/screenshot-video.png) |

| 일반 설정 | 배경화면 설정 (전용 페이지) |
| :---: | :---: |
| ![일반 설정](assets/screenshot-settings.png) | ![배경화면 설정](assets/screenshot-settings-wallpaper.png) |

| 모바일 · 라이브러리 | 모바일 · 음악 | 모바일 · 설정 |
| :---: | :---: | :---: |
| ![모바일 라이브러리](assets/screenshot-mobile-library.png) | ![모바일 음악](assets/screenshot-mobile-music.png) | ![모바일 설정](assets/screenshot-mobile-settings.png) |

</details>

---

<a id="architecture"></a>

## 🏗️ 아키텍처 설계

**17-Crate 병렬 Workspace 계층 아키텍처**

```mermaid
flowchart TB
    subgraph L0["L0 기반 계층 (빠른 .rmeta 출력)"]
        DOM["wp-domain"]
        KIT["wp-ui-kit"]
        APROTO["aurora-proto"]
        ACCORE["aurora-client-core"]
        KIT --> DOM
    end

    subgraph L1["L1 플랫폼 어댑터 및 병렬 도메인 엔진"]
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

    subgraph L2["L2 페이지 및 멀티 플랫폼 진입점"]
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

### 기술 스택

| 계층 | 기술 / 설명 |
| --- | --- |
| GUI 프레임워크 | `eframe 0.29` / `egui 0.29` (`glow` + 내장 CJK 폰트, Aurora Glass v3 디자인 토큰) |
| 이미지 처리 | `image 0.25` (jpeg/png/webp/bmp/gif/tiff), `zune-jpeg`, `moxcms` (release에서 `opt-level = 3` 고정) |
| 추론 / 센싱 | 내장 YuNet + 온디맨드 SFace / ArcFace; Windows `ort 2.0.0-rc.10` (DirectML) 우선, 순수 Rust `tract-onnx 0.23` CPU 폴백 |
| 카메라 / 미디어 / TV | `nokhwa 0.10`, 외부 `mpv` (JSON IPC / `--wid`), Windows `wry 0.57.3` + `tao 0.37.3` (WebView2) |
| 네트워크 / 직렬화 | `ureq 2` (TLS + native-certs + cookies), `serde` / `serde_json`, `sha2 0.10`, `url 2`, `semver 1` |
| 시스템 통합 | `tray-icon 0.26`, `global-hotkey 0.6`, `rfd 0.14`, `windows 0.62` / `winreg 0.52`, `objc 0.2`, `gtk 0.18` |
| 모바일 | `winit 0.30` (`android-native-activity`), `jni 0.22`, `android_logger`, `ios/` (XcodeGen) |

<details>
<summary><b>🧩 17-Crate 분할 이유, 의존성 그래프 및 디렉터리 구조 펼치기</b></summary>

#### Crate 단위로 분할하는 이유 — Cargo Workspace 병렬화

Cargo의 병렬 컴파일 및 증분 캐시 단위는 `.rs` 파일이 아닌 **Crate**입니다. 평탄한 DAG 구조로 분리하면 가벼운 L0 Crate가 `.rmeta`를 출력하는 즉시 독립적인 하위 엔진들이 모든 CPU 코어에서 병렬로 컴파일됩니다. `default-members`, 선택형 feature, 계층형 프로필(`dev`, `release-fast`, `lto = "thin"`이 적용된 `release`)과 결합되어 일상적인 개발과 전체 빌드 모두 크게 빨라집니다.

```mermaid
flowchart BT
    subgraph L0["L0: 경량 기반 (1–2s .rmeta)"]
        wp_domain["wp-domain (도메인 모델)"]
        wp_ui_kit["wp-ui-kit (테마 위젯)"]
        aurora_proto["aurora-proto (프로토콜)"]
        aurora_client_core["aurora-client-core (클라이언트 코어)"]
    end

    subgraph L1["L1: 병렬 엔진 (무거운 의존성 격리)"]
        wp_infra_platform["wp-infra-platform (windows/gtk/objc)"]
        wp_engine_wallpaper["wp-engine-wallpaper (ureq/image)"]
        wp_engine_sense["wp-engine-sense (tract-onnx/ort/nokhwa)"]
        wp_engine_peripherals["wp-engine-peripherals (Aura/ATK/EM915)"]
        wp_engine_live["wp-engine-live (wry/tao WebView2)"]

        subgraph L1R["L1R: Aurora 원격 데스크톱 (feature: remote)"]
            aurora_p2p["aurora-p2p (quinn)"]
            aurora_video["aurora-video (wgpu/mozjpeg)"]
            aurora_viewer["aurora-viewer (뷰어)"]
            aurora_host["aurora-host (xcap/enigo)"]
            wp_engine_remote["wp-engine-remote (브리지)"]
        end
    end

    subgraph L2["L2: 순수 UI 페이지 & 타깃별 셸"]
        wp_ui_pages["wp-ui-pages (순수 egui 페이지)"]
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

| 계층 / Crate | 격리된 의존성 / 경계 | 빌드 및 유지보수 이점 |
| --- | --- | --- |
| **L0 기반**: `wp-domain`, `wp-ui-kit`, `aurora-proto`, `aurora-client-core` | 무거운 OS/네트워크 의존성 없음 | 1–2초 내 `.rmeta` 생성, 역방향 의존성 차단 |
| **L1 병렬**: `wp-infra-platform` | `windows` / `gtk` / `objc` / 트레이 / 핫키 / 전원·Mica | 플랫폼 조건 의존성을 단일 Crate에 격리 |
| `wp-engine-wallpaper` | `ureq` / `image` / 배경화면 호스트·앨범·썸네일 | 핵심 파이프라인 독립 증분 빌드 |
| `wp-engine-sense` | `tract-onnx` / `ort` DirectML / `nokhwa` | 가장 무거운 ML 의존성 격리 (`sense` feature) |
| `wp-engine-peripherals` | Aura COM / ATK & EM915 HID / 음악·비디오 | 병렬 컴파일 (`peripherals` feature) |
| `wp-engine-live` | `wry` / `tao` WebView2 | Windows 라이브 TV 전용 (`live` feature) |
| Aurora 스택: `aurora-p2p`, `aurora-video`, `aurora-viewer`, `aurora-host`, `wp-engine-remote` | `quinn` / `wgpu` / `mozjpeg` / `xcap` / `enigo` | 총 7개 원격 데스크톱 Crate (`remote` feature) |
| `wp-ui-pages` | `wp-domain`, `wp-ui-kit`, 선택형 `wp-engine-remote`, `eframe`/`egui` | 나머지 5개 백엔드 엔진과 완전 분리 |
| **타깃별 셸**: `wallpaper-app` | 데스크톱 순수 `bin` (`wallpaper-rs`) | `sense` / `peripherals` / `live` / `remote` 기본 활성 |
| `wallpaper-android` | 독립 `cdylib` (`libwallpaper_rs.so`) & JNI | `sense` / `peripherals` / `live` 활성 (`remote` 제외) |

#### 디렉터리 구조

```text
wallpaper-rs/
├─ Cargo.toml                     # Workspace 루트 (default-members: crates/wallpaper-app)
├─ Cargo.lock
├─ README.md                      # 중국어 간체 README (외 en / zh-TW / ja / ko / ru / es / fr / de / pt-BR)
├─ crates/
│  ├─ wp-domain/                  # L0: 설정·계약·도메인 모델·경로·진단
│  ├─ wp-ui-kit/                  # L0: 테마 토큰·Aurora Glass 위젯·스크린샷 도구
│  ├─ aurora-proto/               # L0: 원격 데스크톱 프로토콜
│  ├─ aurora-client-core/         # L0: 원격 데스크톱 클라이언트 코어
│  ├─ wp-infra-platform/          # L1: 자동 시작·권한 상승·핫키·전원·트레이·Mica
│  ├─ wp-engine-wallpaper/        # L1: 정적/동적 배경화면·앨범·스캔·썸네일·온라인 소스
│  ├─ wp-engine-sense/            # L1: 얼굴 인식 엔진 (feature: sense)
│  ├─ wp-engine-peripherals/      # L1: 주변기기 및 미디어 (feature: peripherals)
│  ├─ wp-engine-live/             # L1: 라이브 TV 엔진 (feature: live)
│  ├─ aurora-p2p/                 # L1: Aurora P2P 전송 (quinn)
│  ├─ aurora-video/               # L1: Aurora 비디오 코덱 (mozjpeg)
│  ├─ aurora-viewer/              # L1: Aurora 뷰어 (wgpu)
│  ├─ aurora-host/                # L1: Aurora 호스트 (xcap / enigo)
│  ├─ wp-engine-remote/           # L1: 원격 데스크톱 브리지 (feature: remote)
│  ├─ wp-ui-pages/                # L2: 순수 egui 페이지
│  ├─ wallpaper-app/              # L2: 데스크톱 진입점 & CLI 진단
│  └─ wallpaper-android/          # L2: Android 독립 cdylib & JNI (remote 제외)
├─ ios/                           # iOS XcodeGen 프로젝트 & Windows 사이드로딩 안내
├─ packaging/                     # OS별 패키징 스크립트
├─ assets/                        # 스크린샷 및 리소스
├─ tests/                         # 통합 테스트
├─ docs/                          # 사용자 매뉴얼(중/영)·피드백 가이드
├─ Dockerfile                     # 컨테이너 빌드 (기본 --selftest 실행)
├─ .github/workflows/release.yml  # 통합 릴리스 워크플로
└─ CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md / MOBILE.md / LICENSE
```

</details>

---

<a id="quick-start"></a>

## 🚀 빠른 시작

### 사전 빌드 다운로드 (권장)

[최신 Release](https://github.com/shuying-code/wallpaper-rs/releases/latest)에서 플랫폼에 맞는 파일을 받으세요:

| 플랫폼 | 포터블 | 설치 프로그램 / 추가 팩 |
| --- | --- | --- |
| Windows (x64) | [.zip](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-windows-x64.zip) · [단일 exe](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-windows-x64.exe) | [setup.exe](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-windows-x64-setup.exe) · [오프라인 얼굴 모델 팩](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-face-model-pack.zip) · [DirectML 런타임](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-directml-runtime.zip) |
| macOS (Universal, Intel+M) | [.tar.gz](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-macos-universal.tar.gz) | [.dmg](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-macos-universal.dmg) |
| Linux / Ubuntu (x64) | [.tar.gz](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-linux-x64.tar.gz) | [.deb](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-linux-x64.deb) · [.AppImage](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-linux-x64.AppImage) |
| Android | — | [.apk](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-android-universal.apk) (arm64 / armv7 / x86_64) |
| iOS | — | `WallpaperStudio-unsigned.ipa` (미서명, 자체 서명 사이드로딩 필요) |

### 소스 빌드 &amp; 컨테이너 자가 점검

Rust **1.85+**가 필요합니다. `default-members = ["crates/wallpaper-app"]`, 기본 feature는 `["sense", "peripherals", "live", "remote"]`입니다.

```bash
# 전체 기능 데스크톱 빌드 (출력: target/release/wallpaper-rs[.exe])
cargo build --release

# 경량 빌드 (얼굴 인식 / 주변기기 / 라이브 TV / 원격 데스크톱 제외)
cargo build --release --no-default-features

# Docker 이미지 (기본 --selftest 실행)
docker pull ghcr.io/shuying-code/wallpaper-rs:latest
docker run --rm ghcr.io/shuying-code/wallpaper-rs:latest --selftest
```

> Linux 필수 패키지: `libxkbcommon-dev libgtk-3-dev libgl1-mesa-dev libayatana-appindicator3-dev libx11-dev libxi-dev libxrandr-dev libxcursor-dev libxinerama-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev`.  
> 모바일 빌드는 [MOBILE.md](MOBILE.md), [ios/README.md](ios/README.md), [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md)를 참고하세요.

### 사용 시작하기

1. 기본으로 열리는 **온라인 배경화면 라이브러리**에서 정적/동적을 전환하고 한 번의 검색으로 전체 사이트를 조회할 수 있습니다.
2. **로컬 라이브러리**에서 폴더를 선택하면 하위 폴더별 앨범으로 정리되며, 썸네일을 클릭해 바로 적용할 수 있습니다.
3. **슬라이드쇼**에서 간격과 순서를 지정해 시작합니다(로컬 동영상 혼합 가능).
4. 단축키: <kbd>←</kbd> / <kbd>→</kbd> 이전/다음 전환, 전역 핫키 <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>W</kbd> 창 표시/숨김, 라이브 TV 종료 <kbd>Esc</kbd> 또는 <kbd>Ctrl</kbd>+<kbd>Q</kbd>.

---

<a id="platforms"></a>

## 💻 지원 플랫폼

| 플랫폼 | 상태 | 배경화면 적용 방식 |
| --- | --- | --- |
| Windows x64 | ✅ 빌드 검증 완료 | `SystemParametersInfoW` + `Control Panel\Desktop`; **라이브**: 아이콘 레이어 아래 호스트 + `mpv` 루프 (누락 시 자동 다운로드) |
| macOS (Intel / Apple Silicon) | ✅ 소스 및 CI 빌드 | `osascript` (System Events); **라이브**: `kCGDesktopWindowLevel` 테두리 없는 창 + `mpv` |
| Linux / Ubuntu (x64) | ✅ 소스 및 CI 빌드 | GNOME `gsettings` (`feh` 폴백); **라이브**: X11 `_NET_WM_WINDOW_TYPE_DESKTOP` + `mpv` (Wayland 미지원) |
| Android | ✅ 실기기 검증 완료 | 정적: `WallpaperManager`; 동적: `VideoWallpaperService` + OpenGL 비율 유지; `BootReceiver` 복원 |
| iOS / iPadOS | 🧩 미서명 IPA | CI에서 `WallpaperStudio-unsigned.ipa` 생성 (사이드로딩 필요); 사진 앱 내보내기 후 수동 설정 |

> [!NOTE]
> **Windows 호환성 및 단일 exe 안내**  
> x64 기반 **Windows 10** 이상이 필요합니다(1803+ 권장). 단일 `.exe`에는 mpv, WebView2 Runtime, ONNX Runtime, DirectML, VC++ 런타임이 포함되지 않으며, 누락된 mpv는 `%LOCALAPPDATA%\wallpaper-rs\mpv-runtime\<version>`에, DirectML은 온디맨드로 자동 다운로드됩니다(실패 시 CPU 폴백). 포터블 zip 및 설치 프로그램에는 `vcruntime140*.dll`이 포함됩니다.

- **통합 릴리스 워크플로**: [`.github/workflows/release.yml`](.github/workflows/release.yml) (`Release Build`)에서 전 플랫폼 패키지, GHCR 이미지 및 `SHA256SUMS.txt`를 생성합니다.

---

<a id="features"></a>

## 📖 기능 상세

<details>
<summary><b>5대 기능 도메인 상세 펼치기 (배경화면 / 음악 / 비디오 &amp; 라이브 TV / 주변기기 / 얼굴 인식)</b></summary>

- **Aurora Glass v3 UI**: 다크/라이트 듀얼 테마, 스킨, 글래스 품질, 모션 감소 및 Win11 Mica 배경을 *일반 설정 → 외관*에서 즉시 전환할 수 있습니다.
- **온라인 배경화면 라이브러리**: **Bing Daily 4K**(`bing.ioliu.cn`), **Netbian**(`pic.netbian.com`), **MoeWalls**(`moewalls.com`), **MotionBGs**(`motionbgs.com`)를 정적/동적으로 통합 검색하며, 즐겨찾기, 캐시 정리, MP4 다운로드 및 라이브 배경화면 적용을 지원합니다.
- **동적 배경화면**: 아이콘 레이어 아래 **mpv** 호스트를 생성해 원본 비율 그대로 루프 재생하며, 절전 복귀/해상도 변경 시 자동 복구됩니다. macOS / Linux는 `mpv`를 별도 설치하세요.
- **로컬 라이브러리 &amp; 5대 도메인**: 폴더별 접이식 앨범 및 **배경화면 / 음악 / 비디오 / 하드웨어 / 얼굴 인식** 독립 설정 구조를 제공합니다. 너비 `< 900pt`에서 모바일 레이아웃으로 자동 전환됩니다.
- **음악 플레이어 &amp; 음악관**: 로컬 음악(최대 4,000곡)과 **Migu / Mitu / Gequbao** 무료 온라인 음악관(VIP·미리듣기 자동 제외)을 지원합니다. 온라인 재생은 **독립된 mpv 인스턴스**를 사용합니다.
- **비디오 플레이어 &amp; 라이브 TV (Windows)**: 독립 전체 화면 창을 지원하는 로컬 비디오 플레이어. 라이브 TV는 51개 무료 채널을 숨김 WebView2 인증 + `mpv`로 재생하며, 마우스/키 입력 시 EPG·화질 패널을 띄우고 5초 후 자동 숨깁니다.
- **하드웨어 도메인 (Windows)**: ASUS Aura COM(`AsRogAuraService.ServiceMediator.1`)으로 장치별 독립 LED 제어(Group S0)를 지원합니다. Fan Xpert는 읽기 전용 + UAC 관리자 재시작 버튼을 제공합니다.
- **ATK 키보드 (Windows)**: **ATK YOGO75 PRO**(`373B:119B`)를 전용 HID로 직접 제어(8개 탭: 조명/키맵/고급키/도트 매트릭스/성능/`0x2D` 매크로/프로필/테스트). 쓰기 전 자동 백업합니다.
- **EM915 마우스 (Windows)**: **Dareu EM915**(`260D:1010`) 전용 HID 제어. 6단계 DPI(100–9800), 4종 조명, 125–1000Hz 폴링레이트, 7키 매핑, 6개 프로필 지원.
- **스마트 센싱 (로컬 얼굴 인식)**: 내장 **YuNet** + 온디맨드 **SFace 128차원** &amp; **ArcFace 512차원**. Windows는 **ONNX Runtime DirectML GPU** 우선, 순수 Rust `tract-onnx` CPU 폴백. **1280×720 MJPEG** 5각도 등록 데이터는 로컬 `%APPDATA%\wallpaper-rs\faces\gallery.json`에만 저장됩니다. **3–4초** 다중 프레임 융합(SFace 기본 **45%**, ArcFace **36%**, 5회 연속 실패 시 즉시 잠금). **카메라가 없을 때는 절대 실행되지 않으며 키보드/마우스 유휴 잠금으로도 전환되지 않습니다.**
- **기타 데스크톱 기능**: 48장/페이지 지연 로딩, 포스터 캐시 깜빡임 방지, `Fill / Fit / Stretch / Center / Tile`, 자동 시작, 트레이 상주, <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>W</kbd> 핫키, Bing 오늘의 배경, Windows 잠금 화면, 토큰 없는 문제 워치독.

</details>

---

<a id="config"></a>

## ⚙️ 설정 및 디렉터리

<details>
<summary><b>환경 변수, 데이터 디렉터리, CLI 진단 인자 펼치기</b></summary>

### 주요 환경 변수

| 변수 | 설명 |
| --- | --- |
| `WALLPAPER_MPV` | 사용자 지정 `mpv` 실행 파일 경로 |
| `WALLPAPER_MPV_LOG` / `WP_MPV_LOG` | `mpv` 디버그 로그 출력 경로 |
| `ORT_DYLIB_PATH` | 기존 `onnxruntime.dll` 경로 (DirectML GPU) |
| `WALLPAPER_WEBVIEW_DATA_DIR` | Windows 라이브 TV WebView2 데이터 경로 (RAM 디스크 가능) |
| `WALLPAPER_UI_STYLE` | UI 스킨 재정의 |
| `WALLPAPER_REPORT_TOKEN` | 명시 설정 시에만 워치독 자동 Issue 전송 허용 (기본 없음) |
| `WALLPAPER_REPORT_NO_SUBMIT` | 자동 전송 비활성화 |
| `WALLPAPER_RS_AUTOSTART` | 자동 시작 마커 |
| `WP_SHOT_DIR` / `WP_SHOT_SIZES` / `WP_SHOT_TABS` / `WP_SHOT_SCROLL_Y` / `WP_SHOT_SETTLE_FRAMES` | 다중 해상도 UI 스크린샷 파라미터 |
| `WP_FACE_TEST_IMAGE` | 얼굴 인식 테스트 이미지 경로 |

### 설정 및 데이터 경로

| 플랫폼 | 설정 파일 경로 |
| --- | --- |
| Windows | `%APPDATA%\wallpaper-rs\config.json` |
| macOS | `~/Library/Application Support/wallpaper-rs/config.json` |
| Linux | `$XDG_CONFIG_HOME/wallpaper-rs/config.json` (기본 `~/.config/wallpaper-rs/config.json`) |

추가 경로 (Windows):
- 온디맨드 `mpv`: `%LOCALAPPDATA%\wallpaper-rs\mpv-runtime\<version>`
- ONNX Runtime + DirectML: `%LOCALAPPDATA%\wallpaper-rs\runtimes\onnxruntime-directml\1.22.0-dml1.15.4`
- WebView2 캐시: `%LOCALAPPDATA%\wallpaper-rs\webview2`
- 얼굴 데이터: `%APPDATA%\wallpaper-rs\faces\gallery.json`, `faces/thumbs/` (선택: `faces/strangers/`)
- 키보드 백업: `%APPDATA%\wallpaper-rs\armoury\keyboard\*.json`
- 포스터 캐시: `%APPDATA%\wallpaper-rs\live_posters\`, `lock_posters\`
- 워치독 로그: `%APPDATA%\wallpaper-rs\logs\report.log`

### CLI 진단 옵션 (`crates/wallpaper-app/src/main.rs`)

| 옵션 | 설명 |
| --- | --- |
| `--selftest` | 설정 직렬화 및 이미지 디코더 자가 진단 |
| `--version` / `-V` | 버전 출력 |
| `--getwp` | 현재 시스템 배경화면 경로 출력 |
| `--managers` | 충돌하는 타사 배경화면 관리자 감지 |
| `--apply <PATH>` | 지정 이미지를 `Fill` 모드로 적용 후 확인 |
| `--shots <DIR>` | 모바일/태블릿/노트북/데스크톱 해상도별 UI 스크린샷 저장 |

### 검증

- `wallpaper-rs --selftest`에서 `[PASS] config serialize + roundtrip`, `[PASS] image decoder available` 및 종료 코드 `0` 확인.
- Docker 이미지는 기본으로 `--selftest` 실행.
- `cargo run --release -- --shots ./shots`로 반응형 레이아웃 확인.

</details>

---

<a id="faq"></a>

## ❓ 자주 묻는 질문

<details>
<summary><b>Windows 단일 exe에 <code>mpv</code>나 <code>onnxruntime.dll</code>이 없으면 어떻게 하나요?</b></summary>
수동 설치할 필요가 없습니다. 최초 실행 시 가장 빠른 미러에서 mpv를 자동 다운로드하고, GPU 얼굴 인식 활성화 시 ONNX Runtime + DirectML도 자동으로 받아옵니다(실패 시 순수 Rust CPU 폴백).
</details>

<details>
<summary><b>카메라가 없어도 얼굴 잠금이나 유휴 잠금이 작동하나요?</b></summary>
아니요. 카메라가 없으면 스마트 센싱이 완전히 비활성화되며 키보드/마우스 유휴 잠금으로도 전환되지 않습니다.
</details>

<details>
<summary><b>일부 라이브 TV 채널이 재생되지 않거나 로그인을 요구하는 이유는?</b></summary>
51개 무료 채널만 표시합니다. 숨김 WebView2로 공식 페이지를 인증하며 DRM이나 유료 멤버십을 우회하지 않습니다. 일부 화질은 공식 계정 로그인이 필요합니다.
</details>

<details>
<summary><b>트레이 최소화 대신 프로그램을 완전히 종료하려면?</b></summary>
창 닫기(`×`)는 기본적으로 트레이로 숨깁니다. 트레이 아이콘을 우클릭해 종료 메뉴를 선택하세요.
</details>

<details>
<summary><b>오류 보고 기능이 데이터를 몰래 업로드하거나 GitHub 토큰을 내장하나요?</b></summary>
아니요. 기본 토큰은 없습니다. 로컬 `report.log`에만 기록하고 확인용 GitHub Issue 페이지를 엽니다. `WALLPAPER_REPORT_TOKEN`을 명시 설정한 경우에만 자동 제출됩니다.
</details>

---

<a id="docs"></a>

## 📚 문서 및 업데이트 요약

- **17-Crate 병렬 Cargo Workspace**: 7개의 Aurora 원격 데스크톱 Crate를 선택형 `remote` feature로 통합(Android는 제외).
- **통합 릴리스 워크플로**: [`.github/workflows/release.yml`](.github/workflows/release.yml) (`Release Build`)에서 전 플랫폼 패키지 및 `SHA256SUMS.txt` 자동 생성.
- **소스 코드 상세 주석**: 워크스페이스 Rust 소스에 상세한 중국어 주석 제공.

<details>
<summary><b>전체 문서 목록 펼치기</b></summary>

| 파일 | 내용 |
| --- | --- |
| [docs/用户操作手册.md](docs/用户操作手册.md) | 중국어 사용자 매뉴얼 |
| [docs/用户操作手册.en.md](docs/用户操作手册.en.md) | 영어 사용자 매뉴얼 |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | 피드백 가이드 |
| [docs/README.md](docs/README.md) | 문서 인덱스 |
| [MOBILE.md](MOBILE.md) | Android / 모바일 빌드 안내 |
| [ios/README.md](ios/README.md) | iOS 프로젝트 설명 |
| [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) | Windows에서 iOS IPA 사이드로딩 안내 |
| [CHANGELOG.md](CHANGELOG.md) | 변경 로그 |
| [CONTRIBUTING.md](CONTRIBUTING.md) | 기여 가이드 |
| [SECURITY.md](SECURITY.md) | 보안 정책 |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | 행동 강령 |

</details>

---

<a id="community"></a>

## 🤝 기여 및 피드백

버그 제보나 기능 제안은 [피드백 가이드](docs/FEEDBACK.md)를 확인한 뒤 [GitHub Issues](https://github.com/shuying-code/wallpaper-rs/issues/new/choose)에 남겨주세요. 오류 로그는 `%APPDATA%\wallpaper-rs\logs\report.log`에 저장됩니다.

- 🐞 **버그 리포트** · 💡 **기능 제안** · ❓ **사용 질문** (보통 주 1회 집중 처리)
- 📜 [변경 로그](CHANGELOG.md) · 🤝 [기여 가이드](CONTRIBUTING.md) · 🔐 [보안 정책](SECURITY.md) · ⚖️ [행동 강령](CODE_OF_CONDUCT.md) · 📄 [MIT License](LICENSE)

---

<a id="contributors-trends"></a>

## 👥 기여자 및 트렌드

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
  <p>⭐ <b>wallpaper-rs</b>가 도움이 되었다면 Star로 오픈소스 개발을 응원해 주세요!</p>
  <p>
    <a href="https://github.com/shuying-code/wallpaper-rs/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/wallpaper-rs/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">더 많은 오픈소스 프로젝트 (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ 맨 위로</a>)</p>
