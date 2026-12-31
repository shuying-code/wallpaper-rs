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

use crate::infrastructure::config::LiveGpuMode;
use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{HWND, LPARAM, RECT, RPC_E_CHANGED_MODE};
use windows::Win32::Graphics::Direct3D::{
    D3D_DRIVER_TYPE_UNKNOWN, D3D_FEATURE_LEVEL_11_0, D3D_FEATURE_LEVEL_11_1,
};
use windows::Win32::Graphics::Direct3D11::{
    D3D11CreateDevice, ID3D11Device, ID3D11Multithread, D3D11_CREATE_DEVICE_BGRA_SUPPORT,
    D3D11_CREATE_DEVICE_FLAG, D3D11_CREATE_DEVICE_VIDEO_SUPPORT, D3D11_SDK_VERSION,
};
use windows::Win32::Graphics::DirectComposition::{
    DCompositionCreateDevice, IDCompositionDevice, IDCompositionTarget, IDCompositionVisual,
};
use windows::Win32::Graphics::Dwm::{
    DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS,
};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_FORMAT, DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_FORMAT_NV12,
};
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory2, IDXGIAdapter, IDXGIAdapter1, IDXGIDevice, IDXGIFactory6,
    DXGI_CREATE_FACTORY_FLAGS, DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE,
    DXGI_GPU_PREFERENCE_MINIMUM_POWER, DXGI_GPU_PREFERENCE_UNSPECIFIED,
};
use windows::Win32::Media::MediaFoundation::{
    CLSID_MFMediaEngineClassFactory, IMFAttributes, IMFDXGIDeviceManager, IMFMediaEngine,
    IMFMediaEngineClassFactory, IMFMediaEngineEx, IMFMediaEngineNotify, IMFMediaEngineNotify_Impl,
    MFCreateAttributes, MFCreateDXGIDeviceManager, MFCreateFile, MFStartup, MFVideoNormalizedRect,
    MFARGB, MFSTARTUP_NOSOCKET, MF_ACCESSMODE_READ, MF_FILEFLAGS_NONE, MF_MEDIA_ENGINE_CALLBACK,
    MF_MEDIA_ENGINE_DXGI_MANAGER, MF_MEDIA_ENGINE_EVENT_CANPLAY, MF_MEDIA_ENGINE_EVENT_ERROR,
    MF_MEDIA_ENGINE_EVENT_FIRSTFRAMEREADY, MF_MEDIA_ENGINE_EVENT_LOADEDMETADATA,
    MF_MEDIA_ENGINE_VIDEO_OUTPUT_FORMAT, MF_OPENMODE_FAIL_IF_NOT_EXIST, MF_VERSION,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetClassNameW, GetClientRect, GetParent, GetWindowLongPtrW, GetWindowRect,
    IsIconic, IsWindowVisible, IsZoomed, SetWindowPos, GWL_EXSTYLE, SWP_NOACTIVATE, SWP_NOZORDER,
    WS_EX_TOOLWINDOW,
};
use windows_core::{implement, Interface, BOOL, BSTR, PCWSTR};

const WS_EX_NOREDIRECTIONBITMAP: u32 = 0x0020_0000;
const INIT_TIMEOUT: Duration = Duration::from_secs(4);
const OCCLUSION_POLL_INTERVAL: Duration = Duration::from_millis(400);
const WORKER_TICK: Duration = Duration::from_millis(20);
const STOP_JOIN_TIMEOUT: Duration = Duration::from_millis(2500);
const COVERAGE_RATIO_THRESHOLD: f64 = 0.92;

#[derive(Clone, Debug, Default)]
pub struct RuntimeInfo {
    pub active_video: Option<PathBuf>,
    pub gpu_mode: LiveGpuMode,
    pub adapter_name: String,
    pub pixel_format: String,
    pub paused_by_occlusion: bool,
    pub pause_on_occluded: bool,
}

enum Cmd {
    SwitchVideo {
        video: PathBuf,
        reply: Sender<Result<(), String>>,
    },
    SetPauseOnOccluded(bool),
    Stop,
}

struct WorkerHandle {
    tx: Sender<Cmd>,
    gpu_mode: LiveGpuMode,
    alive: Arc<AtomicBool>,
    info: Arc<Mutex<RuntimeInfo>>,
    join: Option<JoinHandle<()>>,
}

static WORKER: Mutex<Option<WorkerHandle>> = Mutex::new(None);
static MF_INIT: OnceLock<Result<(), String>> = OnceLock::new();

fn ensure_mf_startup() -> Result<(), String> {
    MF_INIT
        .get_or_init(|| unsafe {
            MFStartup(MF_VERSION, MFSTARTUP_NOSOCKET).map_err(|e| format!("MFStartup 失败：{e}"))
        })
        .clone()
}

pub fn active_video() -> Option<PathBuf> {
    let guard = WORKER.lock().ok()?;
    let w = guard.as_ref()?;
    if !w.alive.load(Ordering::Acquire) {
        return None;
    }
    let res = w.info.lock().ok()?.active_video.clone();
    res
}

