//! Windows 原生动态壁纸后端：Media Foundation (`IMFMediaEngineEx`) + DirectComposition。
//!
//! 相比外部 `mpv.exe --wid --vo=gpu`：
//! - 使用 Windows 内置 `IMFMediaEngineEx` 的 windowless swapchain 模式，直接输出 `NV12`
//!   （失败回退 `BGRA8`）到 `DirectComposition` Visual，避免 `--wid` 子窗口重定向拷贝与重型
//!   3D 着色器管线开销；
//! - 宿主窗口携带 `WS_EX_NOREDIRECTIONBITMAP`，不额外分配 4K GDI 重定向位图；
//! - 显式支持按 `LiveGpuMode` 选择高性能独显 / 节能核显 / 系统默认；
//! - 支持桌面被窗口完全遮挡时自动 `Pause()` / 露出桌面立即 `Play()`。
//!
//! 所有 COM、D3D11、DirectComposition、`IMFMediaEngineEx` 与宿主 `HWND` 都在同一个专用工作
//! 线程上创建、驱动和销毁，避免跨线程 apartment 问题与 UI 线程卡顿。

use wp_domain::config::LiveGpuMode; // 引入模块 wp_domain::config::LiveGpuMode
use std::ffi::c_void; // 引入模块 std::ffi::c_void
use std::path::{Path, PathBuf}; // 引入模块 std::path::
use std::sync::atomic::{AtomicBool, Ordering}; // 引入模块 std::sync::atomic::
use std::sync::mpsc::{self, Receiver, Sender}; // 引入模块 std::sync::mpsc::
use std::sync::{Arc, Mutex, OnceLock}; // 引入模块 std::sync::
use std::thread::{self, JoinHandle}; // 引入模块 std::thread::
use std::time::{Duration, Instant}; // 引入模块 std::time::

use windows::Win32::Foundation::{HWND, LPARAM, RECT, RPC_E_CHANGED_MODE}; // 引入模块 windows::Win32::Foundation::
use windows::Win32::Graphics::Direct3D::{ // 引入模块 windows::Win32::Graphics::Direct3D::
    D3D_DRIVER_TYPE_UNKNOWN, D3D_FEATURE_LEVEL_11_0, D3D_FEATURE_LEVEL_11_1, // 构造或分支 D3D_DRIVER_TYPE_UNKNOWN
}; // 结束代码块
use windows::Win32::Graphics::Direct3D11::{ // 引入模块 windows::Win32::Graphics::Direct3D11::
    D3D11CreateDevice, ID3D11Device, ID3D11Multithread, D3D11_CREATE_DEVICE_BGRA_SUPPORT, // 构造或分支 D3D11CreateDevice
    D3D11_CREATE_DEVICE_FLAG, D3D11_CREATE_DEVICE_VIDEO_SUPPORT, D3D11_SDK_VERSION, // 构造或分支 D3D11_CREATE_DEVICE_FLAG
}; // 结束代码块
use windows::Win32::Graphics::DirectComposition::{ // 引入模块 windows::Win32::Graphics::DirectCompo...
    DCompositionCreateDevice, IDCompositionDevice, IDCompositionTarget, IDCompositionVisual, // 构造或分支 DCompositionCreateDevice
}; // 结束代码块
use windows::Win32::Graphics::Dwm::{ // 引入模块 windows::Win32::Graphics::Dwm::
    DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS, // 构造或分支 DwmGetWindowAttribute
}; // 结束代码块
use windows::Win32::Graphics::Dxgi::Common::{ // 引入模块 windows::Win32::Graphics::Dxgi::Common::
    DXGI_FORMAT, DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_FORMAT_NV12, // 构造或分支 DXGI_FORMAT
}; // 结束代码块
use windows::Win32::Graphics::Dxgi::{ // 引入模块 windows::Win32::Graphics::Dxgi::
    CreateDXGIFactory2, IDXGIAdapter, IDXGIAdapter1, IDXGIDevice, IDXGIFactory6, // 构造或分支 CreateDXGIFactory2
    DXGI_CREATE_FACTORY_FLAGS, DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE, // 构造或分支 DXGI_CREATE_FACTORY_FLAGS
    DXGI_GPU_PREFERENCE_MINIMUM_POWER, DXGI_GPU_PREFERENCE_UNSPECIFIED, // 构造或分支 DXGI_GPU_PREFERENCE_MINIMUM_POWER
}; // 结束代码块
use windows::Win32::Media::MediaFoundation::{ // 引入模块 windows::Win32::Media::MediaFoundation::
    CLSID_MFMediaEngineClassFactory, IMFAttributes, IMFDXGIDeviceManager, IMFMediaEngine, // 构造或分支 CLSID_MFMediaEngineClassFactory
    IMFMediaEngineClassFactory, IMFMediaEngineEx, IMFMediaEngineNotify, IMFMediaEngineNotify_Impl, // 构造或分支 IMFMediaEngineClassFactory
    MFCreateAttributes, MFCreateDXGIDeviceManager, MFCreateFile, MFStartup, MFVideoNormalizedRect, // 构造或分支 MFCreateAttributes
    MFARGB, MFSTARTUP_NOSOCKET, MF_ACCESSMODE_READ, MF_FILEFLAGS_NONE, MF_MEDIA_ENGINE_CALLBACK, // 构造或分支 MFARGB
    MF_MEDIA_ENGINE_DXGI_MANAGER, MF_MEDIA_ENGINE_EVENT_CANPLAY, MF_MEDIA_ENGINE_EVENT_ERROR, // 构造或分支 MF_MEDIA_ENGINE_DXGI_MANAGER
    MF_MEDIA_ENGINE_EVENT_FIRSTFRAMEREADY, MF_MEDIA_ENGINE_EVENT_LOADEDMETADATA, // 构造或分支 MF_MEDIA_ENGINE_EVENT_FIRSTFRAMEREADY
    MF_MEDIA_ENGINE_VIDEO_OUTPUT_FORMAT, MF_OPENMODE_FAIL_IF_NOT_EXIST, MF_VERSION, // 构造或分支 MF_MEDIA_ENGINE_VIDEO_OUTPUT_FORMAT
}; // 结束代码块
use windows::Win32::System::Com::{ // 引入模块 windows::Win32::System::Com::
    CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, // 构造或分支 CoCreateInstance
}; // 结束代码块
use windows::Win32::UI::WindowsAndMessaging::{ // 引入模块 windows::Win32::UI::WindowsAndMessagi...
    EnumWindows, GetClassNameW, GetClientRect, GetParent, GetWindowLongPtrW, GetWindowRect, // 构造或分支 EnumWindows
    IsIconic, IsWindowVisible, IsZoomed, SetWindowPos, GWL_EXSTYLE, SWP_NOACTIVATE, SWP_NOZORDER, // 构造或分支 IsIconic
    WS_EX_TOOLWINDOW, // 构造或分支 WS_EX_TOOLWINDOW
}; // 结束代码块
use windows_core::{implement, Interface, BOOL, BSTR, PCWSTR}; // 引入模块 windows_core::

const WS_EX_NOREDIRECTIONBITMAP: u32 = 0x0020_0000; // 定义常量 WS_EX_NOREDIRECTIONBITMAP
const INIT_TIMEOUT: Duration = Duration::from_secs(4); // 定义常量 INIT_TIMEOUT
const OCCLUSION_POLL_INTERVAL: Duration = Duration::from_millis(400); // 定义常量 OCCLUSION_POLL_INTERVAL
const WORKER_TICK: Duration = Duration::from_millis(20); // 定义常量 WORKER_TICK
const STOP_JOIN_TIMEOUT: Duration = Duration::from_millis(2500); // 定义常量 STOP_JOIN_TIMEOUT
const COVERAGE_RATIO_THRESHOLD: f64 = 0.92; // 定义常量 COVERAGE_RATIO_THRESHOLD

#[derive(Clone, Debug, Default)] // 派生常用特征实现
pub struct RuntimeInfo { // 定义结构体 RuntimeInfo
    pub active_video: Option<PathBuf>, // 字段/参数 active_video
    pub gpu_mode: LiveGpuMode, // 字段/参数 gpu_mode
    pub adapter_name: String, // 字段/参数 adapter_name
    pub pixel_format: String, // 字段/参数 pixel_format
    pub paused_by_occlusion: bool, // 字段/参数 paused_by_occlusion
    pub pause_on_occluded: bool, // 字段/参数 pause_on_occluded
} // 结束代码块

