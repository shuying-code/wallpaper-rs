# wallpaper-rs

<p align="center">🌐 <b>Language</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

用 **Rust + egui/eframe** 编写的**跨平台桌面壁纸软件**（Windows / macOS / Linux），
一套界面即可完成 **固定壁纸**、**定时轮播**、**动态壁纸**（视频）与 **央视 / 卫视电视直播**。
默认进入 **「网上壁纸库」**；应用本身**无账号系统、无订阅、无遥测**。电视直播由官方页面提供，可能要求官方账号登录。

<p>
  <img alt="build" src="https://github.com/shuying-code/wallpaper-rs/actions/workflows/build.yml/badge.svg">
  <img alt="Rust" src="https://img.shields.io/badge/rust-1.85%2B-orange">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-2f6fed">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green">
  <img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/wallpaper-rs?color=blue">
  <img alt="Downloads" src="https://img.shields.io/github/downloads/shuying-code/wallpaper-rs/total?color=green">
</p>

<p align="center">
  <img src="assets/screenshot-online.png" width="100%" alt="网上壁纸库">
</p>

<p align="center">
  <img src="assets/screenshot-library.png" width="49%" alt="壁纸库">
  <img src="assets/screenshot-slideshow.png" width="49%" alt="轮播 · 动态壁纸">
</p>

---

## 下载