pub fn runtime_info() -> Option<RuntimeInfo> {
    let guard = WORKER.lock().ok()?;
    let w = guard.as_ref()?;
    if !w.alive.load(Ordering::Acquire) {
        return None;
    }
    let res = w.info.lock().ok().map(|g| g.clone());
    res
}

pub fn update_runtime_options(pause_on_occluded: bool) {
    if let Ok(guard) = WORKER.lock() {
        if let Some(w) = guard.as_ref() {
            if w.alive.load(Ordering::Acquire) {
                if let Ok(mut info) = w.info.lock() {
                    info.pause_on_occluded = pause_on_occluded;
                }
                let _ = w.tx.send(Cmd::SetPauseOnOccluded(pause_on_occluded));
            }
        }
    }
}

/// 启动或切换 Media Foundation 动态壁纸播放。
///
/// 若当前工作线程存活且 `gpu` 未变化，则直接复用 D3D11 / DComp / MediaEngine 切换视频；
/// 否则重建工作线程。
pub fn set_live_wallpaper(
    video: &Path,
    gpu: LiveGpuMode,
    pause_on_occluded: bool,
) -> Result<(), String> {
    if !video.is_file() {
        return Err(format!("视频文件不存在：{}", video.display()));
    }
    // 尝试复用现有工作线程
    {
        let reuse_tx = WORKER.lock().ok().and_then(|g| {
            let w = g.as_ref()?;
            if w.alive.load(Ordering::Acquire) && w.gpu_mode == gpu {
                Some(w.tx.clone())
            } else {
                None
            }
        });
        if let Some(tx) = reuse_tx {
            let (rtx, rrx) = mpsc::channel();
            if tx
                .send(Cmd::SwitchVideo {
                    video: video.to_path_buf(),
                    reply: rtx,
                })
                .is_ok()
            {
                if let Ok(res) = rrx.recv_timeout(Duration::from_secs(10)) {
                    let _ = tx.send(Cmd::SetPauseOnOccluded(pause_on_occluded));
                    if res.is_ok() {
                        return Ok(());
                    }
                    // 切换失败则彻底停止并走重建/上层回退
                    let _ = stop();
                    return res;
                }
            }
        }
    }

    stop()?;

    let (cmd_tx, cmd_rx) = mpsc::channel::<Cmd>();
    let (init_tx, init_rx) = mpsc::channel::<Result<(), String>>();
    let alive = Arc::new(AtomicBool::new(true));
    let info = Arc::new(Mutex::new(RuntimeInfo {
        active_video: Some(video.to_path_buf()),
        gpu_mode: gpu,
        adapter_name: String::new(),
        pixel_format: String::new(),
        paused_by_occlusion: false,
        pause_on_occluded,
    }));

    let video_owned = video.to_path_buf();
    let alive_thread = alive.clone();
    let info_thread = info.clone();
    let join = thread::Builder::new()
        .name("mf-live-wall".to_string())
        .spawn(move || {
            worker_main(
                video_owned,
                gpu,
                pause_on_occluded,
                cmd_rx,
                init_tx,
                alive_thread,
                info_thread,
            );
        })
        .map_err(|e| format!("启动 Media Foundation 工作线程失败：{e}"))?;

    match init_rx.recv_timeout(Duration::from_secs(12)) {
        Ok(Ok(())) => {
            if let Ok(mut guard) = WORKER.lock() {
                *guard = Some(WorkerHandle {
                    tx: cmd_tx,
                    gpu_mode: gpu,
                    alive,
                    info,
                    join: Some(join),
                });
            }
            Ok(())
        }
        Ok(Err(e)) => {
            let _ = cmd_tx.send(Cmd::Stop);
            join_bounded(join, STOP_JOIN_TIMEOUT);
            Err(e)
        }
        Err(_) => {
            let _ = cmd_tx.send(Cmd::Stop);
            alive.store(false, Ordering::Release);
            join_bounded(join, Duration::from_millis(500));
            Err("Media Foundation 初始化超时".to_string())
        }
    }
}

/// 停止 Media Foundation 动态壁纸并等待工作线程有界退出。
pub fn stop() -> Result<(), String> {
    let handle = {
        let mut guard = WORKER
            .lock()
            .map_err(|_| "动态壁纸状态锁失效".to_string())?;
        guard.take()
    };
    if let Some(mut h) = handle {
        let _ = h.tx.send(Cmd::Stop);
        if let Some(join) = h.join.take() {
            join_bounded(join, STOP_JOIN_TIMEOUT);
        }
    }
    Ok(())
}

fn join_bounded(join: JoinHandle<()>, timeout: Duration) {
    let deadline = Instant::now() + timeout;
    while !join.is_finished() && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(15));
    }
    if join.is_finished() {
        let _ = join.join();
    }
}

#[implement(IMFMediaEngineNotify)]
struct NotifyCallback {
    tx: Sender<(u32, usize, u32)>,
}