enum Cmd { // 定义枚举 Cmd
    SwitchVideo { // 构造或分支 SwitchVideo
        video: PathBuf, // 字段/参数 video
        reply: Sender<Result<(), String>>, // 字段/参数 reply
    }, // 结束代码块
    SetPauseOnOccluded(bool), // 调用 SetPauseOnOccluded
    Stop, // 构造或分支 Stop
} // 结束代码块

struct WorkerHandle { // 定义结构体 WorkerHandle
    tx: Sender<Cmd>, // 字段/参数 tx
    gpu_mode: LiveGpuMode, // 字段/参数 gpu_mode
    alive: Arc<AtomicBool>, // 字段/参数 alive
    info: Arc<Mutex<RuntimeInfo>>, // 字段/参数 info
    join: Option<JoinHandle<()>>, // 字段/参数 join
} // 结束代码块

static WORKER: Mutex<Option<WorkerHandle>> = Mutex::new(None); // 定义静态变量 WORKER
static MF_INIT: OnceLock<Result<(), String>> = OnceLock::new(); // 定义静态变量 MF_INIT

fn ensure_mf_startup() -> Result<(), String> { // 定义函数 ensure_mf_startup
    MF_INIT // 执行语句
        .get_or_init(|| unsafe { // 调用方法 get_or_init
            MFStartup(MF_VERSION, MFSTARTUP_NOSOCKET).map_err(|e| format!("MFStartup 失败：{e}")) // 调用 MFStartup
        }) // 结束代码块
        .clone() // 克隆数据
} // 结束代码块

pub fn active_video() -> Option<PathBuf> { // 定义公开函数 active_video
    let guard = WORKER.lock().ok()?; // 绑定变量 guard
    let w = guard.as_ref()?; // 绑定变量 w
    if !w.alive.load(Ordering::Acquire) { // 条件判断
        return None; // 返回结果
    } // 结束代码块
    let res = w.info.lock().ok()?.active_video.clone(); // 绑定变量 res
    res // 执行语句
} // 结束代码块

pub fn runtime_info() -> Option<RuntimeInfo> { // 定义公开函数 runtime_info
    let guard = WORKER.lock().ok()?; // 绑定变量 guard
    let w = guard.as_ref()?; // 绑定变量 w
    if !w.alive.load(Ordering::Acquire) { // 条件判断
        return None; // 返回结果
    } // 结束代码块
    let res = w.info.lock().ok().map(|g| g.clone()); // 绑定变量 res
    res // 执行语句
} // 结束代码块