前往 [最新 Release](https://github.com/shuying-code/wallpaper-rs/releases/latest) 下载对应平台安装包：

> 每次推送 `main` 都会自动递增补丁版本并发布新 Release（例如 `v0.14.14` → `v0.14.15`），`latest` 下载链接随之更新。

| 平台 | 便携版 | 安装包 |
|---|---|---|
| Windows (x64) | [.zip](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-windows-x64.zip) · [单文件 exe](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-windows-x64.exe) | [安装器 setup.exe](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-windows-x64-setup.exe) |
| macOS (Universal, Intel+M 芯片) | [.tar.gz](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-macos-universal.tar.gz) | [.dmg](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-macos-universal.dmg) |
| Linux / Ubuntu (x64) | [.tar.gz](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-linux-x64.tar.gz) | [.deb](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-linux-x64.deb) · [.AppImage](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-linux-x64.AppImage) |
| Android | — | [.apk](https://github.com/shuying-code/wallpaper-rs/releases/latest/download/wallpaper-rs-android-universal.apk) |
| 全部版本 |  | [Releases 页面](https://github.com/shuying-code/wallpaper-rs/releases/latest) |

> **Windows 兼容性**：发行版为 x64，最低要求 **Windows 10**（建议 Windows 10 1803 及以上）。当前 Rust 工具链不再支持 Windows 7 / 8 / 8.1；mpv 按需下载后的自动解压还依赖 Windows 10 1803+ 自带的 `tar.exe`，更旧的系统需自行安装 mpv 并设置 `WALLPAPER_MPV`。老显卡没有 DirectX 12 时会自动回退 CPU 人脸推理；智能感知默认关闭，基础壁纸、轮播与本地视频播放不依赖独立显卡。

> Windows 的**单文件 exe**（`wallpaper-rs-windows-x64.exe`）**不内嵌 mpv、WebView2 Runtime、ONNX Runtime、DirectML 或 VC++ 运行库**。首次使用动态壁纸 / 视频 / 电视直播时，程序会**检测本机是否已有 mpv**，没有的话再从上游官方发行版**并发测速、选最快的镜像按需下载**便携版 mpv 到 `%LOCALAPPDATA%\wallpaper-rs\mpv-runtime\<版本>`；已有应用管理的缓存时后台检查并原子切换到新版本。人脸 GPU 加速会优先复用 exe 同目录、应用缓存或 `ORT_DYLIB_PATH` 指定的 `onnxruntime.dll`；缺失时从 Release 的多个 GitHub 加速渠道按需下载 ONNX Runtime + DirectML 到 `%LOCALAPPDATA%\wallpaper-rs\runtimes\onnxruntime-directml\1.22.0-dml1.15.4`，成功后清理旧版本；下载失败自动回退 CPU。mpv 为第三方 GPL 组件；电视直播还需要系统 WebView2 Runtime。VC++ 运行库由系统或已安装软件提供，便携包 / 安装器额外带 `vcruntime140*.dll`，GPU 运行库包同时带 ONNX Runtime 所需的 MSVC 运行库。见随包 `THIRD-PARTY-NOTICES.md`。

在应用内「关于」页也可直接点击下载。

> 移动端：**Android 已提供可安装 APK**（`wallpaper-rs-android-universal.apk`，含 arm64/armv7/x86_64），构建方式见 [MOBILE.md](MOBILE.md)。**iOS** 需 macOS + Xcode + 苹果签名，Windows 无法产出可安装包。

## 功能

- **Aurora Glass · 星雾玻璃科幻界面**：v3 视觉皮肤提供深色「深空驾驶舱」与浅色「月雾玻璃」
  两套主题。深色模式以近黑蓝底、青蓝 / 紫罗兰极光、细网格与星点构成环境背景，卡片与面板
  采用半透明玻璃、顶部高光、冷色描边与柔和边缘光；顶栏使用 `WALLPAPER //`、`SYS //` 等
  HUD 微标签，品牌标记带发光徽记，页面边界带驾驶舱角标。所有页面共享同一套主题令牌，
  可在「通用设置 → 外观」即时切换浅色 / 深色，并调节界面皮肤（星雾玻璃 / 经典）、
  玻璃质感（高 / 标准 / 关闭）、减少动效与 Windows 系统材质（Win11 22H2+ Mica，
  需重启生效，失败自动回退），不影响任何壁纸、音乐、视频、硬件或感知功能。
- **网上壁纸库（多站点在线汇总，默认首页）**：自动汇总四个真实壁纸站点，并分为**静态壁纸 / 动态壁纸两大类**——静态类聚合**微软必应每日壁纸 4K**（`bing.ioliu.cn`，每日更新，可下载 3840×2160 原图）与**彼岸图网**（`pic.netbian.com`，4K / 5K / 8K）；动态类聚合 **MoeWalls**（`moewalls.com`）与 **MotionBGs**（`motionbgs.com`）。界面不再显示「壁纸来源」，**关键词一次搜索当前大类全部站点**，分类与分页统一浏览。缩略图懒加载，点开大图预览后可**下载原图 / 设为桌面壁纸 / 设为锁屏**，原图下载完成后自动执行所选操作。动态壁纸除可下载封面静图外，还额外提供**「下载动态壁纸 MP4」**按钮（保存到 `图片/网上壁纸库/<站点>`）；还提供**「设为动态壁纸」**（Windows / macOS / Linux-X11 自建桌面宿主，Android 使用系统动态壁纸服务）。列表支持**收藏 / 仅看收藏**与「清理缩略图缓存」，预览里还提供「打开图片页面」「设为锁屏」「**轮播(原图)**」「上一张 / 下一张」。
- **动态壁纸（Windows / macOS / Linux-X11 / Android）**：在动态壁纸站（MoeWalls / MotionBGs）的预览里点「**设为动态壁纸**」。Windows / macOS / Linux-X11 会在桌面**图标层之下**自建宿主窗口（Windows `WorkerW` / `Progman`；macOS 桌面层 `NSWindow`；Linux X11 `_NET_WM_WINDOW_TYPE_DESKTOP`），用 **mpv** 循环播放 MP4（`--wid`），按原始宽高比完整显示、不裁剪边缘。Android 通过内置 `VideoWallpaperService` 循环播放，并经 OpenGL 等比适配完整画面；视频比例与屏幕不一致时会留黑边，而不是裁切或拉伸，首次设置需在系统预览页点「设为壁纸」确认。**笔记本合盖 / 系统休眠**：动态壁纸不会阻止系统息屏或休眠；唤醒、开盖或分辨率变化后会自动重建桌面宿主与 mpv，并重新应用当前壁纸，避免黑屏或卡帧。点「**停止动态壁纸**」或退出程序即恢复。**mpv 不随发行包分发**——Windows 会检测本机 mpv，缺失时从上游按需下载到 `%LOCALAPPDATA%\wallpaper-rs\mpv-runtime\<版本>`，已有缓存时自动检查更新；macOS / Linux 需本机已安装 mpv（`brew install mpv` / `apt install mpv`）。mpv 为第三方 GPL 组件，见随包 `THIRD-PARTY-NOTICES.md`。
- **本地壁纸库（按文件夹相册）**：从本地文件夹批量扫描**图片与视频**（可含子文件夹），自动按所在文件夹分组为相册；每个相册可单独**展开 / 折叠**，顶部提供「全部展开 / 全部折叠」，并支持按文件名搜索过滤。视频卡片提供「**设为动态壁纸** / 设为锁屏」，也可加入轮播。
- **五个一级菜单**：界面从单一壁纸工具升级为**壁纸 / 音乐 / 视频 / 硬件 / 人脸识别**并列的多域工作台，各带独立二级页；桌面端是左栏「一级菜单 + 二级页」双层导航，窄屏自动折成底部一级菜单栏。
- **音乐播放器**：选择本地音乐文件夹后后台枚举音频（mp3 / flac / wav / m4a / aac / ogg / opus / wma / aiff / ape / wv / mka，单次上限 4000 首），支持列表点播、上一首 / 下一首、进度拖动、音量与静音、循环；播放复用 mpv 的 JSON IPC，切换页面不打断播放，状态栏持续显示当前曲目。
- **音乐库 / 音乐馆（咪咕音乐 · 米兔音乐 · 歌曲宝）**：音乐分区新增与「音乐播放器」同级的「音乐库」页，聚合咪咕音乐官方在线乐库 `https://music.migu.cn/v5/#/musicLibrary`、免登录可在线收听的米兔音乐 `https://www.qqmp3.vip/` 与歌曲宝 `https://www.gequbao.com/` 三个免费渠道，所有歌曲合并成同一个列表，不按来源分栏。每首歌都带「全渠道搜歌」，可按歌名 / 歌手同时搜索所有渠道并直接播放其它可播放版本。页面为原生界面，只展示分类歌曲与可免费完整收听的曲目，自动过滤 Banner、专辑、电台、会员推广以及 VIP / 付费 / 试听曲目；每首歌都带封面，支持**卡片 / 列表**双视图，卡片按窗口宽度自适应 2–7 列。点击歌曲由音乐库专用的内置 mpv 播放器播放，不打开网页播放器，也不会进入本地「音乐播放器」的播放列表；当前歌曲下方显示「音乐来源：音乐馆 · 在线免费」。音乐库拥有独立的 mpv 实例、播放状态、音量与循环，本地播放器的播放 / 上一首 / 下一首不会控制音乐库，反之亦然。汽水音乐暂无免登录公开音频地址，`music.haom.ren`、`pjmp3.de`、`www.9ku.com` 当前不可访问，均未接入。
- **视频播放器**：独立的本地视频库（mp4 / webm / mkv / mov / m4v / avi / wmv / flv / ts / mpg / mpeg / ogv / 3gp），支持列表点播、进度 / 音量控制，以及**独立窗口全屏播放**。
- **电视直播（Windows）**：视频分区新增「电视直播」二级页，内置 64 路频道目录并只展示 51 路免费频道，可按全部 / 央视 / 卫视筛选和搜索。隐藏 WebView2 加载央视频官方页面完成鉴权，可原生解码的清晰流交给独立 mpv 窗口；加密、非 HTTPS 或 mpv 不可用时自动回退官方播放器。播放时移动鼠标或按任意键会在画面左侧呼出**悬浮控制面板**：左栏直接切台，右栏显示该频道的**今日节目单**并高亮当前节目，也可按官方返回的档位切换清晰度、切换全屏 / 窗口或退出；鼠标与键盘静止约 5 秒后面板自动收起，再次移动鼠标或按键即可重新呼出。切台时先显示全屏「正在切换频道」提示页，等新频道画面就绪后再撤下，不暴露旧频道原始画面。按 `Esc` 或 `Ctrl+Q` 直接结束直播。关闭播放器窗口同样结束直播；不提供内容源、不绕过会员 / DRM，需联网并可能要求官方登录。Windows 需要 Microsoft Edge WebView2 Runtime（Windows 11 通常已内置）。WebView2 数据默认写入 `%LOCALAPPDATA%\wallpaper-rs\webview2`，不会在 exe 旁生成 `<exe>.WebView2`；可用 `WALLPAPER_WEBVIEW_DATA_DIR` 指向内存盘。WebView2 本身不支持纯内存 profile，内存盘重启后需重新登录官方账号。
- **硬件域（Windows）**：通过华硕官方 Aura COM 服务（`AsRogAuraService.ServiceMediator.1`）读取灯效设备、灯珠数量与可用模式，可分区开关、调色 / 亮度 / 速度并下发灯效；「控制面板 / 设备清单 / 键盘 / 鼠标 / 灯效 & Aura Sync / 散热 Fan Xpert」六页分别展示整机状态、风扇通道与温度曲线。设备清单、设备详情卡与灯效页还为每台 Aura 设备提供**独立灯光开关**：关闭时只把该设备在 Group S0 的 LED 软件熄灭，其他设备保持当前效果；没有独立 LED 节点的设备明确标为「不可独立控制」。Fan Xpert 本版**只读**（标定表与曲线可看可编辑并保存到本地，但普通权限无法下发），因为 `AsusFanControlService` 对普通会话返回 `E_ACCESSDENIED`，程序不会假装已经写入。**硬件设置 / Fan Xpert 可直接发起系统 UAC 管理员授权并以管理员模式重启**，用于访问仅限 Administrators 的硬件通道；非 Windows 或未安装 Aura 服务时页面显示明确的空状态说明，不会阻塞界面。
- **ATK 键盘（Windows）**：「硬件 › 键盘」通过 ATK Evision V2 私有 HID 协议读取并控制 **ATK YOGO75 PRO**（VID `373B` / PID `119B`），不需要 ATK HUB 常驻。页面按真实 75% 配列绘制键盘，内置灯效 / 改键 / 高级键 / 点阵屏 / 性能 / 宏 / 配置 / 键盘测试八个页签：灯效支持 21 种模式与亮度 / 速度 / 颜色 / 全彩；改键支持基础层与 Fn 层并可将 M1–M16 宏绑到任意键；高级键支持连发（间隔 / 次数）与组合键（Ctrl / Shift / Alt / Win + 基础键）；点阵屏支持模式、亮度、速度、颜色和全灭；性能页支持 Win 锁 / WASD 互换 / Win-Mac / 六键无冲 / 低延迟 / 睡眠时间；宏最多 16 个槽位，按 ATK HUB v3 的 `0x2D` 数据包真实写入键盘。所有写入都必须点击「应用到键盘 / 下发当前键位 / 下发宏到键盘」，写入前自动把原矩阵或本地宏定义备份到 `%APPDATA%\wallpaper-rs\armoury\keyboard\*.json`。Evision V2 高级键只支持连发与组合键，不伪造 TGL / MT / SOCD / DKS；自定义点阵图像 / 动画、自定义灯效（253）、音乐律动（254）与固件升级明确引导至 ATK HUB v3；不调用复位、Bootloader 或工厂重置命令。
- **EM915 鼠标（Windows）**：「硬件 › 鼠标」通过达尔优私有 HID 协议（VID `260D` / PID `1010`，UsagePage `FF00` / Interface `MI_02`）读取并控制 **达尔优 EM915**，官方驱动无需常驻。设备中心显示 HID 版本、VID / PID、当前配置、回报率与最近采样时间，并提供鼠标外观与 7 键位置示意。内部页签：**DPI** 支持 6 个档位（100–9800 DPI，按官方分段编码）各自启用 / 颜色与 DPI+ / DPI- 循环；**灯效**支持常亮 / 呼吸 / 霓虹 / 指动四种模式与亮度 / 速度滑杆，常亮亮度拉到 0% 会按官方协议关闭灯光；**性能**支持 125 / 250 / 500 / 1000Hz 回报率、X / Y 灵敏度与 Windows 指针速度 / 双击速度 / 滚轮行数；**按键**支持前 7 个按键的真实功能映射，可选鼠标动作、DPI、多媒体、快捷键、Windows、火力键等官方动作或键盘单键，写入时完整回写 16 项矩阵并保留滚轮上下等固定项；**配置**支持 6 个设备内置配置切换与本机配置保存 / 应用 / 删除。所有 HID 读写都在后台线程执行，页面只在点击「应用…」后下发，并显示「本地待下发 / 与设备一致」状态。宏 / 压枪管理与固件升级、恢复出厂明确引导至官方驱动，不调用未验证的 `0x13` 宏写入或复位 / 刷机命令。
- **智能感知（本地人脸识别）**：通过系统摄像头（Windows Media Foundation）做在场检测，内嵌 **YuNet** 检测模型；**SFace 128 维**（约 36.9 MB）与 **ArcFace 512 维**（约 249 MB，Apache-2.0）两套特征模型同时参与识别，无需切换，录入一次即可同时生成两套特征。已录入人脸或首次录入时，软件会在后台自动下载缺失的模型与推理运行库，失败每 **10 分钟**自动重试，也可在「识别设置 → 双模型识别」手动下载或离线导入。日常陌生人巡检只跑轻量 SFace，定时验证与解锁仍同时使用两套模型。模型下载会从**多个国内可用镜像 / GitHub 加速渠道中并发测速、自动选最快地址**，失败顺序回退，并做大小与 SHA-256 校验。**Windows 有可用 GPU 时优先使用 ONNX Runtime DirectML**，同一后端兼容 NVIDIA / AMD / Intel 的 DirectX 12 显卡；GPU 运行库会先查找 exe 同目录、应用缓存或 `ORT_DYLIB_PATH` 指定的 `onnxruntime.dll`，缺失时再从多个 GitHub 加速渠道后台下载 ONNX Runtime + DirectML，缓存到 `%LOCALAPPDATA%\wallpaper-rs\runtimes\onnxruntime-directml\1.22.0-dml1.15.4`，成功后清理旧版本；DirectML 初始化、建会话或推理失败时自动回退纯 Rust `tract-onnx` CPU，其他平台也使用 tract CPU，不依赖 OpenCV，也不需要用户单独安装 CUDA / ROCm / OpenVINO。识别设置与实时感知页会显示双模型状态和当前实际后端。运行时优先申请 **1280×720 MJPEG** 采集，失败自动降级到 960×540 / 640×480，提高人脸裁剪的真实像素量。可在「锁屏策略 → 授权人脸」中录入姓名，摄像头画面内会直接显示当前步骤和动作提示，按提示依次完成正面、左侧、右侧、抬头、低头 **5 个角度**；每个角度只采样一帧，并同时生成 128 / 512 特征，同时检查尺寸、清晰度和姿态。特征与对齐缩略图只保存在本机 `%APPDATA%\wallpaper-rs\faces\gallery.json` 与 `faces/thumbs/`，不上传云端。**解锁状态下约每秒巡检画面中的多张人脸**，若画面中没有已录入本人，未授权人脸确认后 2–3 秒内锁定；定时身份验证默认 **3 分钟**（可调 1/3/5/10 分钟），手动解锁后重新计时。验证不再取单张最高分，而是对最近 **3–4 秒**的多帧相似度做稳健融合，至少两帧命中同一姓名且融合分数过阈值才授权；融合按人脸尺寸、检测分和清晰度降权模糊帧，且至少一帧质量达标才允许授权。两套模型使用各自分数分布分别判定，任意一套稳定命中已录入本人即可解锁；单帧高分只显示提示，不会触发解锁或验证通过。SFace 默认 **45%**（推荐 40%–50%，可调 30%–80%），ArcFace 默认 **36%**（可调 20%–65%）；解锁期间连续验证失败达到设定次数（默认 **5 次**，可调 3/5/10/20 次）会立即锁屏，验证成功或手动解锁后重新计数。人脸消失达到设定秒数后自动锁屏；人回来后识别到已录入本人即自动解除**应用内全屏锁屏**，画面中有其他未授权人脸也不会阻止本人解锁。锁屏方式可选「应用锁屏（可自动解锁）」或「系统锁屏 / Win+L」：应用锁屏会主动跳过息屏和 Win+L，避免解锁黑屏或进入 Windows 验证界面；系统锁屏进入安全桌面，第三方程序不能注入凭据，只能点亮屏幕、不模拟输入，仍需 Windows 认证。**没有摄像头时完全不进行智能感知，也不会改用键鼠空闲检测锁屏**。识别设置与实时感知页可打开系统摄像头隐私授权页。可选陌生人快照（默认关）保存在 `faces/strangers/`。实时感知 / 锁屏策略 / 识别设置页均提供**智能感知总开关**：关闭会立即停止摄像头采集、取消模型与运行库下载、还原被虚化的壁纸并停止一切自动锁屏判定。
- **侧栏显隐**：点击标题栏左上角 `☰` 可一键隐藏 / 显示左侧导航栏，专注看图；状态自动记忆。
- **权限请求与授权引导**：扫描遇到无读取权限的目录时不再静默忽略，而是显示提示条，可「请求权限 / 重试」（macOS 触发系统隐私授权）、「打开文件夹位置 / 打开授权设置」跳到系统授权页面或资源管理器，由操作人确认授权。
- **固定壁纸**：点击缩略图或「设为壁纸」，立即应用到桌面。
- **轮播模式**：按设定间隔自动更换，支持顺序 / 随机播放，进度条显示距下次更换的剩余时间。**打开软件时若为轮播模式会自动开始轮播**，并在**打开瞬间先换一张**，之后按间隔逐张更换。
- **动态壁纸参与轮播**：轮播清单可混入**视频（动态壁纸）**；轮到视频时自动交给 mpv 在桌面**图标层之下**循环播放，切走即恢复。
- **进入动态壁纸不闪固定壁纸**：切到视频前先用 mpv 截取**首帧海报**铺在桌面（缓存于 `<配置目录>/live_posters/`），mpv 出画前后显示的是同一帧，切换无缝、不闪。
- **轮播清单（可增删）**：可在「本地壁纸库」卡片和「每日壁纸」上把图片「加入轮播 / 移出轮播」，自由组合本地图片与在线每日壁纸；「轮播」页展示当前清单缩略图，可随时「移除 / 设为当前」，也可一键恢复为「全部壁纸库」。
- **显示方式**：填充 / 适应 / 拉伸 / 居中 / 平铺（Windows 写注册表，Linux 通过 GNOME `picture-options`）。
- **主题**：浅色 / 深色一键切换，样式即时生效。
- **配置持久化**：文件夹、模式、间隔、显示方式、主题、上次壁纸等自动保存到本地配置文件。
- **开机自启**：一键开关，Windows 写 `Run` 注册表（移动 exe 后会自动修复路径）、macOS 写 `LaunchAgent`、Linux 写 autostart `.desktop`、Android 使用 `BootReceiver`。Android 10+ 若系统拒绝后台打开界面，会保留一条可点击的启动通知；部分厂商还需在电池/自启动设置中放行本应用。
- **全盘扫描**：后台扫描全部磁盘的图片并载入壁纸库（跳过系统目录、限量收集）。
- **关闭到系统托盘（图标常显）**：点击右上角「×」不退出，而是隐藏到系统托盘（Windows 右下角通知区域 / macOS 菜单栏 / Linux 状态区），任务栏图标消失、程序与轮播继续在后台运行。程序会在 Windows 上尽量把自身托盘图标固定为「始终显示」（写入 `NotifyIconSettings` 的 `IsPromoted`），避免被 Win11 收进「显示隐藏的图标」；设置页也提供「打开托盘设置」一键手动固定。单击托盘图标即可唤回并居中显示；右键菜单「退出 wallpaper-rs」为真正的退出——不仅结束后台进程，还会一并结束本机所有其它 wallpaper-rs 实例。
- **全局快捷键**：`Ctrl+Alt+W` 一键显示 / 隐藏窗口（被占用时自动回退到 `Ctrl+Alt+Shift+W` / `Ctrl+Alt+F9`）。
- **显示适配**：检测显示器数量与主屏分辨率，高 DPI 自动适配，壁纸应用到所有显示器。
- **全新界面 + 响应式适配**：重新设计的「冷调中性 + 靛蓝强调」UI；窗口变窄自动切换底部标签栏的紧凑布局，兼容手机 / 平板 / 桌面（iOS / Android 界面自适应）。
- **大图库分页懒加载**：单个相册图片很多时先按页渲染（每页 48 张）+「加载更多」，配合缩略图按需解码，几千张也不卡顿、不爆显存。
- **多尺寸适配截图（`--shots`）**：一条命令自动把界面在**手机 / 平板 / 笔记本 / 桌面**多种尺寸下**逐页**（壁纸库 / 网上壁纸库 / 轮播 / 通用设置 / 关于，以及 5 个分区设置页）截图，便于核对响应式效果。
- **在线每日壁纸**：联网获取 Bing 每日壁纸（`cn.bing.com`，国内可直接访问），支持「了解有关此图片信息」、点赞 / 踩、上一张 / 下一张、设为桌面 / 锁屏，以及每日自动更换。
- **锁屏壁纸**：把当前壁纸同步设为系统锁屏（Windows 写 `PersonalizationCSP`，点击时自动弹出 UAC 管理员授权、同意后即完成，无需手动以管理员身份运行；Ubuntu/GNOME `gsettings` 锁屏 `picture-uri`；macOS 锁屏跟随系统壁纸）。**动态壁纸锁屏（Windows）**：Windows 锁屏只接受静态图片，本地视频卡片「**设为锁屏**」/ 网上壁纸库「**设为锁屏(动态)**」会先用 mpv 从视频中截取一帧作为海报图（缓存于 `%APPDATA%\wallpaper-rs\lock_posters\`），再按静态壁纸设置锁屏。
- **跨平台全局快捷键**：Windows `RegisterHotKey`，macOS / Linux(X11) 使用 `global-hotkey`，一键显示 / 隐藏。
- **键盘快捷键**：`←` 上一张，`→` 下一张。
- **问题看门狗 + 自动上报**：内置监控线程在后台盯着「未响应 / 崩溃 / 功能异常」（**不含**网络错误），
  现场自动写入本地日志 `%APPDATA%\wallpaper-rs\logs\report.log`，并在 GitHub Issues 打开
  **已预填标题与正文的新建页面**——程序**默认不内置任何 Token 或凭据**。如确实需要静默提交，
  可显式设置 `WALLPAPER_REPORT_TOKEN`；未设置时不会绕过用户确认直接建 issue。可随时开关，也可一键手动上报。
- **轻量原生界面**：主界面由 Rust + egui 绘制，内嵌中文字体，无缺字方框。电视直播在 Windows 上按需使用系统 WebView2 Runtime 与 mpv；不使用 Electron，也不会为其它分区启动浏览器内核。

## 目录结构（DDD 四层架构）

```text
src/
├── interfaces/       # 接口层：egui 界面与页面 (ui/)、Android 入口与 JNI 桥接 (android.rs / android_jni.rs)
├── application/      # 应用层：主应用状态 (application.rs)、单实例协调 (instances.rs) 与业务服务编排 (service/)
├── domain/           # 领域层：直播模型/错误、感知模型/统计与壁纸相册 (live/ / sense/ / wallpaper/)
├── infrastructure/   # 基础设施层：配置 (config/)、OS 平台适配 (platform/)、在线壁纸源 (provider/) 与工具 (util/)
├── lib.rs            # 库导出入口（桌面端与 Android cdylib 共用）
└── main.rs           # 桌面程序入口
```

## 图形界面（GUI）

界面采用 v3 视觉语言「Aurora Glass · 星雾玻璃」：深色「深空驾驶舱」与浅色「月雾玻璃」双主题，半透明玻璃面板、极光环境光、冷色描边、顶部高光与低饱和 HUD 细节统一由 `theme.rs` / `ui_kit.rs` 驱动，彩色只留给状态（薄荷绿 = 在场 / 成功，琥珀 = 陌生人 / 警告，朱红 = 危险 / 失败）。桌面端为左侧**双层悬浮导航**——一级菜单（**壁纸 / 音乐 / 视频 / 硬件 / 人脸识别**）+ 该菜单下的二级页（壁纸：网上壁纸库 / 本地壁纸库 / 轮播 / 每日壁纸 / 壁纸设置；音乐：音乐播放器 / 音乐库 / 音乐设置；视频：视频播放器 / 电视直播 / 视频设置；硬件：控制面板 / 设备清单 / 键盘 / 鼠标 / 灯效 & Aura Sync / 散热 Fan Xpert / 硬件设置；人脸识别：实时感知 / 锁屏策略 / 识别设置），底部固定「通用设置 / 关于」工具页。**每个一级菜单的设置彼此独立**，只显示该分区相关项（音乐与视频的音量 / 循环也是分开存的两套值）；「通用设置」保留主题、界面皮肤、玻璃质感、减少动效、Windows 系统材质、开机自启、托盘快捷键、问题上报与配置文件。**默认进入「网上壁纸库」**，可用标题栏 `☰` 隐藏侧栏；壁纸库按文件夹相册分组并可展开 / 折叠，底部状态栏显示载入数量、当前曲目与操作结果。

**响应式 / 移动端**：窗口变窄（手机 / 平板，宽度 < 900pt）时自动切换为紧凑单栏布局——左侧导航收起为底部标签栏（**壁纸 / 音乐 / 视频 / 硬件 / 人脸识别** 五个一级菜单 + 最右「通用设置」），进入一级菜单后再用顶部标签切换二级页；页签一行放不下时自动换行，不依赖横向滑动；按钮换行、搜索与计数分行、卡片按 2–3 列自适应、触控目标加大，主题切换移到标题栏。

| 壁纸库 | 轮播 |
|---|---|
| ![壁纸库](assets/screenshot-library.png) | ![轮播](assets/screenshot-slideshow.png) |

| 音乐播放器 | 视频播放器 |
|---|---|
| ![音乐](assets/screenshot-music.png) | ![视频](assets/screenshot-video.png) |

| 智能感知 | 灯效 & Aura Sync |
|---|---|
| ![智能感知](assets/screenshot-sense.png) | ![灯效](assets/screenshot-lighting.png) |

| 通用设置 | 关于 |
|---|---|
| ![设置](assets/screenshot-settings.png) | 入口在侧栏底部「关于」，展示版本、平台能力与反馈渠道 |

| 壁纸设置（每个一级菜单各有独立设置页） |
|---|
| ![壁纸设置](assets/screenshot-settings-wallpaper.png) |

移动端紧凑布局（底部一级菜单栏）：

| 图库 | 音乐 |
|---|---|
| ![移动图库](assets/screenshot-mobile-library.png) | ![移动音乐](assets/screenshot-mobile-music.png) |

## 支持的平台

| 平台 | 状态 | 设置壁纸的实现 |
|---|---|---|
| Windows x64 | ✅ 已构建验证 | `SystemParametersInfoW` + 注册表 `Control Panel\Desktop`；**动态壁纸**：桌面图标层之下自建宿主窗口 + `mpv` 循环播放 MP4（mpv 缺失时按需下载） |
| macOS | ✅ 源码支持 | `osascript` 调用 System Events 设置桌面图片；**动态壁纸**：桌面层（`kCGDesktopWindowLevel`）无边框窗口 + `mpv` |
| Linux / Ubuntu | ✅ 源码支持 | GNOME/Ubuntu `gsettings`（含 `picture-options`），或回退到 `feh`；**动态壁纸**：X11 `_NET_WM_WINDOW_TYPE_DESKTOP` 窗口 + `mpv`（Wayland 会话暂不支持） |
| Android | ✅ 已真机验证 | 静态壁纸经 `WallpaperManager` 设置；动态壁纸由 `VideoWallpaperService` + OpenGL 等比完整显示；开机自启由 `BootReceiver` 恢复，系统限制后台启动时保留可点击通知 |
| iOS / iPadOS | 🧩 界面适配（仅浏览） | 系统不允许 App 直接改壁纸，需「导出到相册」后手动设为墙纸；界面已做触控 / 窄屏适配 |

桌面三平台共用同一套源码；移动端复用同一套 egui 界面并提供各平台能力说明。配置文件写入各平台的标准目录（见下）。

> 说明：系统托盘在 Windows / macOS / Linux 桌面环境（AppIndicator）下可用。全局快捷键在 Linux 上依赖 X11；Wayland 会话下系统不允许应用抢占全局热键，此时仍可通过托盘图标唤回窗口。macOS / Linux 的锁屏：Ubuntu 用 `gsettings` 设置，macOS 锁屏壁纸跟随系统。

## 配置文件位置

| 平台 | 路径 |
|---|---|
| Windows | `%APPDATA%\wallpaper-rs\config.json` |
| macOS | `~/Library/Application Support/wallpaper-rs/config.json` |
| Linux | `$XDG_CONFIG_HOME/wallpaper-rs/config.json`（默认 `~/.config/wallpaper-rs/config.json`） |

## 构建

需要 Rust 1.85+（推荐 stable；Windows 电视直播依赖的 `wry` / `tao` 要求 1.85+）。

```bash
cargo build --release
```

产物：`target/release/wallpaper-rs`（Windows 为 `wallpaper-rs.exe`）。

### 运行

```bash
cargo run --release
```

### 自检

```bash
cargo run -- --selftest      # 配置序列化 + 图片解码器检查
cargo run -- --version       # 打印版本
```

### 多尺寸适配截图

```bash
cargo run --release -- --shots ./shots
# 自动在 手机(390×844) / 平板(834×1112) / 笔记本(1366×768、1536×864) / 桌面(1440×900)
# 下逐页（壁纸库 / 网上壁纸库 / 轮播 / 音乐 / 视频 / 电视直播 / 通用设置 / 关于 + 设置页）截图
```

## 使用速览

1. 打开程序默认进入「**网上壁纸库**」，可在「静态壁纸 / 动态壁纸」两大类间切换；每类自动汇总对应站点，可直接搜索、按分类浏览、翻页，点开大图设为桌面 / 锁屏 / 下载原图，动态类还能下载 MP4 或**设为动态壁纸**。
2. 想看本地图：进入「**本地壁纸库**」，点击「选择文件夹…」选中目录；点击任意缩略图即可设为固定壁纸（视频则设为动态壁纸）。
3. 进入「**轮播**」选择间隔与顺序后点「开始」（轮播模式打开软件会自动开始）；在「壁纸 › 壁纸设置」里切换显示方式，在「通用设置」里切换主题，配置会自动保存。

> 详细图文步骤见 [docs/用户操作手册.md](docs/用户操作手册.md)；完整文档索引、使用反馈与协作说明见 [docs/README.md](docs/README.md)、[docs/FEEDBACK.md](docs/FEEDBACK.md)。

## 问题反馈（Issues）

遇到问题或有建议？欢迎通过 GitHub Issues 反馈：<https://github.com/shuying-code/wallpaper-rs/issues/new/choose>。提交前请先阅读 **[使用反馈指南](docs/FEEDBACK.md)**。

程序也内置了「**问题看门狗**」：卡死 / 崩溃 / 功能异常会自动上报到 Issues（网络类错误会自动过滤），
并写入本地日志 `%APPDATA%\wallpaper-rs\logs\report.log`。程序**默认不内置上报 Token**，而是打开预填好的
新建 issue 页面，由用户确认后提交；只有显式设置 `WALLPAPER_REPORT_TOKEN` 才会调用 GitHub API 静默提交。
可在「**通用设置 → 问题上报**」开关或手动反馈。

- **🐞 Bug / 问题反馈**：可复现的功能异常、崩溃、报错
- **💡 功能建议**：新功能或改进
- **❓ 使用咨询 / 反馈**：用法、配置与一般性反馈

> 维护者通常**每周集中处理一次** issue。反馈越具体（版本、系统、复现步骤、报错、最小样例），反馈越有帮助，修复越快。

## 目录结构

```
wallpaper-rs/
├─ src/
│  ├─ main.rs        # 桌面端入口、--selftest、命令行诊断参数
│  ├─ lib.rs         # 库根模块（按 Java 分层包规范组织）
│  ├─ app/           # 应用层：主窗口外壳（application）、单实例协调（instances）、Android 入口（android）
│  ├─ config/        # 配置层：持久化配置与目录（settings）、公共 GitHub 镜像源（mirrors）
│  ├─ service/       # 业务服务层（按领域分包）
│  │  ├─ wallpaper/  # 壁纸域：设置引擎（engine）、动态壁纸（livewall）、相册（albums）、扫描（diskscan）、缩略图（thumbs）
│  │  ├─ media/      # 媒体域：媒体库扫描与 mpv 控制（player）、在线音乐库聚合（musiclib）
│  │  ├─ live/       # 直播域：频道目录、WebView2 鉴权宿主、mpv / 官方播放器回退
│  │  ├─ sense/      # 感知域：人脸识别、摄像头采集、多脸巡检、模型下载、离开虚化与统计
│  │  ├─ hardware/   # 硬件域：Aura 灯效（官方 COM）、Fan Xpert（只读 XML）、键鼠与设备清单
│  │  └─ report.rs   # 问题看门狗：卡死 / 崩溃 / 异常自动上报到 GitHub Issues
│  ├─ provider/      # 外部数据源层：websrc / bing / netbian / moewalls / motionbgs / online
│  ├─ platform/      # 平台基础设施层：capability / autostart / elevate / hotkey / permissions / power / tray / window_material / winhide / android_jni
│  ├─ ui/            # 视图界面层：主题（theme）、共享控件库（kit）、适配截图（shot）、页面层（pages/）
│  └─ util/          # 公共工具层：安全打开外链（url_open）
├─ tests/            # 集成测试
├─ packaging/        # Windows / macOS / Linux 打包脚本与资源
├─ docs/             # 用户操作手册、使用反馈与文档索引
├─ assets/           # 截图
├─ .github/          # Issue 模板与 CI / build / Docker 工作流
├─ Dockerfile        # 容器镜像构建
├─ .editorconfig / .gitattributes / rustfmt.toml    # 代码风格与换行统一
├─ CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md
└─ dist/             # 本机构建产物（git 忽略）
```

## 许可

[MIT](LICENSE) © shuying-code