impl IMFMediaEngineNotify_Impl for NotifyCallback_Impl {
    fn EventNotify(&self, event: u32, param1: usize, param2: u32) -> windows_core::Result<()> {
        let _ = self.tx.send((event, param1, param2));
        Ok(())
    }
}

struct MfSession {
    hwnd: isize,
    _d3d_device: ID3D11Device,
    _dxgi_manager: IMFDXGIDeviceManager,
    dcomp_device: IDCompositionDevice,
    _dcomp_target: IDCompositionTarget,
    visual: IDCompositionVisual,
    engine: IMFMediaEngine,
    engine_ex: IMFMediaEngineEx,
    event_rx: Receiver<(u32, usize, u32)>,
    pixel_format: &'static str,
    adapter_name: String,
    width: i32,
    height: i32,
    bound_handle: usize,
    owns_hwnd: bool,
}

impl Drop for MfSession {
    fn drop(&mut self) {
        unsafe {
            let _ = self.engine.Pause();
            let _ = self.engine.Shutdown();
            let _ = self.visual.SetContent(None::<&windows_core::IUnknown>);
            let _ = self.dcomp_device.Commit();
            if self.owns_hwnd {
                super::livewall::destroy_host_window(self.hwnd);
            }
        }
    }
}

fn worker_main(
    initial_video: PathBuf,
    gpu: LiveGpuMode,
    mut pause_on_occluded: bool,
    cmd_rx: Receiver<Cmd>,
    init_tx: Sender<Result<(), String>>,
    alive: Arc<AtomicBool>,
    info: Arc<Mutex<RuntimeInfo>>,
) {
    struct AliveGuard(Arc<AtomicBool>);
    impl Drop for AliveGuard {
        fn drop(&mut self) {
            self.0.store(false, Ordering::Release);
        }
    }
    let _alive_guard = AliveGuard(alive);

    // 1. 初始化 COM (MTA) 与 Media Foundation
    unsafe {
        let hr = CoInitializeEx(None, COINIT_MULTITHREADED);
        if hr.is_err() && hr != RPC_E_CHANGED_MODE {
            let _ = init_tx.send(Err(format!("CoInitializeEx 失败：{hr:?}")));
            return;
        }
    }
    if let Err(e) = ensure_mf_startup() {
        let _ = init_tx.send(Err(e));
        return;
    }

    // 2. 创建宿主窗口 + D3D11 + DComp + MediaEngine（先 NV12，失败回退 BGRA8）
    let mut session = match create_session(&initial_video, gpu, pause_on_occluded) {
        Ok(s) => s,
        Err(e) => {
            let _ = init_tx.send(Err(e));
            return;
        }
    };

    let mut paused_by_occlusion = pause_on_occluded && is_desktop_occluded();
    if paused_by_occlusion {
        unsafe {
            let _ = session.engine.Pause();
        }
    }

    if let Ok(mut st) = info.lock() {
        st.active_video = Some(initial_video.clone());
        st.adapter_name = session.adapter_name.clone();
        st.pixel_format = session.pixel_format.to_string();
        st.paused_by_occlusion = paused_by_occlusion;
        st.pause_on_occluded = pause_on_occluded;
    }

    crate::application::service::report::note(&format!(
        "Media Foundation 动态壁纸已启动：adapter={}, format={}, paused={}",
        session.adapter_name, session.pixel_format, paused_by_occlusion
    ));

    let _ = init_tx.send(Ok(()));

    let mut last_poll = Instant::now();
    let mut current_video = initial_video;

    loop {
        crate::infrastructure::platform::power::pump_thread_messages();

        // 处理控制命令
        let mut should_exit = false;
        while let Ok(cmd) = cmd_rx.try_recv() {
            match cmd {
                Cmd::Stop => {
                    should_exit = true;
                    break;
                }
                Cmd::SetPauseOnOccluded(enabled) => {
                    pause_on_occluded = enabled;
                    if let Ok(mut st) = info.lock() {
                        st.pause_on_occluded = enabled;
                    }
                    if !enabled && paused_by_occlusion {
                        paused_by_occlusion = false;
                        unsafe {
                            let _ = session.engine.Play();
                        }
                        if let Ok(mut st) = info.lock() {
                            st.paused_by_occlusion = false;
                        }
                    }
                }
                Cmd::SwitchVideo { video, reply } => {
                    match switch_video(&mut session, &video, paused_by_occlusion) {
                        Ok(()) => {
                            current_video = video.clone();
                            if let Ok(mut st) = info.lock() {
                                st.active_video = Some(video);
                            }
                            let _ = reply.send(Ok(()));
                        }
                        Err(e) => {
                            let _ = reply.send(Err(e));
                            should_exit = true;
                            break;
                        }
                    }
                }
            }
        }
        if should_exit {
            break;
        }

        // 处理 MediaEngine 异步事件（尺寸/首帧到达时确保 swapchain 已绑定到 Visual）
        while let Ok((ev, p1, p2)) = session.event_rx.try_recv() {
            if ev == MF_MEDIA_ENGINE_EVENT_LOADEDMETADATA.0 as u32
                || ev == MF_MEDIA_ENGINE_EVENT_CANPLAY.0 as u32
                || ev == MF_MEDIA_ENGINE_EVENT_FIRSTFRAMEREADY.0 as u32
            {
                let _ = bind_swapchain(&mut session, false);
            } else if ev == MF_MEDIA_ENGINE_EVENT_ERROR.0 as u32 {
                crate::application::service::report::note(&format!(
                    "Media Foundation 播放错误（{}）：err={}, hr=0x{p2:08x}",
                    current_video.display(),
                    p1
                ));
            }
        }

        // 定期检测桌面尺寸变化与遮挡状态
        if last_poll.elapsed() >= OCCLUSION_POLL_INTERVAL {
            last_poll = Instant::now();
            sync_host_size(&mut session);

            if pause_on_occluded {
                let occluded = is_desktop_occluded();
                if occluded != paused_by_occlusion {
                    paused_by_occlusion = occluded;
                    unsafe {
                        if occluded {
                            let _ = session.engine.Pause();
                        } else {
                            let _ = session.engine.Play();
                        }
                    }
                    if let Ok(mut st) = info.lock() {
                        st.paused_by_occlusion = occluded;
                    }
                }
            }
        }

        thread::sleep(WORKER_TICK);
    }

    drop(session);
    if let Ok(mut st) = info.lock() {
        st.active_video = None;
        st.paused_by_occlusion = false;
    }
}