pub fn update_runtime_options(pause_on_occluded: bool) { // 定义公开函数 update_runtime_options
    if let Ok(guard) = WORKER.lock() { // 模式匹配条件分支
        if let Some(w) = guard.as_ref() { // 模式匹配条件分支
            if w.alive.load(Ordering::Acquire) { // 条件判断
                if let Ok(mut info) = w.info.lock() { // 模式匹配条件分支
                    info.pause_on_occluded = pause_on_occluded; // 赋值 info.pause_on_occluded
                } // 结束代码块
                let _ = w.tx.send(Cmd::SetPauseOnOccluded(pause_on_occluded)); // 绑定变量 _
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

/// 启动或切换 Media Foundation 动态壁纸播放。
///
/// 若当前工作线程存活且 `gpu` 未变化，则直接复用 D3D11 / DComp / MediaEngine 切换视频；
/// 否则重建工作线程。
pub fn set_live_wallpaper( // 定义公开函数 set_live_wallpaper
    video: &Path, // 字段/参数 video
    gpu: LiveGpuMode, // 字段/参数 gpu
    pause_on_occluded: bool, // 字段/参数 pause_on_occluded
) -> Result<(), String> { // 执行语句
    if !video.is_file() { // 条件判断
        return Err(format!("视频文件不存在：{}", video.display())); // 返回结果
    } // 结束代码块
    // 尝试复用现有工作线程
    { // 开始代码块
        let reuse_tx = WORKER.lock().ok().and_then(|g| { // 绑定变量 reuse_tx
            let w = g.as_ref()?; // 绑定变量 w
            if w.alive.load(Ordering::Acquire) && w.gpu_mode == gpu { // 条件判断
                Some(w.tx.clone()) // 构造有值选项
            } else { // 否则分支
                None // 空选项值
            } // 结束代码块
        }); // 结束代码块
        if let Some(tx) = reuse_tx { // 模式匹配条件分支
            let (rtx, rrx) = mpsc::channel(); // 解构绑定变量
            if tx // 条件判断
                .send(Cmd::SwitchVideo { // 调用方法 send
                    video: video.to_path_buf(), // 字段/参数 video
                    reply: rtx, // 字段/参数 reply
                }) // 结束代码块
                .is_ok() // 调用方法 is_ok
            { // 开始代码块
                if let Ok(res) = rrx.recv_timeout(Duration::from_secs(10)) { // 模式匹配条件分支
                    let _ = tx.send(Cmd::SetPauseOnOccluded(pause_on_occluded)); // 绑定变量 _
                    if res.is_ok() { // 条件判断
                        return Ok(()); // 返回结果
                    } // 结束代码块
                    // 切换失败则彻底停止并走重建/上层回退
                    let _ = stop(); // 绑定变量 _
                    return res; // 返回结果
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    stop()?; // 调用 stop

    let (cmd_tx, cmd_rx) = mpsc::channel::<Cmd>(); // 解构绑定变量
    let (init_tx, init_rx) = mpsc::channel::<Result<(), String>>(); // 解构绑定变量
    let alive = Arc::new(AtomicBool::new(true)); // 绑定变量 alive
    let info = Arc::new(Mutex::new(RuntimeInfo { // 绑定变量 info
        active_video: Some(video.to_path_buf()), // 字段/参数 active_video
        gpu_mode: gpu, // 字段/参数 gpu_mode
        adapter_name: String::new(), // 字段/参数 adapter_name
        pixel_format: String::new(), // 字段/参数 pixel_format
        paused_by_occlusion: false, // 字段/参数 paused_by_occlusion
        pause_on_occluded, // 传入或列举 pause_on_occluded
    })); // 执行语句

    let video_owned = video.to_path_buf(); // 绑定变量 video_owned
    let alive_thread = alive.clone(); // 绑定变量 alive_thread
    let info_thread = info.clone(); // 绑定变量 info_thread
    let join = thread::Builder::new() // 绑定变量 join
        .name("mf-live-wall".to_string()) // 调用方法 name
        .spawn(move || { // 调用方法 spawn
            worker_main( // 调用 worker_main
                video_owned, // 传入或列举 video_owned
                gpu, // 传入或列举 gpu
                pause_on_occluded, // 传入或列举 pause_on_occluded
                cmd_rx, // 传入或列举 cmd_rx
                init_tx, // 传入或列举 init_tx
                alive_thread, // 传入或列举 alive_thread
                info_thread, // 传入或列举 info_thread
            ); // 执行语句
        }) // 结束代码块
        .map_err(|e| format!("启动 Media Foundation 工作线程失败：{e}"))?; // 错误处理与转换

    match init_rx.recv_timeout(Duration::from_secs(12)) { // 模式匹配分支
        Ok(Ok(())) => { // 返回成功结果
            if let Ok(mut guard) = WORKER.lock() { // 模式匹配条件分支
                *guard = Some(WorkerHandle { // 赋值 *guard
                    tx: cmd_tx, // 字段/参数 tx
                    gpu_mode: gpu, // 字段/参数 gpu_mode
                    alive, // 传入或列举 alive
                    info, // 传入或列举 info
                    join: Some(join), // 字段/参数 join
                }); // 结束代码块
            } // 结束代码块
            Ok(()) // 返回成功结果
        } // 结束代码块
        Ok(Err(e)) => { // 返回成功结果
            let _ = cmd_tx.send(Cmd::Stop); // 绑定变量 _
            join_bounded(join, STOP_JOIN_TIMEOUT); // 调用 join_bounded
            Err(e) // 返回错误结果
        } // 结束代码块
        Err(_) => { // 返回错误结果
            let _ = cmd_tx.send(Cmd::Stop); // 绑定变量 _
            alive.store(false, Ordering::Release); // 执行语句
            join_bounded(join, Duration::from_millis(500)); // 调用 join_bounded
            Err("Media Foundation 初始化超时".to_string()) // 返回错误结果
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

/// 停止 Media Foundation 动态壁纸并等待工作线程有界退出。
pub fn stop() -> Result<(), String> { // 定义公开函数 stop
    let handle = { // 绑定变量 handle
        let mut guard = WORKER // 声明可变变量 guard
            .lock() // 调用方法 lock
            .map_err(|_| "动态壁纸状态锁失效".to_string())?; // 错误处理与转换
        guard.take() // 执行语句
    }; // 结束代码块
    if let Some(mut h) = handle { // 模式匹配条件分支
        let _ = h.tx.send(Cmd::Stop); // 绑定变量 _
        if let Some(join) = h.join.take() { // 模式匹配条件分支
            join_bounded(join, STOP_JOIN_TIMEOUT); // 调用 join_bounded
        } // 结束代码块
    } // 结束代码块
    Ok(()) // 返回成功结果
} // 结束代码块

fn join_bounded(join: JoinHandle<()>, timeout: Duration) { // 定义函数 join_bounded
    let deadline = Instant::now() + timeout; // 绑定变量 deadline
    while !join.is_finished() && Instant::now() < deadline { // 条件循环
        thread::sleep(Duration::from_millis(15)); // 字段/参数 thread
    } // 结束代码块
    if join.is_finished() { // 条件判断
        let _ = join.join(); // 绑定变量 _
    } // 结束代码块
} // 结束代码块

#[implement(IMFMediaEngineNotify)] // 编译属性配置
struct NotifyCallback { // 定义结构体 NotifyCallback
    tx: Sender<(u32, usize, u32)>, // 字段/参数 tx
} // 结束代码块

impl IMFMediaEngineNotify_Impl for NotifyCallback_Impl { // 实现方法或特征
    fn EventNotify(&self, event: u32, param1: usize, param2: u32) -> windows_core::Result<()> { // 定义函数 EventNotify
        let _ = self.tx.send((event, param1, param2)); // 绑定变量 _
        Ok(()) // 返回成功结果
    } // 结束代码块
} // 结束代码块

struct MfSession { // 定义结构体 MfSession
    hwnd: isize, // 字段/参数 hwnd
    _d3d_device: ID3D11Device, // 字段/参数 _d3d_device
    _dxgi_manager: IMFDXGIDeviceManager, // 字段/参数 _dxgi_manager
    dcomp_device: IDCompositionDevice, // 字段/参数 dcomp_device
    _dcomp_target: IDCompositionTarget, // 字段/参数 _dcomp_target
    visual: IDCompositionVisual, // 字段/参数 visual
    engine: IMFMediaEngine, // 字段/参数 engine
    engine_ex: IMFMediaEngineEx, // 字段/参数 engine_ex
    event_rx: Receiver<(u32, usize, u32)>, // 字段/参数 event_rx
    pixel_format: &'static str, // 字段/参数 pixel_format
    adapter_name: String, // 字段/参数 adapter_name
    width: i32, // 字段/参数 width
    height: i32, // 字段/参数 height
    bound_handle: usize, // 字段/参数 bound_handle
    owns_hwnd: bool, // 字段/参数 owns_hwnd
} // 结束代码块

impl Drop for MfSession { // 实现方法或特征
    fn drop(&mut self) { // 定义函数 drop
        unsafe { // 不安全代码块
            let _ = self.engine.Pause(); // 绑定变量 _
            let _ = self.engine.Shutdown(); // 绑定变量 _
            let _ = self.visual.SetContent(None::<&windows_core::IUnknown>); // 绑定变量 _
            let _ = self.dcomp_device.Commit(); // 绑定变量 _
            if self.owns_hwnd { // 条件判断
                super::livewall::destroy_host_window(self.hwnd); // 字段/参数 super
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

fn worker_main( // 定义函数 worker_main
    initial_video: PathBuf, // 字段/参数 initial_video
    gpu: LiveGpuMode, // 字段/参数 gpu
    mut pause_on_occluded: bool, // 执行语句
    cmd_rx: Receiver<Cmd>, // 字段/参数 cmd_rx
    init_tx: Sender<Result<(), String>>, // 字段/参数 init_tx
    alive: Arc<AtomicBool>, // 字段/参数 alive
    info: Arc<Mutex<RuntimeInfo>>, // 字段/参数 info
) { // 执行语句
    struct AliveGuard(Arc<AtomicBool>); // 定义结构体 AliveGuard
    impl Drop for AliveGuard { // 实现方法或特征
        fn drop(&mut self) { // 定义函数 drop
            self.0.store(false, Ordering::Release); // 执行语句
        } // 结束代码块
    } // 结束代码块
    let _alive_guard = AliveGuard(alive); // 绑定变量 _alive_guard

    // 1. 初始化 COM (MTA) 与 Media Foundation
    unsafe { // 不安全代码块
        let hr = CoInitializeEx(None, COINIT_MULTITHREADED); // 绑定变量 hr
        if hr.is_err() && hr != RPC_E_CHANGED_MODE { // 条件判断
            let _ = init_tx.send(Err(format!("CoInitializeEx 失败：{hr:?}"))); // 绑定变量 _
            return; // 返回结果
        } // 结束代码块
    } // 结束代码块
    if let Err(e) = ensure_mf_startup() { // 模式匹配条件分支
        let _ = init_tx.send(Err(e)); // 绑定变量 _
        return; // 返回结果
    } // 结束代码块

    // 2. 创建宿主窗口 + D3D11 + DComp + MediaEngine（先 NV12，失败回退 BGRA8）
    let mut session = match create_session(&initial_video, gpu, pause_on_occluded) { // 声明可变变量 session
        Ok(s) => s, // 返回成功结果
        Err(e) => { // 返回错误结果
            let _ = init_tx.send(Err(e)); // 绑定变量 _
            return; // 返回结果
        } // 结束代码块
    }; // 结束代码块

    let mut paused_by_occlusion = pause_on_occluded && is_desktop_occluded(); // 声明可变变量 paused_by_occlusion
    if paused_by_occlusion { // 条件判断
        unsafe { // 不安全代码块
            let _ = session.engine.Pause(); // 绑定变量 _
        } // 结束代码块
    } // 结束代码块

    if let Ok(mut st) = info.lock() { // 模式匹配条件分支
        st.active_video = Some(initial_video.clone()); // 赋值 st.active_video
        st.adapter_name = session.adapter_name.clone(); // 赋值 st.adapter_name
        st.pixel_format = session.pixel_format.to_string(); // 赋值 st.pixel_format
        st.paused_by_occlusion = paused_by_occlusion; // 赋值 st.paused_by_occlusion
        st.pause_on_occluded = pause_on_occluded; // 赋值 st.pause_on_occluded
    } // 结束代码块

    wp_domain::diag::note(&format!( // 字段/参数 wp_domain
        "Media Foundation 动态壁纸已启动：adapter={}, format={}, paused={}", // 执行语句
        session.adapter_name, session.pixel_format, paused_by_occlusion // 执行语句
    )); // 执行语句

    let _ = init_tx.send(Ok(())); // 绑定变量 _

    let mut last_poll = Instant::now(); // 声明可变变量 last_poll
    let mut current_video = initial_video; // 声明可变变量 current_video

    loop { // 持续循环
        wp_infra_platform::platform::power::pump_thread_messages(); // 字段/参数 wp_infra_platform

        // 处理控制命令
        let mut should_exit = false; // 声明可变变量 should_exit
        while let Ok(cmd) = cmd_rx.try_recv() { // 模式匹配循环
            match cmd { // 模式匹配分支
                Cmd::Stop => { // 匹配分支处理
                    should_exit = true; // 赋值 should_exit
                    break; // 跳出循环
                } // 结束代码块
                Cmd::SetPauseOnOccluded(enabled) => { // 匹配分支处理
                    pause_on_occluded = enabled; // 赋值 pause_on_occluded
                    if let Ok(mut st) = info.lock() { // 模式匹配条件分支
                        st.pause_on_occluded = enabled; // 赋值 st.pause_on_occluded
                    } // 结束代码块
                    if !enabled && paused_by_occlusion { // 条件判断
                        paused_by_occlusion = false; // 赋值 paused_by_occlusion
                        unsafe { // 不安全代码块
                            let _ = session.engine.Play(); // 绑定变量 _
                        } // 结束代码块
                        if let Ok(mut st) = info.lock() { // 模式匹配条件分支
                            st.paused_by_occlusion = false; // 赋值 st.paused_by_occlusion
                        } // 结束代码块
                    } // 结束代码块
                } // 结束代码块
                Cmd::SwitchVideo { video, reply } => { // 匹配分支处理
                    match switch_video(&mut session, &video, paused_by_occlusion) { // 模式匹配分支
                        Ok(()) => { // 返回成功结果
                            current_video = video.clone(); // 赋值 current_video
                            if let Ok(mut st) = info.lock() { // 模式匹配条件分支
                                st.active_video = Some(video); // 赋值 st.active_video
                            } // 结束代码块
                            let _ = reply.send(Ok(())); // 绑定变量 _
                        } // 结束代码块
                        Err(e) => { // 返回错误结果
                            let _ = reply.send(Err(e)); // 绑定变量 _
                            should_exit = true; // 赋值 should_exit
                            break; // 跳出循环
                        } // 结束代码块
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        if should_exit { // 条件判断
            break; // 跳出循环
        } // 结束代码块

        // 处理 MediaEngine 异步事件（尺寸/首帧到达时确保 swapchain 已绑定到 Visual）
        while let Ok((ev, p1, p2)) = session.event_rx.try_recv() { // 模式匹配循环
            if ev == MF_MEDIA_ENGINE_EVENT_LOADEDMETADATA.0 as u32 // 条件判断
                || ev == MF_MEDIA_ENGINE_EVENT_CANPLAY.0 as u32 // 执行语句
                || ev == MF_MEDIA_ENGINE_EVENT_FIRSTFRAMEREADY.0 as u32 // 执行语句
            { // 开始代码块
                let _ = bind_swapchain(&mut session, false); // 绑定变量 _
            } else if ev == MF_MEDIA_ENGINE_EVENT_ERROR.0 as u32 { // 否则若满足条件
                wp_domain::diag::note(&format!( // 字段/参数 wp_domain
                    "Media Foundation 播放错误（{}）：err={}, hr=0x{p2:08x}", // 执行语句
                    current_video.display(), // 执行语句
                    p1 // 执行语句
                )); // 执行语句
            } // 结束代码块
        } // 结束代码块

        // 定期检测桌面尺寸变化与遮挡状态
        if last_poll.elapsed() >= OCCLUSION_POLL_INTERVAL { // 条件判断
            last_poll = Instant::now(); // 赋值 last_poll
            sync_host_size(&mut session); // 调用 sync_host_size

            if pause_on_occluded { // 条件判断
                let occluded = is_desktop_occluded(); // 绑定变量 occluded
                if occluded != paused_by_occlusion { // 条件判断
                    paused_by_occlusion = occluded; // 赋值 paused_by_occlusion
                    unsafe { // 不安全代码块
                        if occluded { // 条件判断
                            let _ = session.engine.Pause(); // 绑定变量 _
                        } else { // 否则分支
                            let _ = session.engine.Play(); // 绑定变量 _
                        } // 结束代码块
                    } // 结束代码块
                    if let Ok(mut st) = info.lock() { // 模式匹配条件分支
                        st.paused_by_occlusion = occluded; // 赋值 st.paused_by_occlusion
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块

        thread::sleep(WORKER_TICK); // 字段/参数 thread
    } // 结束代码块

    drop(session); // 调用 drop
    if let Ok(mut st) = info.lock() { // 模式匹配条件分支
        st.active_video = None; // 赋值 st.active_video
        st.paused_by_occlusion = false; // 赋值 st.paused_by_occlusion
    } // 结束代码块
} // 结束代码块

fn create_session( // 定义函数 create_session
    video: &Path, // 字段/参数 video
    gpu: LiveGpuMode, // 字段/参数 gpu
    pause_on_occluded: bool, // 字段/参数 pause_on_occluded
) -> Result<MfSession, String> { // 执行语句
    let hwnd = unsafe { super::livewall::create_host_window_ex(WS_EX_NOREDIRECTIONBITMAP)? }; // 绑定变量 hwnd
    let (width, height) = host_size(hwnd); // 解构绑定变量

    let (d3d_device, adapter_name) = match create_d3d11_for_gpu(gpu) { // 解构绑定变量
        Ok(v) => v, // 返回成功结果
        Err(e) => { // 返回错误结果
            unsafe { super::livewall::destroy_host_window(hwnd) }; // 不安全代码块
            return Err(e); // 返回结果
        } // 结束代码块
    }; // 结束代码块

    let init_res = (|| -> Result<MfSession, String> { // 绑定变量 init_res
        let mt: ID3D11Multithread = d3d_device // 绑定变量 mt
            .cast() // 调用方法 cast
            .map_err(|e| format!("获取 ID3D11Multithread 失败：{e}"))?; // 错误处理与转换
        unsafe { // 不安全代码块
            let _ = mt.SetMultithreadProtected(true); // 绑定变量 _
        } // 结束代码块

        let mut reset_token: u32 = 0; // 声明可变变量 reset_token
        let mut dxgi_manager: Option<IMFDXGIDeviceManager> = None; // 声明可变变量 dxgi_manager
        unsafe { // 不安全代码块
            MFCreateDXGIDeviceManager(&mut reset_token, &mut dxgi_manager) // 调用 MFCreateDXGIDeviceManager
                .map_err(|e| format!("MFCreateDXGIDeviceManager 失败：{e}"))?; // 错误处理与转换
        } // 结束代码块
        let dxgi_manager = dxgi_manager.ok_or_else(|| "IMFDXGIDeviceManager 为空".to_string())?; // 绑定变量 dxgi_manager
        unsafe { // 不安全代码块
            dxgi_manager // 执行语句
                .ResetDevice(&d3d_device, reset_token) // 调用方法 ResetDevice
                .map_err(|e| format!("IMFDXGIDeviceManager::ResetDevice 失败：{e}"))?; // 错误处理与转换
        } // 结束代码块

        let dxgi_device: IDXGIDevice = d3d_device // 绑定变量 dxgi_device
            .cast() // 调用方法 cast
            .map_err(|e| format!("获取 IDXGIDevice 失败：{e}"))?; // 错误处理与转换
        let dcomp_device: IDCompositionDevice = unsafe { // 绑定变量 dcomp_device
            DCompositionCreateDevice(&dxgi_device) // 调用 DCompositionCreateDevice
                .or_else(|_| DCompositionCreateDevice(None::<&IDXGIDevice>)) // 调用方法 or_else
                .map_err(|e| format!("DCompositionCreateDevice 失败：{e}"))? // 错误处理与转换
        }; // 结束代码块
        let dcomp_target = unsafe { // 绑定变量 dcomp_target
            dcomp_device // 执行语句
                .CreateTargetForHwnd(HWND(hwnd as *mut c_void), false) // 调用方法 CreateTargetForHwnd
                .map_err(|e| format!("IDCompositionDevice::CreateTargetForHwnd 失败：{e}"))? // 错误处理与转换
        }; // 结束代码块
        let visual = unsafe { // 绑定变量 visual
            dcomp_device // 执行语句
                .CreateVisual() // 调用方法 CreateVisual
                .map_err(|e| format!("IDCompositionDevice::CreateVisual 失败：{e}"))? // 错误处理与转换
        }; // 结束代码块
        unsafe { // 不安全代码块
            dcomp_target // 执行语句
                .SetRoot(&visual) // 调用方法 SetRoot
                .map_err(|e| format!("IDCompositionTarget::SetRoot 失败：{e}"))?; // 错误处理与转换
            dcomp_device // 执行语句
                .Commit() // 调用方法 Commit
                .map_err(|e| format!("IDCompositionDevice::Commit 失败：{e}"))?; // 错误处理与转换
        } // 结束代码块

        let mut last_err = String::new(); // 声明可变变量 last_err
        for (fmt, fmt_label) in [ // 遍历循环
            (DXGI_FORMAT_NV12, "NV12"), // 执行语句
            (DXGI_FORMAT_B8G8R8A8_UNORM, "BGRA8"), // 执行语句
        ] { // 执行语句
            match build_engine( // 模式匹配分支
                hwnd, // 传入或列举 hwnd
                width, // 传入或列举 width
                height, // 传入或列举 height
                &d3d_device, // 执行语句
                &dxgi_manager, // 执行语句
                &dcomp_device, // 执行语句
                &dcomp_target, // 执行语句
                &visual, // 执行语句
                &adapter_name, // 执行语句
                fmt, // 传入或列举 fmt
                fmt_label, // 传入或列举 fmt_label
                video, // 传入或列举 video
                pause_on_occluded, // 传入或列举 pause_on_occluded
            ) { // 执行语句
                Ok(session) => return Ok(session), // 返回成功结果
                Err(e) => { // 返回错误结果
                    wp_domain::diag::note(&format!( // 字段/参数 wp_domain
                        "Media Foundation 格式 {fmt_label} 初始化失败：{e}" // 执行语句
                    )); // 执行语句
                    last_err = e; // 赋值 last_err
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        Err(last_err) // 返回错误结果
    })(); // 执行语句

    if init_res.is_err() { // 条件判断
        unsafe { super::livewall::destroy_host_window(hwnd) }; // 不安全代码块
    } // 结束代码块
    init_res // 执行语句
} // 结束代码块

#[allow(clippy::too_many_arguments)] // 忽略指定编译警告
fn build_engine( // 定义函数 build_engine
    hwnd: isize, // 字段/参数 hwnd
    width: i32, // 字段/参数 width
    height: i32, // 字段/参数 height
    d3d_device: &ID3D11Device, // 字段/参数 d3d_device
    dxgi_manager: &IMFDXGIDeviceManager, // 字段/参数 dxgi_manager
    dcomp_device: &IDCompositionDevice, // 字段/参数 dcomp_device
    dcomp_target: &IDCompositionTarget, // 字段/参数 dcomp_target
    visual: &IDCompositionVisual, // 字段/参数 visual
    adapter_name: &str, // 字段/参数 adapter_name
    fmt: DXGI_FORMAT, // 字段/参数 fmt
    fmt_label: &'static str, // 字段/参数 fmt_label
    video: &Path, // 字段/参数 video
    pause_on_occluded: bool, // 字段/参数 pause_on_occluded
) -> Result<MfSession, String> { // 执行语句
    let (event_tx, event_rx) = mpsc::channel(); // 解构绑定变量
    let notify: IMFMediaEngineNotify = NotifyCallback { tx: event_tx }.into(); // 绑定变量 notify

    let mut attrs: Option<IMFAttributes> = None; // 声明可变变量 attrs
    unsafe { // 不安全代码块
        MFCreateAttributes(&mut attrs, 4).map_err(|e| format!("MFCreateAttributes 失败：{e}"))?; // 调用 MFCreateAttributes
    } // 结束代码块
    let attrs = attrs.ok_or_else(|| "IMFAttributes 为空".to_string())?; // 绑定变量 attrs
    unsafe { // 不安全代码块
        attrs // 执行语句
            .SetUnknown(&MF_MEDIA_ENGINE_CALLBACK, &notify) // 调用方法 SetUnknown
            .map_err(|e| format!("设置 MF_MEDIA_ENGINE_CALLBACK 失败：{e}"))?; // 错误处理与转换
        attrs // 执行语句
            .SetUnknown(&MF_MEDIA_ENGINE_DXGI_MANAGER, dxgi_manager) // 调用方法 SetUnknown
            .map_err(|e| format!("设置 MF_MEDIA_ENGINE_DXGI_MANAGER 失败：{e}"))?; // 错误处理与转换
        attrs // 执行语句
            .SetUINT32(&MF_MEDIA_ENGINE_VIDEO_OUTPUT_FORMAT, fmt.0 as u32) // 调用方法 SetUINT32
            .map_err(|e| format!("设置 MF_MEDIA_ENGINE_VIDEO_OUTPUT_FORMAT 失败：{e}"))?; // 错误处理与转换
    } // 结束代码块

    let factory: IMFMediaEngineClassFactory = unsafe { // 绑定变量 factory
        CoCreateInstance(&CLSID_MFMediaEngineClassFactory, None, CLSCTX_INPROC_SERVER) // 调用 CoCreateInstance
            .map_err(|e| format!("创建 IMFMediaEngineClassFactory 失败：{e}"))? // 错误处理与转换
    }; // 结束代码块
    let engine: IMFMediaEngine = unsafe { // 绑定变量 engine
        factory // 执行语句
            .CreateInstance(0, &attrs) // 调用方法 CreateInstance
            .map_err(|e| format!("IMFMediaEngineClassFactory::CreateInstance 失败：{e}"))? // 错误处理与转换
    }; // 结束代码块
    let engine_ex: IMFMediaEngineEx = engine // 绑定变量 engine_ex
        .cast() // 调用方法 cast
        .map_err(|e| format!("获取 IMFMediaEngineEx 失败：{e}"))?; // 错误处理与转换

    unsafe { // 不安全代码块
        engine_ex // 执行语句
            .EnableWindowlessSwapchainMode(true) // 调用方法 EnableWindowlessSwapchainMode
            .map_err(|e| format!("EnableWindowlessSwapchainMode 失败：{e}"))?; // 错误处理与转换
        let _ = engine.SetMuted(true); // 绑定变量 _
        let _ = engine.SetLoop(true); // 绑定变量 _
    } // 结束代码块

    let mut session = MfSession { // 声明可变变量 session
        hwnd, // 传入或列举 hwnd
        _d3d_device: d3d_device.clone(), // 字段/参数 _d3d_device
        _dxgi_manager: dxgi_manager.clone(), // 字段/参数 _dxgi_manager
        dcomp_device: dcomp_device.clone(), // 字段/参数 dcomp_device
        _dcomp_target: dcomp_target.clone(), // 字段/参数 _dcomp_target
        visual: visual.clone(), // 字段/参数 visual
        engine, // 传入或列举 engine
        engine_ex, // 传入或列举 engine_ex
        event_rx, // 传入或列举 event_rx
        pixel_format: fmt_label, // 字段/参数 pixel_format
        adapter_name: adapter_name.to_string(), // 字段/参数 adapter_name
        width, // 传入或列举 width
        height, // 传入或列举 height
        bound_handle: 0, // 字段/参数 bound_handle
        owns_hwnd: false, // 字段/参数 owns_hwnd
    }; // 结束代码块

    set_video_source(&session.engine_ex, video)?; // 调用 set_video_source
    wait_and_bind(&mut session, !pause_on_occluded)?; // 调用 wait_and_bind
    session.owns_hwnd = true; // 赋值 session.owns_hwnd
    Ok(session) // 返回成功结果
} // 结束代码块

fn switch_video( // 定义函数 switch_video
    session: &mut MfSession, // 字段/参数 session
    video: &Path, // 字段/参数 video
    paused_by_occlusion: bool, // 字段/参数 paused_by_occlusion
) -> Result<(), String> { // 执行语句
    unsafe { // 不安全代码块
        let _ = session.engine.Pause(); // 绑定变量 _
    } // 结束代码块
    set_video_source(&session.engine_ex, video)?; // 调用 set_video_source
    wait_and_bind(session, !paused_by_occlusion) // 调用 wait_and_bind
} // 结束代码块

/// 用 `MFCreateFile` + `SetSourceFromByteStream` 打开本地视频，避免 `file:///`
/// URL 在中文/空格路径下触发 `ERROR_PATH_NOT_FOUND (0x80070003)`。
fn set_video_source(engine_ex: &IMFMediaEngineEx, video: &Path) -> Result<(), String> { // 定义函数 set_video_source
    use std::os::windows::ffi::OsStrExt; // 引入模块 std::os::windows::ffi::OsStrExt
    let wide: Vec<u16> = video // 绑定变量 wide
        .as_os_str() // 调用方法 as_os_str
        .encode_wide() // 调用方法 encode_wide
        .chain(std::iter::once(0)) // 调用方法 chain
        .collect(); // 收集为集合
    let stream = unsafe { // 绑定变量 stream
        MFCreateFile( // 调用 MFCreateFile
            MF_ACCESSMODE_READ, // 构造或分支 MF_ACCESSMODE_READ
            MF_OPENMODE_FAIL_IF_NOT_EXIST, // 构造或分支 MF_OPENMODE_FAIL_IF_NOT_EXIST
            MF_FILEFLAGS_NONE, // 构造或分支 MF_FILEFLAGS_NONE
            PCWSTR(wide.as_ptr()), // 调用 PCWSTR
        ) // 结束代码块
        .map_err(|e| format!("MFCreateFile({}) 失败：{e}", video.display()))? // 错误处理与转换
    }; // 结束代码块
    let hint = video.to_string_lossy(); // 绑定变量 hint
    unsafe { // 不安全代码块
        engine_ex // 执行语句
            .SetSourceFromByteStream(&stream, &BSTR::from(hint.as_ref())) // 调用方法 SetSourceFromByteStream
            .map_err(|e| format!("SetSourceFromByteStream 失败：{e}"))?; // 错误处理与转换
    } // 结束代码块
    Ok(()) // 返回成功结果
} // 结束代码块

fn wait_and_bind(session: &mut MfSession, auto_play: bool) -> Result<(), String> { // 定义函数 wait_and_bind
    let deadline = Instant::now() + INIT_TIMEOUT; // 绑定变量 deadline
    let mut ready = false; // 声明可变变量 ready
    while Instant::now() < deadline { // 条件循环
        wp_infra_platform::platform::power::pump_thread_messages(); // 字段/参数 wp_infra_platform
        while let Ok((ev, p1, p2)) = session.event_rx.try_recv() { // 模式匹配循环
            if ev == MF_MEDIA_ENGINE_EVENT_ERROR.0 as u32 { // 条件判断
                return Err(format!("MediaEngine 错误：code={p1}, hr=0x{p2:08x}")); // 返回结果
            } // 结束代码块
            if ev == MF_MEDIA_ENGINE_EVENT_LOADEDMETADATA.0 as u32 // 条件判断
                || ev == MF_MEDIA_ENGINE_EVENT_CANPLAY.0 as u32 // 执行语句
                || ev == MF_MEDIA_ENGINE_EVENT_FIRSTFRAMEREADY.0 as u32 // 执行语句
            { // 开始代码块
                ready = true; // 赋值 ready
            } // 结束代码块
        } // 结束代码块
        if ready { // 条件判断
            break; // 跳出循环
        } // 结束代码块
        thread::sleep(Duration::from_millis(15)); // 字段/参数 thread
    } // 结束代码块

    if !ready { // 条件判断
        return Err("等待视频元数据超时（可能为不支持的编码格式）".to_string()); // 返回结果
    } // 结束代码块

    bind_swapchain(session, true)?; // 调用 bind_swapchain
    if auto_play { // 条件判断
        unsafe { // 不安全代码块
            session // 执行语句
                .engine // 调用方法 engine
                .Play() // 调用方法 Play
                .map_err(|e| format!("IMFMediaEngine::Play 失败：{e}"))?; // 错误处理与转换
        } // 结束代码块
    } // 结束代码块
    Ok(()) // 返回成功结果
} // 结束代码块

fn bind_swapchain(session: &mut MfSession, force_update: bool) -> Result<(), String> { // 定义函数 bind_swapchain
    let src = MFVideoNormalizedRect { // 绑定变量 src
        left: 0.0, // 字段/参数 left
        top: 0.0, // 字段/参数 top
        right: 1.0, // 字段/参数 right
        bottom: 1.0, // 字段/参数 bottom
    }; // 结束代码块
    let dst = RECT { // 绑定变量 dst
        left: 0, // 字段/参数 left
        top: 0, // 字段/参数 top
        right: session.width.max(1), // 字段/参数 right
        bottom: session.height.max(1), // 字段/参数 bottom
    }; // 结束代码块
    let border = MFARGB { // 绑定变量 border
        rgbBlue: 0, // 执行语句
        rgbGreen: 0, // 执行语句
        rgbRed: 0, // 执行语句
        rgbAlpha: 255, // 执行语句
    }; // 结束代码块
    if force_update { // 条件判断
        unsafe { // 不安全代码块
            session // 执行语句
                .engine_ex // 调用方法 engine_ex
                .UpdateVideoStream(Some(&src), Some(&dst), Some(&border)) // 调用方法 UpdateVideoStream
                .map_err(|e| format!("UpdateVideoStream 失败：{e}"))?; // 错误处理与转换
        } // 结束代码块
    } // 结束代码块

    let handle = unsafe { // 绑定变量 handle
        session // 执行语句
            .engine_ex // 调用方法 engine_ex
            .GetVideoSwapchainHandle() // 调用方法 GetVideoSwapchainHandle
            .map_err(|e| format!("GetVideoSwapchainHandle 失败：{e}"))? // 错误处理与转换
    }; // 结束代码块
    if !handle.is_invalid() { // 条件判断
        let raw = handle.0 as usize; // 绑定变量 raw
        if force_update || raw != session.bound_handle { // 条件判断
            unsafe { // 不安全代码块
                // 注意：不要对 GetVideoSwapchainHandle 返回的句柄调用 CloseHandle，
                // 其所有权归 IMFMediaEngineEx。
                let surface = session // 绑定变量 surface
                    .dcomp_device // 调用方法 dcomp_device
                    .CreateSurfaceFromHandle(handle) // 调用方法 CreateSurfaceFromHandle
                    .map_err(|e| format!("CreateSurfaceFromHandle 失败：{e}"))?; // 错误处理与转换
                session // 执行语句
                    .visual // 调用方法 visual
                    .SetContent(&surface) // 调用方法 SetContent
                    .map_err(|e| format!("IDCompositionVisual::SetContent 失败：{e}"))?; // 错误处理与转换
                session // 执行语句
                    .dcomp_device // 调用方法 dcomp_device
                    .Commit() // 调用方法 Commit
                    .map_err(|e| format!("IDCompositionDevice::Commit 失败：{e}"))?; // 错误处理与转换
            } // 结束代码块
            session.bound_handle = raw; // 赋值 session.bound_handle
        } // 结束代码块
    } // 结束代码块
    Ok(()) // 返回成功结果
} // 结束代码块

fn create_d3d11_for_gpu(gpu: LiveGpuMode) -> Result<(ID3D11Device, String), String> { // 定义函数 create_d3d11_for_gpu
    let factory: IDXGIFactory6 = unsafe { // 绑定变量 factory
        CreateDXGIFactory2(DXGI_CREATE_FACTORY_FLAGS(0)) // 调用 CreateDXGIFactory2
            .map_err(|e| format!("CreateDXGIFactory2 失败：{e}"))? // 错误处理与转换
    }; // 结束代码块
    let pref = match gpu { // 绑定变量 pref
        LiveGpuMode::HighPerformance => DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE, // 匹配分支处理
        LiveGpuMode::PowerSaving => DXGI_GPU_PREFERENCE_MINIMUM_POWER, // 匹配分支处理
        LiveGpuMode::Auto => DXGI_GPU_PREFERENCE_UNSPECIFIED, // 匹配分支处理
    }; // 结束代码块
    let adapter1: IDXGIAdapter1 = unsafe { // 绑定变量 adapter1
        factory // 执行语句
            .EnumAdapterByGpuPreference(0, pref) // 调用方法 EnumAdapterByGpuPreference
            .map_err(|e| format!("EnumAdapterByGpuPreference 失败：{e}"))? // 错误处理与转换
    }; // 结束代码块
    let adapter_name = unsafe { // 绑定变量 adapter_name
        adapter1 // 执行语句
            .GetDesc1() // 调用方法 GetDesc1
            .map(|d| utf16_cstr(&d.Description)) // 映射转换值
            .unwrap_or_else(|_| "未知显卡".to_string()) // 调用方法 unwrap_or_else
    }; // 结束代码块
    let adapter: IDXGIAdapter = adapter1 // 绑定变量 adapter
        .cast() // 调用方法 cast
        .map_err(|e| format!("转换 IDXGIAdapter 失败：{e}"))?; // 错误处理与转换

    let levels = [D3D_FEATURE_LEVEL_11_1, D3D_FEATURE_LEVEL_11_0]; // 绑定变量 levels
    let try_create = |flags: D3D11_CREATE_DEVICE_FLAG| -> windows_core::Result<ID3D11Device> { // 绑定变量 try_create
        let mut device: Option<ID3D11Device> = None; // 声明可变变量 device
        unsafe { // 不安全代码块
            // 指定 adapter 时驱动类型必须是 D3D_DRIVER_TYPE_UNKNOWN。
            D3D11CreateDevice( // 调用 D3D11CreateDevice
                &adapter, // 执行语句
                D3D_DRIVER_TYPE_UNKNOWN, // 构造或分支 D3D_DRIVER_TYPE_UNKNOWN
                Default::default(), // 执行语句
                flags, // 传入或列举 flags
                Some(&levels), // 构造有值选项
                D3D11_SDK_VERSION, // 构造或分支 D3D11_SDK_VERSION
                Some(&mut device), // 构造有值选项
                None, // 空选项值
                None, // 空选项值
            )?; // 错误向上传播
        } // 结束代码块
        device.ok_or_else(|| windows_core::Error::from_hresult(windows_core::HRESULT(-1))) // 执行语句
    }; // 结束代码块

    let device = try_create(D3D11_CREATE_DEVICE_BGRA_SUPPORT | D3D11_CREATE_DEVICE_VIDEO_SUPPORT) // 绑定变量 device
        .or_else(|_| try_create(D3D11_CREATE_DEVICE_BGRA_SUPPORT)) // 调用方法 or_else
        .map_err(|e| format!("D3D11CreateDevice({adapter_name}) 失败：{e}"))?; // 错误处理与转换
    Ok((device, adapter_name)) // 返回成功结果
} // 结束代码块

fn host_size(hwnd: isize) -> (i32, i32) { // 定义函数 host_size
    let mut rc = RECT::default(); // 声明可变变量 rc
    unsafe { // 不安全代码块
        if GetClientRect(HWND(hwnd as *mut c_void), &mut rc).is_ok() { // 条件判断
            let w = (rc.right - rc.left).max(1); // 绑定变量 w
            let h = (rc.bottom - rc.top).max(1); // 绑定变量 h
            return (w, h); // 返回结果
        } // 结束代码块
    } // 结束代码块
    (1920, 1080) // 执行语句
} // 结束代码块

fn sync_host_size(session: &mut MfSession) { // 定义函数 sync_host_size
    let parent = unsafe { GetParent(HWND(session.hwnd as *mut c_void)) }; // 绑定变量 parent
    let Ok(parent) = parent else { // 绑定变量 Ok
        return; // 返回结果
    }; // 结束代码块
    if parent.0.is_null() { // 条件判断
        return; // 返回结果
    } // 结束代码块
    let mut rc = RECT::default(); // 声明可变变量 rc
    if unsafe { GetClientRect(parent, &mut rc) }.is_err() { // 条件判断
        return; // 返回结果
    } // 结束代码块
    let w = (rc.right - rc.left).max(1); // 绑定变量 w
    let h = (rc.bottom - rc.top).max(1); // 绑定变量 h
    if w != session.width || h != session.height { // 条件判断
        session.width = w; // 赋值 session.width
        session.height = h; // 赋值 session.height
        unsafe { // 不安全代码块
            let _ = SetWindowPos( // 绑定变量 _
                HWND(session.hwnd as *mut c_void), // 调用 HWND
                None, // 空选项值
                0, // 执行语句
                0, // 执行语句
                w, // 传入或列举 w
                h, // 传入或列举 h
                SWP_NOACTIVATE | SWP_NOZORDER, // 执行语句
            ); // 执行语句
        } // 结束代码块
        let _ = bind_swapchain(session, true); // 绑定变量 _
    } // 结束代码块
} // 结束代码块

/// 将本地路径转换为百分号编码的 `file:///` URL，供 `IMFMediaEngine::SetSource` 使用。
#[cfg(test)] // 仅测试环境编译
pub(crate) fn video_to_file_url(path: &Path) -> String { // 定义公开函数 video_to_file_url
    url::Url::from_file_path(path) // 字段/参数 url
        .map(|u| u.to_string()) // 映射转换值
        .unwrap_or_else(|_| path.to_string_lossy().to_string()) // 调用方法 unwrap_or_else
} // 结束代码块

/// 判断窗口矩形是否已实质遮盖显示器工作区（≥ 92% 覆盖率或处于最大化状态）。
pub(crate) fn rect_covers_work_area( // 定义公开函数 rect_covers_work_area
    win: (i32, i32, i32, i32), // 字段/参数 win
    work: (i32, i32, i32, i32), // 字段/参数 work
    is_zoomed: bool, // 字段/参数 is_zoomed
) -> bool { // 执行语句
    if is_zoomed { // 条件判断
        return true; // 返回结果
    } // 结束代码块
    let (wl, wt, wr, wb) = win; // 解构绑定变量
    let (ml, mt, mr, mb) = work; // 解构绑定变量
    let work_w = (mr - ml) as i64; // 绑定变量 work_w
    let work_h = (mb - mt) as i64; // 绑定变量 work_h
    if work_w <= 0 || work_h <= 0 { // 条件判断
        return false; // 返回结果
    } // 结束代码块
    let inter_w = (wr.min(mr) - wl.max(ml)).max(0) as i64; // 绑定变量 inter_w
    let inter_h = (wb.min(mb) - wt.max(mt)).max(0) as i64; // 绑定变量 inter_h
    let inter_area = (inter_w * inter_h) as f64; // 绑定变量 inter_area
    let work_area = (work_w * work_h) as f64; // 绑定变量 work_area
    inter_area >= work_area * COVERAGE_RATIO_THRESHOLD // 执行语句
} // 结束代码块

/// 检测所有（或单屏时主）显示器桌面是否被可见非系统窗口完全遮挡。
fn is_desktop_occluded() -> bool { // 定义函数 is_desktop_occluded
    use windows::Win32::Graphics::Gdi::{ // 引入模块 windows::Win32::Graphics::Gdi::
        EnumDisplayMonitors, GetMonitorInfoW, MonitorFromWindow, HDC, HMONITOR, MONITORINFO, // 构造或分支 EnumDisplayMonitors
        MONITOR_DEFAULTTONULL, // 构造或分支 MONITOR_DEFAULTTONULL
    }; // 结束代码块

    struct MonitorEntry { // 定义结构体 MonitorEntry
        handle: isize, // 字段/参数 handle
        work: (i32, i32, i32, i32), // 字段/参数 work
        covered: bool, // 字段/参数 covered
    } // 结束代码块

    unsafe extern "system" fn mon_proc( // 定义函数 mon_proc
        hmon: HMONITOR, // 字段/参数 hmon
        _hdc: HDC, // 字段/参数 _hdc
        _lprc: *mut RECT, // 字段/参数 _lprc
        lparam: LPARAM, // 字段/参数 lparam
    ) -> BOOL { // 执行语句
        let list = &mut *(lparam.0 as *mut Vec<MonitorEntry>); // 绑定变量 list
        let mut mi = MONITORINFO { // 声明可变变量 mi
            cbSize: std::mem::size_of::<MONITORINFO>() as u32, // 执行语句
            ..Default::default() // 链式调用
        }; // 结束代码块
        if GetMonitorInfoW(hmon, &mut mi).as_bool() { // 条件判断
            let r = mi.rcWork; // 绑定变量 r
            list.push(MonitorEntry { // 执行语句
                handle: hmon.0 as isize, // 字段/参数 handle
                work: (r.left, r.top, r.right, r.bottom), // 字段/参数 work
                covered: false, // 字段/参数 covered
            }); // 结束代码块
        } // 结束代码块
        BOOL(1) // 调用 BOOL
    } // 结束代码块

    unsafe extern "system" fn win_proc(hwnd: HWND, lparam: LPARAM) -> BOOL { // 定义函数 win_proc
        let list = &mut *(lparam.0 as *mut Vec<MonitorEntry>); // 绑定变量 list
        if !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() { // 条件判断
            return BOOL(1); // 返回结果
        } // 结束代码块
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32; // 绑定变量 ex
        if (ex & WS_EX_TOOLWINDOW.0) != 0 { // 条件判断
            return BOOL(1); // 返回结果
        } // 结束代码块
        let mut cloaked: u32 = 0; // 声明可变变量 cloaked
        let _ = DwmGetWindowAttribute( // 绑定变量 _
            hwnd, // 传入或列举 hwnd
            DWMWA_CLOAKED, // 构造或分支 DWMWA_CLOAKED
            &mut cloaked as *mut u32 as *mut c_void, // 执行语句
            std::mem::size_of::<u32>() as u32, // 字段/参数 std
        ); // 执行语句
        if cloaked != 0 { // 条件判断
            return BOOL(1); // 返回结果
        } // 结束代码块
        let mut cls_buf = [0u16; 64]; // 声明可变变量 cls_buf
        let cls_len = GetClassNameW(hwnd, &mut cls_buf); // 绑定变量 cls_len
        if cls_len > 0 { // 条件判断
            let cls = String::from_utf16_lossy(&cls_buf[..cls_len as usize]); // 绑定变量 cls
            if matches!( // 条件判断
                cls.as_str(), // 执行语句
                "Progman" // 执行语句
                    | "WorkerW" // 执行语句
                    | "Shell_TrayWnd" // 执行语句
                    | "Shell_SecondaryTrayWnd" // 执行语句
                    | "WallpaperRsLiveHost" // 执行语句
                    | "DummyDWMListenerWindow" // 执行语句
                    | "EdgeUiInputTopWndClass" // 执行语句
            ) { // 执行语句
                return BOOL(1); // 返回结果
            } // 结束代码块
        } // 结束代码块

        let hmon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONULL); // 绑定变量 hmon
        if hmon.0.is_null() { // 条件判断
            return BOOL(1); // 返回结果
        } // 结束代码块
        let Some(entry) = list.iter_mut().find(|m| m.handle == hmon.0 as isize) else { // 绑定变量 Some
            return BOOL(1); // 返回结果
        }; // 结束代码块
        if entry.covered { // 条件判断
            return BOOL(1); // 返回结果
        } // 结束代码块

        let mut rc = RECT::default(); // 声明可变变量 rc
        let got = DwmGetWindowAttribute( // 绑定变量 got
            hwnd, // 传入或列举 hwnd
            DWMWA_EXTENDED_FRAME_BOUNDS, // 构造或分支 DWMWA_EXTENDED_FRAME_BOUNDS
            &mut rc as *mut RECT as *mut c_void, // 执行语句
            std::mem::size_of::<RECT>() as u32, // 字段/参数 std
        ) // 结束代码块
        .is_ok(); // 调用方法 is_ok
        if !got && GetWindowRect(hwnd, &mut rc).is_err() { // 条件判断
            return BOOL(1); // 返回结果
        } // 结束代码块
        let zoomed = IsZoomed(hwnd).as_bool(); // 绑定变量 zoomed
        if rect_covers_work_area((rc.left, rc.top, rc.right, rc.bottom), entry.work, zoomed) { // 条件判断
            entry.covered = true; // 赋值 entry.covered
            if list.iter().all(|m| m.covered) { // 条件判断
                return BOOL(0); // 全部显示器已被覆盖，提前停止枚举
            } // 结束代码块
        } // 结束代码块
        BOOL(1) // 调用 BOOL
    } // 结束代码块

    let mut monitors: Vec<MonitorEntry> = Vec::new(); // 声明可变变量 monitors
    unsafe { // 不安全代码块
        let _ = EnumDisplayMonitors( // 绑定变量 _
            None, // 空选项值
            None, // 空选项值
            Some(mon_proc), // 构造有值选项
            LPARAM(&mut monitors as *mut Vec<MonitorEntry> as isize), // 调用 LPARAM
        ); // 执行语句
        if monitors.is_empty() { // 条件判断
            return false; // 返回结果
        } // 结束代码块
        let _ = EnumWindows( // 绑定变量 _
            Some(win_proc), // 构造有值选项
            LPARAM(&mut monitors as *mut Vec<MonitorEntry> as isize), // 调用 LPARAM
        ); // 执行语句
    } // 结束代码块
    monitors.iter().all(|m| m.covered) // 执行语句
} // 结束代码块

fn utf16_cstr(buf: &[u16]) -> String { // 定义函数 utf16_cstr
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len()); // 绑定变量 end
    String::from_utf16_lossy(&buf[..end]) // 执行语句
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*

    #[test] // 单元测试用例标记
    fn rect_covers_work_area_handles_full_and_partial() { // 定义函数 rect_covers_work_area_handles_full_and_partial
        let work = (0, 0, 1920, 1032); // 绑定变量 work
        assert!(rect_covers_work_area((0, 0, 1920, 1032), work, false)); // 断言校验结果
        assert!(rect_covers_work_area((10, 10, 1900, 1020), work, false)); // 断言校验结果
        assert!(rect_covers_work_area((100, 100, 600, 500), work, true)); // 断言校验结果
        assert!(!rect_covers_work_area((100, 100, 1200, 800), work, false)); // 断言校验结果
        assert!(!rect_covers_work_area((0, 0, 1920, 500), work, false)); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn video_to_file_url_encodes_unicode_and_spaces() { // 定义函数 video_to_file_url_encodes_unicode_and_spaces
        let p = Path::new(r"C:\Users\z\Pictures\网上壁纸库\test video.mp4"); // 绑定变量 p
        let url = video_to_file_url(p); // 绑定变量 url
        assert!( // 断言校验结果
            url.starts_with("file:///C:/Users/z/Pictures/"), // 执行语句
            "got: {url}" // 执行语句
        ); // 执行语句
        assert!(url.contains("%20"), "spaces must be percent-encoded: {url}"); // 断言校验结果
        assert!(url.ends_with(".mp4")); // 断言校验结果
    } // 结束代码块

    /// 端到端冒烟与 GPU 占用采样测试：
    ///   $env:WALLPAPER_TEST_MP4="C:\...\10270.mp4"; $env:WALLPAPER_TEST_GPU="high"; $env:WALLPAPER_TEST_PAUSE="0";（中文说明：测试）
    ///   cargo test --lib mf_live_roundtrip -- --ignored --nocapture（中文说明：测试）
    #[test] // 单元测试用例标记
    #[ignore] // 默认忽略此测试
    fn mf_live_roundtrip() { // 定义函数 mf_live_roundtrip
        let video = std::env::var("WALLPAPER_TEST_MP4") // 绑定变量 video
            .expect("先设置 WALLPAPER_TEST_MP4 指向一个 .mp4 文件"); // 提取结果值
        let gpu = match std::env::var("WALLPAPER_TEST_GPU") // 绑定变量 gpu
            .unwrap_or_else(|_| "high".to_string()) // 调用方法 unwrap_or_else
            .to_ascii_lowercase() // 调用方法 to_ascii_lowercase
            .as_str() // 调用方法 as_str
        { // 开始代码块
            "low" | "igpu" | "power_saving" => LiveGpuMode::PowerSaving, // 匹配分支处理
            "auto" => LiveGpuMode::Auto, // 匹配分支处理
            _ => LiveGpuMode::HighPerformance, // 匹配分支处理
        }; // 结束代码块
        let pause_on_occluded = match std::env::var("WALLPAPER_TEST_PAUSE").as_deref() { // 绑定变量 pause_on_occluded
            Ok("0") | Ok("false") => false, // 返回成功结果
            _ => true, // 匹配分支处理
        }; // 结束代码块
        let secs: u64 = std::env::var("WALLPAPER_TEST_SECS") // 绑定变量 secs
            .ok() // 调用方法 ok
            .and_then(|s| s.parse().ok()) // 映射转换值
            .unwrap_or(6); // 调用方法 unwrap_or

        let path = PathBuf::from(&video); // 绑定变量 path
        assert!(path.is_file(), "视频不存在：{}", path.display()); // 断言校验结果

        set_live_wallpaper(&path, gpu, pause_on_occluded).expect("mf_live set_live_wallpaper 失败"); // 调用 set_live_wallpaper
        let info = runtime_info().expect("runtime_info 应存在"); // 绑定变量 info
        eprintln!( // 输出控制台信息
            "MF_LIVE_READY adapter='{}' format={} gpu={:?} pause_on_occluded={} paused={}", // 执行语句
            info.adapter_name, // 执行语句
            info.pixel_format, // 执行语句
            info.gpu_mode, // 执行语句
            info.pause_on_occluded, // 执行语句
            info.paused_by_occlusion // 执行语句
        ); // 执行语句
        assert_eq!(active_video().as_deref(), Some(path.as_path())); // 断言校验结果

        thread::sleep(Duration::from_secs(secs)); // 字段/参数 thread
        if let Some(after) = runtime_info() { // 模式匹配条件分支
            eprintln!( // 输出控制台信息
                "MF_LIVE_AFTER adapter='{}' format={} paused={}", // 执行语句
                after.adapter_name, after.pixel_format, after.paused_by_occlusion // 执行语句
            ); // 执行语句
        } // 结束代码块
        stop().expect("mf_live stop 失败"); // 调用 stop
        assert!(active_video().is_none(), "停止后 active_video 应为 None"); // 断言校验结果
        eprintln!("MF_LIVE_STOPPED_OK"); // 输出控制台信息
    } // 结束代码块
} // 结束代码块