fn create_session(
    video: &Path,
    gpu: LiveGpuMode,
    pause_on_occluded: bool,
) -> Result<MfSession, String> {
    let hwnd = unsafe { super::livewall::create_host_window_ex(WS_EX_NOREDIRECTIONBITMAP)? };
    let (width, height) = host_size(hwnd);

    let (d3d_device, adapter_name) = match create_d3d11_for_gpu(gpu) {
        Ok(v) => v,
        Err(e) => {
            unsafe { super::livewall::destroy_host_window(hwnd) };
            return Err(e);
        }
    };

    let init_res = (|| -> Result<MfSession, String> {
        let mt: ID3D11Multithread = d3d_device
            .cast()
            .map_err(|e| format!("获取 ID3D11Multithread 失败：{e}"))?;
        unsafe {
            let _ = mt.SetMultithreadProtected(true);
        }

        let mut reset_token: u32 = 0;
        let mut dxgi_manager: Option<IMFDXGIDeviceManager> = None;
        unsafe {
            MFCreateDXGIDeviceManager(&mut reset_token, &mut dxgi_manager)
                .map_err(|e| format!("MFCreateDXGIDeviceManager 失败：{e}"))?;
        }
        let dxgi_manager = dxgi_manager.ok_or_else(|| "IMFDXGIDeviceManager 为空".to_string())?;
        unsafe {
            dxgi_manager
                .ResetDevice(&d3d_device, reset_token)
                .map_err(|e| format!("IMFDXGIDeviceManager::ResetDevice 失败：{e}"))?;
        }

        let dxgi_device: IDXGIDevice = d3d_device
            .cast()
            .map_err(|e| format!("获取 IDXGIDevice 失败：{e}"))?;
        let dcomp_device: IDCompositionDevice = unsafe {
            DCompositionCreateDevice(&dxgi_device)
                .or_else(|_| DCompositionCreateDevice(None::<&IDXGIDevice>))
                .map_err(|e| format!("DCompositionCreateDevice 失败：{e}"))?
        };
        let dcomp_target = unsafe {
            dcomp_device
                .CreateTargetForHwnd(HWND(hwnd as *mut c_void), false)
                .map_err(|e| format!("IDCompositionDevice::CreateTargetForHwnd 失败：{e}"))?
        };
        let visual = unsafe {
            dcomp_device
                .CreateVisual()
                .map_err(|e| format!("IDCompositionDevice::CreateVisual 失败：{e}"))?
        };
        unsafe {
            dcomp_target
                .SetRoot(&visual)
                .map_err(|e| format!("IDCompositionTarget::SetRoot 失败：{e}"))?;
            dcomp_device
                .Commit()
                .map_err(|e| format!("IDCompositionDevice::Commit 失败：{e}"))?;
        }

        let mut last_err = String::new();
        for (fmt, fmt_label) in [
            (DXGI_FORMAT_NV12, "NV12"),
            (DXGI_FORMAT_B8G8R8A8_UNORM, "BGRA8"),
        ] {
            match build_engine(
                hwnd,
                width,
                height,
                &d3d_device,
                &dxgi_manager,
                &dcomp_device,
                &dcomp_target,
                &visual,
                &adapter_name,
                fmt,
                fmt_label,
                video,
                pause_on_occluded,
            ) {
                Ok(session) => return Ok(session),
                Err(e) => {
                    crate::application::service::report::note(&format!(
                        "Media Foundation 格式 {fmt_label} 初始化失败：{e}"
                    ));
                    last_err = e;
                }
            }
        }
        Err(last_err)
    })();

    if init_res.is_err() {
        unsafe { super::livewall::destroy_host_window(hwnd) };
    }
    init_res
}

#[allow(clippy::too_many_arguments)]
fn build_engine(
    hwnd: isize,
    width: i32,
    height: i32,
    d3d_device: &ID3D11Device,
    dxgi_manager: &IMFDXGIDeviceManager,
    dcomp_device: &IDCompositionDevice,
    dcomp_target: &IDCompositionTarget,
    visual: &IDCompositionVisual,
    adapter_name: &str,
    fmt: DXGI_FORMAT,
    fmt_label: &'static str,
    video: &Path,
    pause_on_occluded: bool,
) -> Result<MfSession, String> {
    let (event_tx, event_rx) = mpsc::channel();
    let notify: IMFMediaEngineNotify = NotifyCallback { tx: event_tx }.into();

    let mut attrs: Option<IMFAttributes> = None;
    unsafe {
        MFCreateAttributes(&mut attrs, 4).map_err(|e| format!("MFCreateAttributes 失败：{e}"))?;
    }
    let attrs = attrs.ok_or_else(|| "IMFAttributes 为空".to_string())?;
    unsafe {
        attrs
            .SetUnknown(&MF_MEDIA_ENGINE_CALLBACK, &notify)
            .map_err(|e| format!("设置 MF_MEDIA_ENGINE_CALLBACK 失败：{e}"))?;
        attrs
            .SetUnknown(&MF_MEDIA_ENGINE_DXGI_MANAGER, dxgi_manager)
            .map_err(|e| format!("设置 MF_MEDIA_ENGINE_DXGI_MANAGER 失败：{e}"))?;
        attrs
            .SetUINT32(&MF_MEDIA_ENGINE_VIDEO_OUTPUT_FORMAT, fmt.0 as u32)
            .map_err(|e| format!("设置 MF_MEDIA_ENGINE_VIDEO_OUTPUT_FORMAT 失败：{e}"))?;
    }

    let factory: IMFMediaEngineClassFactory = unsafe {
        CoCreateInstance(&CLSID_MFMediaEngineClassFactory, None, CLSCTX_INPROC_SERVER)
            .map_err(|e| format!("创建 IMFMediaEngineClassFactory 失败：{e}"))?
    };
    let engine: IMFMediaEngine = unsafe {
        factory
            .CreateInstance(0, &attrs)
            .map_err(|e| format!("IMFMediaEngineClassFactory::CreateInstance 失败：{e}"))?
    };
    let engine_ex: IMFMediaEngineEx = engine
        .cast()
        .map_err(|e| format!("获取 IMFMediaEngineEx 失败：{e}"))?;

    unsafe {
        engine_ex
            .EnableWindowlessSwapchainMode(true)
            .map_err(|e| format!("EnableWindowlessSwapchainMode 失败：{e}"))?;
        let _ = engine.SetMuted(true);
        let _ = engine.SetLoop(true);
    }

    let mut session = MfSession {
        hwnd,
        _d3d_device: d3d_device.clone(),
        _dxgi_manager: dxgi_manager.clone(),
        dcomp_device: dcomp_device.clone(),
        _dcomp_target: dcomp_target.clone(),
        visual: visual.clone(),
        engine,
        engine_ex,
        event_rx,
        pixel_format: fmt_label,
        adapter_name: adapter_name.to_string(),
        width,
        height,
        bound_handle: 0,
        owns_hwnd: false,
    };

    set_video_source(&session.engine_ex, video)?;
    wait_and_bind(&mut session, !pause_on_occluded)?;
    session.owns_hwnd = true;
    Ok(session)
}

fn switch_video(
    session: &mut MfSession,
    video: &Path,
    paused_by_occlusion: bool,
) -> Result<(), String> {
    unsafe {
        let _ = session.engine.Pause();
    }
    set_video_source(&session.engine_ex, video)?;
    wait_and_bind(session, !paused_by_occlusion)
}

/// 用 `MFCreateFile` + `SetSourceFromByteStream` 打开本地视频，避免 `file:///`
/// URL 在中文/空格路径下触发 `ERROR_PATH_NOT_FOUND (0x80070003)`。
fn set_video_source(engine_ex: &IMFMediaEngineEx, video: &Path) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;
    let wide: Vec<u16> = video
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let stream = unsafe {
        MFCreateFile(
            MF_ACCESSMODE_READ,
            MF_OPENMODE_FAIL_IF_NOT_EXIST,
            MF_FILEFLAGS_NONE,
            PCWSTR(wide.as_ptr()),
        )
        .map_err(|e| format!("MFCreateFile({}) 失败：{e}", video.display()))?
    };
    let hint = video.to_string_lossy();
    unsafe {
        engine_ex
            .SetSourceFromByteStream(&stream, &BSTR::from(hint.as_ref()))
            .map_err(|e| format!("SetSourceFromByteStream 失败：{e}"))?;
    }
    Ok(())
}

fn wait_and_bind(session: &mut MfSession, auto_play: bool) -> Result<(), String> {
    let deadline = Instant::now() + INIT_TIMEOUT;
    let mut ready = false;
    while Instant::now() < deadline {
        crate::infrastructure::platform::power::pump_thread_messages();
        while let Ok((ev, p1, p2)) = session.event_rx.try_recv() {
            if ev == MF_MEDIA_ENGINE_EVENT_ERROR.0 as u32 {
                return Err(format!("MediaEngine 错误：code={p1}, hr=0x{p2:08x}"));
            }
            if ev == MF_MEDIA_ENGINE_EVENT_LOADEDMETADATA.0 as u32
                || ev == MF_MEDIA_ENGINE_EVENT_CANPLAY.0 as u32
                || ev == MF_MEDIA_ENGINE_EVENT_FIRSTFRAMEREADY.0 as u32
            {
                ready = true;
            }
        }
        if ready {
            break;
        }
        thread::sleep(Duration::from_millis(15));
    }

    if !ready {
        return Err("等待视频元数据超时（可能为不支持的编码格式）".to_string());
    }

    bind_swapchain(session, true)?;
    if auto_play {
        unsafe {
            session
                .engine
                .Play()
                .map_err(|e| format!("IMFMediaEngine::Play 失败：{e}"))?;
        }
    }
    Ok(())
}

fn bind_swapchain(session: &mut MfSession, force_update: bool) -> Result<(), String> {
    let src = MFVideoNormalizedRect {
        left: 0.0,
        top: 0.0,
        right: 1.0,
        bottom: 1.0,
    };
    let dst = RECT {
        left: 0,
        top: 0,
        right: session.width.max(1),
        bottom: session.height.max(1),
    };
    let border = MFARGB {
        rgbBlue: 0,
        rgbGreen: 0,
        rgbRed: 0,
        rgbAlpha: 255,
    };
    if force_update {
        unsafe {
            session
                .engine_ex
                .UpdateVideoStream(Some(&src), Some(&dst), Some(&border))
                .map_err(|e| format!("UpdateVideoStream 失败：{e}"))?;
        }
    }

    let handle = unsafe {
        session
            .engine_ex
            .GetVideoSwapchainHandle()
            .map_err(|e| format!("GetVideoSwapchainHandle 失败：{e}"))?
    };
    if !handle.is_invalid() {
        let raw = handle.0 as usize;
        if force_update || raw != session.bound_handle {
            unsafe {
                // 注意：不要对 GetVideoSwapchainHandle 返回的句柄调用 CloseHandle，
                // 其所有权归 IMFMediaEngineEx。
                let surface = session
                    .dcomp_device
                    .CreateSurfaceFromHandle(handle)
                    .map_err(|e| format!("CreateSurfaceFromHandle 失败：{e}"))?;
                session
                    .visual
                    .SetContent(&surface)
                    .map_err(|e| format!("IDCompositionVisual::SetContent 失败：{e}"))?;
                session
                    .dcomp_device
                    .Commit()
                    .map_err(|e| format!("IDCompositionDevice::Commit 失败：{e}"))?;
            }
            session.bound_handle = raw;
        }
    }
    Ok(())
}

fn create_d3d11_for_gpu(gpu: LiveGpuMode) -> Result<(ID3D11Device, String), String> {
    let factory: IDXGIFactory6 = unsafe {
        CreateDXGIFactory2(DXGI_CREATE_FACTORY_FLAGS(0))
            .map_err(|e| format!("CreateDXGIFactory2 失败：{e}"))?
    };
    let pref = match gpu {
        LiveGpuMode::HighPerformance => DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE,
        LiveGpuMode::PowerSaving => DXGI_GPU_PREFERENCE_MINIMUM_POWER,
        LiveGpuMode::Auto => DXGI_GPU_PREFERENCE_UNSPECIFIED,
    };
    let adapter1: IDXGIAdapter1 = unsafe {
        factory
            .EnumAdapterByGpuPreference(0, pref)
            .map_err(|e| format!("EnumAdapterByGpuPreference 失败：{e}"))?
    };
    let adapter_name = unsafe {
        adapter1
            .GetDesc1()
            .map(|d| utf16_cstr(&d.Description))
            .unwrap_or_else(|_| "未知显卡".to_string())
    };
    let adapter: IDXGIAdapter = adapter1
        .cast()
        .map_err(|e| format!("转换 IDXGIAdapter 失败：{e}"))?;

    let levels = [D3D_FEATURE_LEVEL_11_1, D3D_FEATURE_LEVEL_11_0];
    let try_create = |flags: D3D11_CREATE_DEVICE_FLAG| -> windows_core::Result<ID3D11Device> {
        let mut device: Option<ID3D11Device> = None;
        unsafe {
            // 指定 adapter 时驱动类型必须是 D3D_DRIVER_TYPE_UNKNOWN。
            D3D11CreateDevice(
                &adapter,
                D3D_DRIVER_TYPE_UNKNOWN,
                Default::default(),
                flags,
                Some(&levels),
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                None,
            )?;
        }
        device.ok_or_else(|| windows_core::Error::from_hresult(windows_core::HRESULT(-1)))
    };

    let device = try_create(D3D11_CREATE_DEVICE_BGRA_SUPPORT | D3D11_CREATE_DEVICE_VIDEO_SUPPORT)
        .or_else(|_| try_create(D3D11_CREATE_DEVICE_BGRA_SUPPORT))
        .map_err(|e| format!("D3D11CreateDevice({adapter_name}) 失败：{e}"))?;
    Ok((device, adapter_name))
}

fn host_size(hwnd: isize) -> (i32, i32) {
    let mut rc = RECT::default();
    unsafe {
        if GetClientRect(HWND(hwnd as *mut c_void), &mut rc).is_ok() {
            let w = (rc.right - rc.left).max(1);
            let h = (rc.bottom - rc.top).max(1);
            return (w, h);
        }
    }
    (1920, 1080)
}

fn sync_host_size(session: &mut MfSession) {
    let parent = unsafe { GetParent(HWND(session.hwnd as *mut c_void)) };
    let Ok(parent) = parent else {
        return;
    };
    if parent.0.is_null() {
        return;
    }
    let mut rc = RECT::default();
    if unsafe { GetClientRect(parent, &mut rc) }.is_err() {
        return;
    }
    let w = (rc.right - rc.left).max(1);
    let h = (rc.bottom - rc.top).max(1);
    if w != session.width || h != session.height {
        session.width = w;
        session.height = h;
        unsafe {
            let _ = SetWindowPos(
                HWND(session.hwnd as *mut c_void),
                None,
                0,
                0,
                w,
                h,
                SWP_NOACTIVATE | SWP_NOZORDER,
            );
        }
        let _ = bind_swapchain(session, true);
    }
}

/// 将本地路径转换为百分号编码的 `file:///` URL，供 `IMFMediaEngine::SetSource` 使用。
#[cfg(test)]
pub(crate) fn video_to_file_url(path: &Path) -> String {
    url::Url::from_file_path(path)
        .map(|u| u.to_string())
        .unwrap_or_else(|_| path.to_string_lossy().to_string())
}

/// 判断窗口矩形是否已实质遮盖显示器工作区（≥ 92% 覆盖率或处于最大化状态）。
pub(crate) fn rect_covers_work_area(
    win: (i32, i32, i32, i32),
    work: (i32, i32, i32, i32),
    is_zoomed: bool,
) -> bool {
    if is_zoomed {
        return true;
    }
    let (wl, wt, wr, wb) = win;
    let (ml, mt, mr, mb) = work;
    let work_w = (mr - ml) as i64;
    let work_h = (mb - mt) as i64;
    if work_w <= 0 || work_h <= 0 {
        return false;
    }
    let inter_w = (wr.min(mr) - wl.max(ml)).max(0) as i64;
    let inter_h = (wb.min(mb) - wt.max(mt)).max(0) as i64;
    let inter_area = (inter_w * inter_h) as f64;
    let work_area = (work_w * work_h) as f64;
    inter_area >= work_area * COVERAGE_RATIO_THRESHOLD
}

/// 检测所有（或单屏时主）显示器桌面是否被可见非系统窗口完全遮挡。
fn is_desktop_occluded() -> bool {
    use windows::Win32::Graphics::Gdi::{
        EnumDisplayMonitors, GetMonitorInfoW, MonitorFromWindow, HDC, HMONITOR, MONITORINFO,
        MONITOR_DEFAULTTONULL,
    };

    struct MonitorEntry {
        handle: isize,
        work: (i32, i32, i32, i32),
        covered: bool,
    }

    unsafe extern "system" fn mon_proc(
        hmon: HMONITOR,
        _hdc: HDC,
        _lprc: *mut RECT,
        lparam: LPARAM,
    ) -> BOOL {
        let list = &mut *(lparam.0 as *mut Vec<MonitorEntry>);
        let mut mi = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(hmon, &mut mi).as_bool() {
            let r = mi.rcWork;
            list.push(MonitorEntry {
                handle: hmon.0 as isize,
                work: (r.left, r.top, r.right, r.bottom),
                covered: false,
            });
        }
        BOOL(1)
    }

    unsafe extern "system" fn win_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let list = &mut *(lparam.0 as *mut Vec<MonitorEntry>);
        if !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() {
            return BOOL(1);
        }
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
        if (ex & WS_EX_TOOLWINDOW.0) != 0 {
            return BOOL(1);
        }
        let mut cloaked: u32 = 0;
        let _ = DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED,
            &mut cloaked as *mut u32 as *mut c_void,
            std::mem::size_of::<u32>() as u32,
        );
        if cloaked != 0 {
            return BOOL(1);
        }
        let mut cls_buf = [0u16; 64];
        let cls_len = GetClassNameW(hwnd, &mut cls_buf);
        if cls_len > 0 {
            let cls = String::from_utf16_lossy(&cls_buf[..cls_len as usize]);
            if matches!(
                cls.as_str(),
                "Progman"
                    | "WorkerW"
                    | "Shell_TrayWnd"
                    | "Shell_SecondaryTrayWnd"
                    | "WallpaperRsLiveHost"
                    | "DummyDWMListenerWindow"
                    | "EdgeUiInputTopWndClass"
            ) {
                return BOOL(1);
            }
        }

        let hmon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONULL);
        if hmon.0.is_null() {
            return BOOL(1);
        }
        let Some(entry) = list.iter_mut().find(|m| m.handle == hmon.0 as isize) else {
            return BOOL(1);
        };
        if entry.covered {
            return BOOL(1);
        }

        let mut rc = RECT::default();
        let got = DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            &mut rc as *mut RECT as *mut c_void,
            std::mem::size_of::<RECT>() as u32,
        )
        .is_ok();
        if !got && GetWindowRect(hwnd, &mut rc).is_err() {
            return BOOL(1);
        }
        let zoomed = IsZoomed(hwnd).as_bool();
        if rect_covers_work_area((rc.left, rc.top, rc.right, rc.bottom), entry.work, zoomed) {
            entry.covered = true;
            if list.iter().all(|m| m.covered) {
                return BOOL(0); // 全部显示器已被覆盖，提前停止枚举
            }
        }
        BOOL(1)
    }

    let mut monitors: Vec<MonitorEntry> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(
            None,
            None,
            Some(mon_proc),
            LPARAM(&mut monitors as *mut Vec<MonitorEntry> as isize),
        );
        if monitors.is_empty() {
            return false;
        }
        let _ = EnumWindows(
            Some(win_proc),
            LPARAM(&mut monitors as *mut Vec<MonitorEntry> as isize),
        );
    }
    monitors.iter().all(|m| m.covered)
}

fn utf16_cstr(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rect_covers_work_area_handles_full_and_partial() {
        let work = (0, 0, 1920, 1032);
        assert!(rect_covers_work_area((0, 0, 1920, 1032), work, false));
        assert!(rect_covers_work_area((10, 10, 1900, 1020), work, false));
        assert!(rect_covers_work_area((100, 100, 600, 500), work, true));
        assert!(!rect_covers_work_area((100, 100, 1200, 800), work, false));
        assert!(!rect_covers_work_area((0, 0, 1920, 500), work, false));
    }

    #[test]
    fn video_to_file_url_encodes_unicode_and_spaces() {
        let p = Path::new(r"C:\Users\z\Pictures\网上壁纸库\test video.mp4");
        let url = video_to_file_url(p);
        assert!(
            url.starts_with("file:///C:/Users/z/Pictures/"),
            "got: {url}"
        );
        assert!(url.contains("%20"), "spaces must be percent-encoded: {url}");
        assert!(url.ends_with(".mp4"));
    }

    /// 端到端冒烟与 GPU 占用采样测试：
    ///   $env:WALLPAPER_TEST_MP4="C:\...\10270.mp4"; $env:WALLPAPER_TEST_GPU="high"; $env:WALLPAPER_TEST_PAUSE="0";
    ///   cargo test --lib mf_live_roundtrip -- --ignored --nocapture
    #[test]
    #[ignore]
    fn mf_live_roundtrip() {
        let video = std::env::var("WALLPAPER_TEST_MP4")
            .expect("先设置 WALLPAPER_TEST_MP4 指向一个 .mp4 文件");
        let gpu = match std::env::var("WALLPAPER_TEST_GPU")
            .unwrap_or_else(|_| "high".to_string())
            .to_ascii_lowercase()
            .as_str()
        {
            "low" | "igpu" | "power_saving" => LiveGpuMode::PowerSaving,
            "auto" => LiveGpuMode::Auto,
            _ => LiveGpuMode::HighPerformance,
        };
        let pause_on_occluded = match std::env::var("WALLPAPER_TEST_PAUSE").as_deref() {
            Ok("0") | Ok("false") => false,
            _ => true,
        };
        let secs: u64 = std::env::var("WALLPAPER_TEST_SECS")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(6);

        let path = PathBuf::from(&video);
        assert!(path.is_file(), "视频不存在：{}", path.display());

        set_live_wallpaper(&path, gpu, pause_on_occluded).expect("mf_live set_live_wallpaper 失败");
        let info = runtime_info().expect("runtime_info 应存在");
        eprintln!(
            "MF_LIVE_READY adapter='{}' format={} gpu={:?} pause_on_occluded={} paused={}",
            info.adapter_name,
            info.pixel_format,
            info.gpu_mode,
            info.pause_on_occluded,
            info.paused_by_occlusion
        );
        assert_eq!(active_video().as_deref(), Some(path.as_path()));

        thread::sleep(Duration::from_secs(secs));
        if let Some(after) = runtime_info() {
            eprintln!(
                "MF_LIVE_AFTER adapter='{}' format={} paused={}",
                after.adapter_name, after.pixel_format, after.paused_by_occlusion
            );
        }
        stop().expect("mf_live stop 失败");
        assert!(active_video().is_none(), "停止后 active_video 应为 None");
        eprintln!("MF_LIVE_STOPPED_OK");
    }
}
