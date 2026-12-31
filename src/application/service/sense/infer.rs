//! 人脸模型推理后端。
//!
//! Windows 上优先使用 ONNX Runtime 的 DirectML Execution Provider，同一份
//! 代码即可调用 NVIDIA / AMD / Intel 的 DirectX 12 GPU；DirectML 初始化、
//! 建会话或首次推理失败时回退到纯 Rust 的 tract CPU，保证摄像头线程不会因
//! 显卡驱动、虚拟机或远程桌面环境直接退出。其他平台继续使用 CPU。

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
#[cfg(windows)]
use std::time::{Duration, Instant};
use tract_onnx::prelude::*;

/// 实际用于人脸推理的计算后端。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComputeBackend {
    DirectMl,
    Cpu,
}

impl ComputeBackend {
    pub fn label(self) -> &'static str {
        match self {
            ComputeBackend::DirectMl => "DirectML GPU",
            ComputeBackend::Cpu => "CPU",
        }
    }
}

enum SessionImpl {
    Tract(Arc<TypedRunnableModel>),
    #[cfg(windows)]
    DirectMl(ort::session::Session),
}

enum ModelSource {
    Static(&'static [u8]),
    File(PathBuf),
    #[cfg(test)]
    None,
}

impl ModelSource {
    fn load(&self) -> Result<Vec<u8>, String> {
        match self {
            ModelSource::Static(bytes) => Ok(bytes.to_vec()),
            ModelSource::File(path) => {
                std::fs::read(path).map_err(|e| format!("重新读取模型失败：{e}"))
            }
            #[cfg(test)]
            ModelSource::None => Err("模型来源不可用，无法回退 CPU".to_string()),
        }
    }
}

/// 一个只接受单输入、可返回多输出的 ONNX 会话。
///
/// 人脸链路里的 YuNet 固定输入 `[1,3,640,640]` 并返回 12 个输出，
/// SFace / ArcFace 固定输入 `[1,3,112,112]` 并返回 1 个特征输出。
/// 固定 shape 正好符合 DirectML EP 的性能建议。
pub struct InferenceSession {
    inner: SessionImpl,
    backend: ComputeBackend,
    fallback_reason: Option<String>,
    source: ModelSource,
}

impl InferenceSession {
    /// 加载模型并优先尝试 DirectML；失败时自动回退到 CPU。
    #[cfg(test)]
    pub fn from_bytes(bytes: &[u8], model_name: &str) -> Result<Self, String> {
        Self::build(bytes, model_name, ModelSource::None)
    }

    /// 从编译进可执行文件的内嵌模型加载，并保留运行时回退所需的源数据。
    pub fn from_static(bytes: &'static [u8], model_name: &str) -> Result<Self, String> {
        Self::build(bytes, model_name, ModelSource::Static(bytes))
    }

    /// 从本地模型文件加载，并保留路径以便 DirectML 运行失败时重建 CPU 会话。
    pub fn from_file(path: &Path, model_name: &str) -> Result<Self, String> {
        let bytes = std::fs::read(path).map_err(|e| format!("读取{model_name}失败：{e}"))?;
        Self::build(&bytes, model_name, ModelSource::File(path.to_path_buf()))
    }

    fn build(bytes: &[u8], model_name: &str, source: ModelSource) -> Result<Self, String> {
        #[cfg(windows)]
        {
            match load_directml(bytes) {
                Ok(session) => {
                    return Ok(Self {
                        inner: SessionImpl::DirectMl(session),
                        backend: ComputeBackend::DirectMl,
                        fallback_reason: None,
                        source,
                    });
                }
                Err(gpu_error) => match load_tract(bytes) {
                    Ok(model) => Ok(Self {
                        inner: SessionImpl::Tract(model),
                        backend: ComputeBackend::Cpu,
                        fallback_reason: Some(gpu_error),
                        source,
                    }),
                    Err(cpu_error) => Err(format!(
                        "{model_name}加载失败；DirectML：{gpu_error}；CPU：{cpu_error}"
                    )),
                },
            }
        }

        #[cfg(not(windows))]
        {
            let model = load_tract(bytes).map_err(|e| format!("{model_name}加载失败：{e}"))?;
            Ok(Self {
                inner: SessionImpl::Tract(model),
                backend: ComputeBackend::Cpu,
                fallback_reason: None,
                source,
            })
        }
    }

    #[cfg(test)]
    pub fn from_bytes_cpu(bytes: &[u8], model_name: &str) -> Result<Self, String> {
        let model = load_tract(bytes).map_err(|e| format!("{model_name}加载失败：{e}"))?;
        Ok(Self {
            inner: SessionImpl::Tract(model),
            backend: ComputeBackend::Cpu,
            fallback_reason: None,
            source: ModelSource::None,
        })
    }

    pub fn backend(&self) -> ComputeBackend {
        self.backend
    }

    pub fn fallback_reason(&self) -> Option<&str> {
        self.fallback_reason.as_deref()
    }

    /// 运行一次固定四维输入的推理，按模型输出顺序复制为连续 `f32`。
    pub fn run(&mut self, input: &[f32], shape: [usize; 4]) -> Result<Vec<Vec<f32>>, String> {
        let expected = shape.iter().product::<usize>();
        if input.len() != expected {
            return Err(format!(
                "模型输入长度异常：{}（应为 {expected}）",
                input.len()
            ));
        }

        #[cfg(windows)]
        if let SessionImpl::DirectMl(session) = &mut self.inner {
            match run_directml(session, input, shape) {
                Ok(outputs) => return Ok(outputs),
                Err(error) => {
                    let reason = format!("DirectML 推理失败，已切换到 CPU：{error}");
                    let bytes = self.source.load()?;
                    let model = load_tract(&bytes)?;
                    self.inner = SessionImpl::Tract(model);
                    self.backend = ComputeBackend::Cpu;
                    self.fallback_reason = Some(reason);
                }
            }
        }

        match &mut self.inner {
            SessionImpl::Tract(model) => run_tract(model, input, shape),
            #[cfg(windows)]
            SessionImpl::DirectMl(_) => Err("DirectML 会话不可用".to_string()),
        }
    }
}

#[cfg(windows)]
fn run_ort(
    session: &mut ort::session::Session,
    input: &[f32],
    shape: [usize; 4],
) -> Result<Vec<Vec<f32>>, String> {
    let tensor = ort::value::Tensor::from_array((shape, input.to_vec().into_boxed_slice()))
        .map_err(|e| format!("准备模型输入失败：{e}"))?;
    let outputs = session
        .run(ort::inputs![tensor])
        .map_err(|e| format!("模型推理失败：{e}"))?;
    outputs
        .iter()
        .map(|(_, value)| {
            value
                .try_extract_tensor::<f32>()
                .map(|(_, data)| data.to_vec())
                .map_err(|e| format!("读取模型输出失败：{e}"))
        })
        .collect()
}

#[cfg(windows)]
fn run_directml(
    session: &mut ort::session::Session,
    input: &[f32],
    shape: [usize; 4],
) -> Result<Vec<Vec<f32>>, String> {
    run_ort(session, input, shape).map_err(|e| format!("DirectML 推理失败：{e}"))
}

fn run_tract(
    model: &mut Arc<TypedRunnableModel>,
    input: &[f32],
    shape: [usize; 4],
) -> Result<Vec<Vec<f32>>, String> {
    let tensor = Tensor::from_shape(&shape, input).map_err(|e| format!("准备模型输入失败：{e}"))?;
    let outputs = model
        .run(tvec!(tensor.into()))
        .map_err(|e| format!("模型推理失败：{e}"))?;
    outputs.iter().map(tract_tensor_slice).collect()
}

fn load_tract(bytes: &[u8]) -> Result<Arc<TypedRunnableModel>, String> {
    tract_onnx::onnx()
        .model_for_read(&mut &bytes[..])
        .map_err(|e| format!("解析模型失败：{e}"))?
        .into_optimized()
        .map_err(|e| format!("优化模型失败：{e}"))?
        .into_runnable()
        .map_err(|e| format!("准备 CPU 会话失败：{e}"))
}

#[cfg(windows)]
fn init_ort(dylib: &Path) -> Result<(), String> {
    use std::sync::OnceLock;

    static ORT_ENV: OnceLock<Result<(), String>> = OnceLock::new();
    ORT_ENV
        .get_or_init(|| {
            ort::init_from(dylib.to_string_lossy())
                .with_name("wallpaper-rs-face")
                .commit()
                .map(|_| ())
                .map_err(|e| format!("初始化 ONNX Runtime 失败：{e}"))
        })
        .clone()
}

#[cfg(windows)]
fn load_directml(bytes: &[u8]) -> Result<ort::session::Session, String> {
    use ort::{
        execution_providers::DirectMLExecutionProvider,
        session::{builder::GraphOptimizationLevel, Session},
    };

    let dylib = ensure_ort_gpu_runtime()?;
    init_ort(&dylib)?;

    let mut builder = Session::builder().map_err(|e| format!("创建会话失败：{e}"))?;
    builder = builder
        .with_execution_providers([DirectMLExecutionProvider::default()
            .with_device_id(0)
            .build()])
        .map_err(|e| format!("注册 DirectML 失败：{e}"))?;
    let session = builder
        .with_optimization_level(GraphOptimizationLevel::Level3)
        .map_err(|e| format!("设置图优化级别失败：{e}"))?
        .commit_from_memory(bytes)
        .map_err(|e| format!("DirectML 建会话失败：{e}"))?;
    Ok(session)
}

#[cfg(windows)]
fn ensure_ort_gpu_runtime() -> Result<PathBuf, String> {
    ensure_ort_gpu_runtime_impl(false, None)
}

#[cfg(windows)]
fn ensure_ort_gpu_runtime_impl(
    force: bool,
    cancel: Option<&AtomicBool>,
) -> Result<PathBuf, String> {
    use std::sync::{Mutex, OnceLock};

    struct RuntimeCache {
        ready: Option<PathBuf>,
        failed_at: Option<Instant>,
        error: String,
    }

    const RETRY_AFTER: Duration = Duration::from_secs(10 * 60);
    static RUNTIME: OnceLock<Mutex<RuntimeCache>> = OnceLock::new();
    if cancel.is_some_and(|flag| flag.load(Ordering::SeqCst)) {
        return Err("已取消".to_string());
    }
    let mut cache = RUNTIME
        .get_or_init(|| {
            Mutex::new(RuntimeCache {
                ready: None,
                failed_at: None,
                error: String::new(),
            })
        })
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    if let Some(path) = cache.ready.as_ref() {
        return Ok(path.clone());
    }
    if force {
        cache.failed_at = None;
        cache.error.clear();
    }
    if cache.failed_at.is_some_and(|at| at.elapsed() < RETRY_AFTER) {
        return Err(cache.error.clone());
    }
    match load_or_install_ort_gpu(cancel) {
        Ok(path) => {
            cache.ready = Some(path.clone());
            cache.failed_at = None;
            cache.error.clear();
            Ok(path)
        }
        Err(error) => {
            if cancel.is_some_and(|flag| flag.load(Ordering::SeqCst)) {
                return Err("已取消".to_string());
            }
            cache.failed_at = Some(Instant::now());
            cache.error = error.clone();
            Err(error)
        }
    }
}

/// 启动时在后台准备 GPU 运行库。未安装时自动下载；失败后
/// [`ensure_ort_gpu_runtime`] 会间隔 10 分钟再试。
pub fn prefetch_runtime(cancel: Arc<AtomicBool>) -> Result<String, String> {
    prefetch_runtime_impl(false, &cancel)
}

/// 用户手动点击下载时立即重试，不等待后台 10 分钟冷却。
pub fn prefetch_runtime_manual(cancel: Arc<AtomicBool>) -> Result<String, String> {
    prefetch_runtime_impl(true, &cancel)
}

fn prefetch_runtime_impl(force: bool, cancel: &AtomicBool) -> Result<String, String> {
    #[cfg(windows)]
    {
        let path = ensure_ort_gpu_runtime_impl(force, Some(cancel))?;
        Ok(path.display().to_string())
    }
    #[cfg(not(windows))]
    {
        let _ = force;
        let _ = cancel;
        Ok("CPU（无需额外运行库）".to_string())
    }
}

/// 当前是否已经能复用现成的 ONNX Runtime（不触发下载）。
pub fn runtime_present() -> bool {
    #[cfg(windows)]
    {
        if std::env::var_os("ORT_DYLIB_PATH")
            .map(PathBuf::from)
            .is_some_and(|path| path.is_file())
        {
            return true;
        }
        ort_runtime_dirs()
            .iter()
            .any(|dir| dir.join("onnxruntime.dll").is_file())
            || ort_cache_dir().join("onnxruntime.dll").is_file()
    }
    #[cfg(not(windows))]
    {
        true
    }
}

#[cfg(windows)]
fn load_or_install_ort_gpu(cancel: Option<&AtomicBool>) -> Result<PathBuf, String> {
    if cancel.is_some_and(|flag| flag.load(Ordering::SeqCst)) {
        return Err("已取消".to_string());
    }
    if let Some(ort) = std::env::var_os("ORT_DYLIB_PATH")
        .map(PathBuf::from)
        .and_then(|path| load_runtime_candidate(&path))
    {
        return Ok(ort);
    }
    for dir in ort_runtime_dirs() {
        if dir.join("onnxruntime.dll").is_file() {
            if let Some(ort) = load_runtime_candidate(&dir.join("onnxruntime.dll")) {
                return Ok(ort);
            }
        }
    }
    let cache = ort_cache_dir();
    if let Some(ort) = load_runtime_candidate(&cache.join("onnxruntime.dll")) {
        return Ok(ort);
    }
    download_ort_gpu_pack(&cache, cancel)?;
    if cancel.is_some_and(|flag| flag.load(Ordering::SeqCst)) {
        return Err("已取消".to_string());
    }
    cleanup_old_ort_runtimes(&cache);
    load_runtime_candidate(&cache.join("onnxruntime.dll")).ok_or_else(|| {
        format!(
            "已下载 ONNX Runtime / DirectML，但无法加载：{}",
            cache.display()
        )
    })
}

/// 加载 ONNX Runtime 前先显式加载 DirectML。Windows 的依赖解析只按 exe 目录、
/// 系统目录和 PATH 搜索，不一定包含 DLL 自身所在目录；预加载后同一模块已在进程
/// 内，`onnxruntime.dll` 的延迟依赖可以正确解析，缓存目录也不必写进 PATH。
#[cfg(windows)]
fn load_runtime_candidate(ort: &Path) -> Option<PathBuf> {
    if !ort.is_file() {
        return None;
    }
    let dir = ort.parent()?;
    preload_ort_vc_runtime(dir);
    let local_directml = dir.join("DirectML.dll");
    if local_directml.is_file() {
        if load_library(local_directml.as_os_str()) && ort_dll_compatible(ort) {
            return Some(ort.to_path_buf());
        }
        return None;
    }
    for directml in system_directml_paths() {
        if directml.is_file() && load_library(directml.as_os_str()) && ort_dll_compatible(ort) {
            return Some(ort.to_path_buf());
        }
    }
    // 最后允许系统按普通 DLL 搜索规则找到 DirectML（例如显卡驱动附带的版本）。
    (load_library(std::ffi::OsStr::new("DirectML.dll")) && ort_dll_compatible(ort))
        .then(|| ort.to_path_buf())
}

/// 校验候选 `onnxruntime.dll` 是否与当前 `ort` 绑定的 C API 版本兼容。
///
/// `ort 2.0.0-rc.10` 只接受 ONNX Runtime 1.22.x；加载到 1.10 / 1.17 等系统
/// 自带版本时 `ort::api()` 会直接 panic（release 下 panic=abort，整个程序退出）。
/// 这里在交给 `ort` 之前主动读取 DLL 的 `OrtGetApiBase().GetVersionString`，
/// 不兼容就跳过该候选，让后续逻辑继续找应用缓存 / 下载运行库，或回退 CPU。
#[cfg(windows)]
fn ort_dll_compatible(ort: &Path) -> bool {
    use std::ffi::{c_char, c_void, CStr};
    use std::os::windows::ffi::OsStrExt;

    #[repr(C)]
    struct OrtApiBase {
        get_api: Option<unsafe extern "system" fn(u32) -> *const c_void>,
        get_version_string: Option<unsafe extern "system" fn() -> *const c_char>,
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn LoadLibraryExW(name: *const u16, file: *mut c_void, flags: u32) -> *mut c_void;
        fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
        fn FreeLibrary(module: *mut c_void) -> i32;
    }

    // LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_DEFAULT_DIRS：
    // 让 onnxruntime.dll 的依赖（DirectML / providers_shared / VC 运行库）
    // 优先从它自己所在目录解析，而不是 System32。
    const LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR: u32 = 0x0000_0100;
    const LOAD_LIBRARY_SEARCH_DEFAULT_DIRS: u32 = 0x0000_1000;

    let wide: Vec<u16> = ort
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let handle = unsafe {
        LoadLibraryExW(
            wide.as_ptr(),
            std::ptr::null_mut(),
            LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_DEFAULT_DIRS,
        )
    };
    if handle.is_null() {
        return false;
    }
    let proc = unsafe { GetProcAddress(handle, c"OrtGetApiBase".as_ptr() as *const u8) };
    let compatible = if proc.is_null() {
        false
    } else {
        let get_base: unsafe extern "system" fn() -> *const OrtApiBase =
            unsafe { std::mem::transmute(proc) };
        let base = unsafe { get_base() };
        if base.is_null() {
            false
        } else {
            match unsafe { (*base).get_version_string } {
                Some(get_version) => {
                    let ptr = unsafe { get_version() };
                    if ptr.is_null() {
                        false
                    } else {
                        let version = unsafe { CStr::from_ptr(ptr) }.to_string_lossy();
                        ort_minor_version(&version) == Some(22)
                    }
                }
                None => false,
            }
        }
    };
    if compatible {
        // 故意保留已加载的模块：`ort` 随后用完整路径再次 LoadLibrary 时会
        // 直接复用这个实例，依赖目录也就固定为 DLL 自身目录。
    } else {
        unsafe { FreeLibrary(handle) };
    }
    compatible
}

/// 取 ONNX Runtime 版本字符串的次版本号，例如 `1.22.0` → `Some(22)`。
#[cfg(windows)]
fn ort_minor_version(version: &str) -> Option<u32> {
    version.trim().split('.').nth(1)?.parse().ok()
}

/// ONNX Runtime 的 Windows 构建依赖 MSVC 运行库。运行库包会把它们放在同一
/// 目录；显式预加载后，即使系统没有安装 VC++ Redistributable，ORT 也能解析
/// 这些依赖。缺失时仍交给系统搜索，不把 CPU 回退误判为致命错误。
#[cfg(windows)]
fn preload_ort_vc_runtime(dir: &Path) {
    for name in [
        "msvcp140.dll",
        "msvcp140_1.dll",
        "vcruntime140.dll",
        "vcruntime140_1.dll",
    ] {
        let path = dir.join(name);
        if path.is_file() {
            let _ = load_library(path.as_os_str());
        }
    }
}

/// 本机运行库搜索目录。发布版优先使用 exe 同目录的离线包；开发与测试时也
/// 复用 Cargo 构建产物，避免为了跑单元测试重新联网下载几十 MB。
#[cfg(windows)]
fn ort_runtime_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            push_unique_path(&mut dirs, dir.to_path_buf());
            if let Some(build_dir) = dir.parent() {
                push_unique_path(&mut dirs, build_dir.to_path_buf());
                if let Some(target_dir) = build_dir.parent() {
                    push_unique_path(&mut dirs, target_dir.join("release"));
                    push_unique_path(&mut dirs, target_dir.join("debug"));
                    push_unique_path(&mut dirs, target_dir.join("release").join("deps"));
                    push_unique_path(&mut dirs, target_dir.join("debug").join("deps"));
                }
            }
        }
    }
    // 注意：绝不能搜索「当前工作目录」。通过任务计划 / 开机启动拉起时，
    // 工作目录常常是 C:\Windows\System32，那里正好有系统自带的旧版
    // onnxruntime.dll（Windows ML，1.10 / 1.17 等）。把它当成本应用的
    // GPU 运行库会让 ort 因版本不匹配直接 panic，而不是回退 CPU。
    #[cfg(test)]
    {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        push_unique_path(&mut dirs, manifest.join("target").join("release"));
        push_unique_path(&mut dirs, manifest.join("target").join("debug"));
    }
    dirs
}

#[cfg(windows)]
fn push_unique_path(paths: &mut Vec<PathBuf>, path: PathBuf) {
    if !paths.iter().any(|existing| existing == &path) {
        paths.push(path);
    }
}

#[cfg(windows)]
fn system_directml_paths() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if let Some(windir) = std::env::var_os("WINDIR") {
        let windir = PathBuf::from(windir);
        paths.push(windir.join("System32").join("DirectML.dll"));
        paths.push(windir.join("SysWOW64").join("DirectML.dll"));
    }
    if let Some(system_root) = std::env::var_os("SystemRoot") {
        let path = PathBuf::from(system_root)
            .join("System32")
            .join("DirectML.dll");
        if !paths.iter().any(|existing| existing == &path) {
            paths.push(path);
        }
    }
    paths
}

#[cfg(windows)]
fn load_library(path: &std::ffi::OsStr) -> bool {
    use std::os::windows::ffi::OsStrExt;

    #[link(name = "kernel32")]
    extern "system" {
        fn LoadLibraryW(name: *const u16) -> isize;
    }
    let wide: Vec<u16> = path.encode_wide().chain(std::iter::once(0)).collect();
    unsafe { LoadLibraryW(wide.as_ptr()) != 0 }
}

#[cfg(windows)]
fn ort_cache_dir() -> std::path::PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("wallpaper-rs")
        .join("runtimes")
        .join("onnxruntime-directml")
        .join(ORT_RUNTIME_VERSION)
}

/// `ort` / `ort-sys` 编译时绑定 ONNX Runtime 1.22 C API。缓存目录带 ORT 与
/// DirectML 版本号，应用升级运行库时自动下载新目录，成功后清理旧版本，既不
/// 永久复用过期运行库，也不会在 DLL 正被加载时原地覆盖。
///
/// DirectML 固定为 1.15.4：1.15.6 在部分 AMD 驱动上建会话时会以
/// `0x80070715`（资源类型不存在）失败。目录名同时带 DirectML 后缀，确保
/// 已缓存坏版本的机器在升级后重新下载。
#[cfg(windows)]
const ORT_RUNTIME_VERSION: &str = "1.22.0-dml1.15.4";

#[cfg(windows)]
fn cleanup_old_ort_runtimes(current: &Path) {
    let Some(root) = current.parent() else {
        return;
    };
    let Ok(entries) = std::fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path != current && path.is_dir() {
            let _ = std::fs::remove_dir_all(path);
        }
    }
}

/// ONNX Runtime + DirectML 是可选 GPU 加速组件：主安装包不再内置。缺失时从应用
/// Release 资产的多个 GitHub 加速渠道按需下载并覆盖旧缓存，全部失败只回退 CPU。
#[cfg(windows)]
fn download_ort_gpu_pack(dir: &Path, cancel: Option<&AtomicBool>) -> Result<(), String> {
    if cancel.is_some_and(|flag| flag.load(Ordering::SeqCst)) {
        return Err("已取消".to_string());
    }
    let release = resolve_ort_gpu_pack();
    std::fs::create_dir_all(dir).map_err(|e| format!("创建 DirectML 缓存目录失败：{e}"))?;
    let archive = dir.join("directml-runtime.zip");
    let mut urls = Vec::new();
    for name in ["WALLPAPER_DIRECTML_URLS", "WALLPAPER_DIRECTML_URL"] {
        if let Ok(list) = std::env::var(name) {
            for url in list.split([',', ';', '\n', '\r', ' ', '\t']) {
                let url = url.trim();
                if !url.is_empty() {
                    urls.push(url.to_string());
                }
            }
        }
    }
    for prefix in crate::infrastructure::config::mirrors::GITHUB_PROXIES {
        urls.push(format!("{prefix}{}", release.url));
    }
    urls.push(release.url);
    let urls = order_zip_urls(urls);
    if urls.is_empty() {
        return Err("DirectML 运行库没有可用下载渠道，已回退 CPU".to_string());
    }

    let mut last = String::new();
    for url in urls {
        if cancel.is_some_and(|flag| flag.load(Ordering::SeqCst)) {
            let _ = std::fs::remove_file(&archive);
            return Err("已取消".to_string());
        }
        match download_file(&url, &archive, &release.sha256, cancel) {
            Ok(()) if is_zip(&archive) => {
                let stage = dir.join("stage");
                let _ = std::fs::remove_dir_all(&stage);
                std::fs::create_dir_all(&stage)
                    .map_err(|e| format!("创建 DirectML 解压目录失败：{e}"))?;
                if let Err(error) = extract_zip(&archive, &stage) {
                    last = format!("{error}（{url}）");
                    let _ = std::fs::remove_dir_all(&stage);
                    let _ = std::fs::remove_file(&archive);
                    continue;
                }
                let (Some(ort), Some(directml)) = (
                    find_file(&stage, "onnxruntime.dll", 4),
                    find_file(&stage, "DirectML.dll", 4),
                ) else {
                    last = format!("运行库包中缺少 onnxruntime.dll 或 DirectML.dll（{url}）");
                    let _ = std::fs::remove_dir_all(&stage);
                    continue;
                };
                if let Err(error) = install_runtime_file(&directml, &dir.join("DirectML.dll")) {
                    last = format!("{error}（{url}）");
                    let _ = std::fs::remove_dir_all(&stage);
                    let _ = std::fs::remove_file(&archive);
                    continue;
                }
                for name in [
                    "onnxruntime_providers_shared.dll",
                    "msvcp140.dll",
                    "msvcp140_1.dll",
                    "vcruntime140.dll",
                    "vcruntime140_1.dll",
                ] {
                    if let Some(path) = find_file(&stage, name, 4) {
                        let _ = install_runtime_file(&path, &dir.join(name));
                    }
                }
                if let Err(error) = install_runtime_file(&ort, &dir.join("onnxruntime.dll")) {
                    last = format!("{error}（{url}）");
                    let _ = std::fs::remove_dir_all(&stage);
                    let _ = std::fs::remove_file(&archive);
                    continue;
                }
                let _ = std::fs::remove_dir_all(&stage);
                let _ = std::fs::remove_file(&archive);
                return Ok(());
            }
            Ok(()) => {
                last = format!("下载内容不是有效的 zip（{url}）");
                let _ = std::fs::remove_file(&archive);
            }
            Err(error) => last = error,
        }
    }
    Err(format!(
        "DirectML 运行库下载失败，已回退 CPU（最后错误：{last}）"
    ))
}

#[cfg(windows)]
struct OrtGpuPack {
    url: String,
    sha256: String,
}

/// 优先从 GitHub API 直连取得运行库资产和 SHA-256；直连不可用时才并发尝试
/// 加速代理。全部失败时回退到内置版本；下载仍强制校验固定哈希。
#[cfg(windows)]
fn resolve_ort_gpu_pack() -> OrtGpuPack {
    const API: &str = "https://api.github.com/repos/shuying-code/wallpaper-rs/releases/latest";
    const FALLBACK_URL: &str = "https://github.com/shuying-code/wallpaper-rs/releases/download/v0.15.17/wallpaper-rs-directml-runtime.zip";
    const FALLBACK_SHA256: &str =
        "a8fdeac99ffd0ffb138f6647186941ab5ed901ded62065b00b51aec6c67bec83";

    if let Some(pack) = query_ort_gpu_pack(API) {
        return pack;
    }
    let (tx, rx) = std::sync::mpsc::channel();
    for prefix in crate::infrastructure::config::mirrors::GITHUB_PROXIES {
        let url = format!("{prefix}{API}");
        let tx = tx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(query_ort_gpu_pack(&url));
        });
    }
    drop(tx);
    rx.into_iter()
        .flatten()
        .next()
        .unwrap_or_else(|| OrtGpuPack {
            url: FALLBACK_URL.to_string(),
            sha256: FALLBACK_SHA256.to_string(),
        })
}

#[cfg(windows)]
fn query_ort_gpu_pack(api: &str) -> Option<OrtGpuPack> {
    let value = crate::infrastructure::config::mirrors::fetch_github_json(
        api,
        concat!("wallpaper-rs/", env!("CARGO_PKG_VERSION")),
        Duration::from_secs(8),
        2 * 1024 * 1024,
    )?;
    let asset = value.get("assets")?.as_array()?.iter().find(|asset| {
        asset
            .get("name")
            .and_then(|value| value.as_str())
            .is_some_and(|name| name == "wallpaper-rs-directml-runtime.zip")
    })?;
    let url = asset.get("browser_download_url")?.as_str()?;
    if !url.starts_with("https://github.com/shuying-code/wallpaper-rs/releases/download/") {
        return None;
    }
    let sha256 = asset
        .get("digest")?
        .as_str()?
        .strip_prefix("sha256:")?
        .to_ascii_lowercase();
    if sha256.len() != 64 || !sha256.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    Some(OrtGpuPack {
        url: url.to_string(),
        sha256,
    })
}

#[cfg(windows)]
fn install_runtime_file(src: &Path, dest: &Path) -> Result<(), String> {
    if dest.exists() {
        let _ = std::fs::remove_file(dest);
    }
    std::fs::rename(src, dest)
        .or_else(|_| std::fs::copy(src, dest).map(|_| ()))
        .map_err(|e| format!("安装 {} 失败：{e}", dest.display()))
}

#[cfg(windows)]
fn order_zip_urls(urls: Vec<String>) -> Vec<String> {
    use std::io::Read;
    use std::sync::mpsc;
    use std::time::Instant;

    let (tx, rx) = mpsc::channel();
    for (index, url) in urls.iter().enumerate() {
        let url = url.clone();
        let tx = tx.clone();
        std::thread::spawn(move || {
            let agent = ureq::AgentBuilder::new()
                .user_agent(concat!("wallpaper-rs/", env!("CARGO_PKG_VERSION")))
                .timeout_connect(Duration::from_secs(4))
                .timeout_read(Duration::from_secs(5))
                .timeout(Duration::from_secs(8))
                .build();
            let started = Instant::now();
            let mut sample = Vec::new();
            let ok = agent
                .get(&url)
                .set("Range", "bytes=0-4095")
                .call()
                .ok()
                .and_then(|resp| resp.into_reader().take(4096).read_to_end(&mut sample).ok())
                .is_some_and(|_| sample.starts_with(&[0x50, 0x4B, 0x03, 0x04]));
            let _ = tx.send((index, ok.then(|| started.elapsed()), url));
        });
    }
    drop(tx);
    let mut available = Vec::new();
    let mut unavailable = Vec::new();
    for (index, elapsed, url) in rx {
        if let Some(elapsed) = elapsed {
            available.push((index, elapsed, url));
        } else {
            unavailable.push((index, url));
        }
    }
    available.sort_by_key(|(_, elapsed, _)| *elapsed);
    unavailable.sort_by_key(|(index, _)| *index);
    available
        .into_iter()
        .map(|(_, _, url)| url)
        .chain(unavailable.into_iter().map(|(_, url)| url))
        .collect()
}

#[cfg(windows)]
fn download_file(
    url: &str,
    dest: &Path,
    expected_sha256: &str,
    cancel: Option<&AtomicBool>,
) -> Result<(), String> {
    use sha2::{Digest, Sha256};
    use std::io::{Read, Write};

    const MAX_ORT_BYTES: u64 = 64 * 1024 * 1024;
    if expected_sha256.len() != 64
        || !expected_sha256
            .chars()
            .all(|character| character.is_ascii_hexdigit())
    {
        return Err("DirectML 运行库缺少有效的 SHA-256，已拒绝下载".to_string());
    }
    if cancel.is_some_and(|flag| flag.load(Ordering::SeqCst)) {
        return Err("已取消".to_string());
    }
    let agent = ureq::AgentBuilder::new()
        .user_agent(concat!("wallpaper-rs/", env!("CARGO_PKG_VERSION")))
        .timeout_connect(Duration::from_secs(20))
        .timeout_read(Duration::from_secs(60))
        .timeout(Duration::from_secs(600))
        .build();
    let resp = agent
        .get(url)
        .call()
        .map_err(|e| format!("下载 DirectML 运行库失败：{e}"))?;
    let tmp = dest.with_extension("part");
    let result = (|| -> Result<(), String> {
        let mut file =
            std::fs::File::create(&tmp).map_err(|e| format!("创建运行库临时文件失败：{e}"))?;
        let mut reader = resp.into_reader();
        let mut hasher = Sha256::new();
        let mut total = 0u64;
        let mut buf = [0u8; 64 * 1024];
        loop {
            if cancel.is_some_and(|flag| flag.load(Ordering::SeqCst)) {
                return Err("已取消".to_string());
            }
            let n = reader
                .read(&mut buf)
                .map_err(|e| format!("下载 DirectML 运行库中断：{e}"))?;
            if n == 0 {
                break;
            }
            total = total.saturating_add(n as u64);
            if total > MAX_ORT_BYTES {
                return Err("DirectML 运行库超过 64 MiB 上限，已拒绝".to_string());
            }
            file.write_all(&buf[..n])
                .map_err(|e| format!("写入 DirectML 运行库失败：{e}"))?;
            hasher.update(&buf[..n]);
        }
        file.flush()
            .map_err(|e| format!("写入 DirectML 运行库失败：{e}"))?;
        drop(file);
        let got = format!("{:x}", hasher.finalize());
        if !got.eq_ignore_ascii_case(expected_sha256) {
            return Err(format!(
                "DirectML 运行库 SHA-256 校验失败（得到 {got}），可能是镜像被篡改或内容已更新"
            ));
        }
        if dest.exists() {
            std::fs::remove_file(dest).map_err(|e| format!("替换旧 DirectML 运行库失败：{e}"))?;
        }
        std::fs::rename(&tmp, dest).map_err(|e| format!("保存 DirectML 运行库失败：{e}"))?;
        Ok(())
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    result
}

#[cfg(windows)]
fn is_zip(path: &Path) -> bool {
    use std::io::Read;

    let mut buf = [0u8; 4];
    std::fs::File::open(path)
        .and_then(|mut f| f.read_exact(&mut buf))
        .map(|_| buf == [0x50, 0x4B, 0x03, 0x04])
        .unwrap_or(false)
}

#[cfg(windows)]
fn extract_zip(archive: &Path, dir: &Path) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let mut cmd = Command::new("tar");
    cmd.arg("-xf").arg(archive).arg("-C").arg(dir);
    cmd.creation_flags(CREATE_NO_WINDOW);
    let status = cmd
        .status()
        .map_err(|e| format!("调用系统 tar 解压 DirectML 失败：{e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err("系统 tar 无法解压 DirectML 运行库包".to_string())
    }
}

#[cfg(windows)]
fn find_file(dir: &Path, name: &str, depth: usize) -> Option<PathBuf> {
    if depth == 0 {
        return None;
    }
    for entry in std::fs::read_dir(dir).ok()?.flatten() {
        let path = entry.path();
        if path.is_file()
            && path
                .file_name()
                .is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case(name))
        {
            return Some(path);
        }
        if path.is_dir() {
            if let Some(found) = find_file(&path, name, depth - 1) {
                return Some(found);
            }
        }
    }
    None
}

fn tract_tensor_slice(t: &TValue) -> Result<Vec<f32>, String> {
    let view = t
        .to_plain_array_view::<f32>()
        .map_err(|e| format!("读取 CPU 模型输出失败：{e}"))?;
    view.as_slice()
        .map(<[f32]>::to_vec)
        .ok_or_else(|| "CPU 模型输出不是连续内存".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const YUNET: &[u8] =
        include_bytes!("../../../../assets/models/face_detection_yunet_2023mar.onnx");
    const SFACE: &[u8] =
        include_bytes!("../../../../assets/models/face_recognition_sface_2021dec.onnx");

    #[test]
    fn cpu_yunet_runs_with_all_outputs() {
        let mut session = InferenceSession::from_bytes_cpu(YUNET, "YuNet").unwrap();
        let outputs = session
            .run(&vec![0.0; 3 * 640 * 640], [1, 3, 640, 640])
            .unwrap();
        assert_eq!(outputs.len(), 12);
        assert_eq!(outputs[0].len(), 80 * 80);
    }

    #[test]
    fn cpu_sface_runs_with_128_dimensions() {
        let mut session = InferenceSession::from_bytes_cpu(SFACE, "SFace").unwrap();
        let outputs = session
            .run(&vec![0.0; 3 * 112 * 112], [1, 3, 112, 112])
            .unwrap();
        assert_eq!(outputs.len(), 1);
        assert_eq!(outputs[0].len(), 128);
        assert!(outputs[0].iter().all(|v| v.is_finite()));
    }

    #[cfg(windows)]
    #[test]
    fn ort_version_parser_matches_runtime_contract() {
        assert_eq!(ort_minor_version("1.22.0"), Some(22));
        assert_eq!(ort_minor_version("1.10.0"), Some(10));
        assert_eq!(ort_minor_version("1.17.2504.1701"), Some(17));
        assert_eq!(ort_minor_version("not-a-version"), None);
    }

    #[cfg(windows)]
    #[test]
    fn preferred_backend_loads_and_runs() {
        let mut detector = InferenceSession::from_bytes(YUNET, "YuNet").unwrap();
        let outputs = detector
            .run(&vec![0.0; 3 * 640 * 640], [1, 3, 640, 640])
            .unwrap();
        assert_eq!(outputs.len(), 12);

        let mut recognizer = InferenceSession::from_bytes(SFACE, "SFace").unwrap();
        let features = recognizer
            .run(&vec![0.0; 3 * 112 * 112], [1, 3, 112, 112])
            .unwrap();
        assert_eq!(features.len(), 1);
        assert_eq!(features[0].len(), 128);

        if let Some(reason) = detector.fallback_reason() {
            assert_eq!(detector.backend(), ComputeBackend::Cpu);
            assert!(!reason.is_empty());
        }
        if let Some(reason) = recognizer.fallback_reason() {
            assert_eq!(recognizer.backend(), ComputeBackend::Cpu);
            assert!(!reason.is_empty());
        }
    }

    #[cfg(windows)]
    #[test]
    #[ignore = "requires a usable DirectML GPU; compares GPU and CPU feature numerics"]
    fn directml_features_match_cpu() {
        let input: Vec<f32> = (0..3 * 112 * 112)
            .map(|i| ((i * 37 % 251) as f32) / 255.0)
            .collect();
        let mut cpu = InferenceSession::from_bytes_cpu(SFACE, "SFace").unwrap();
        let mut gpu = InferenceSession::from_bytes(SFACE, "SFace").unwrap();
        assert_eq!(
            gpu.backend(),
            ComputeBackend::DirectMl,
            "DirectML 不可用：{:?}",
            gpu.fallback_reason()
        );
        let a = cpu.run(&input, [1, 3, 112, 112]).unwrap().remove(0);
        let b = gpu.run(&input, [1, 3, 112, 112]).unwrap().remove(0);
        assert_eq!(a.len(), b.len());
        let dot = a.iter().zip(&b).map(|(x, y)| x * y).sum::<f32>();
        let norm_a = a.iter().map(|x| x * x).sum::<f32>().sqrt();
        let norm_b = b.iter().map(|x| x * x).sum::<f32>().sqrt();
        let cosine = dot / (norm_a * norm_b).max(f32::EPSILON);
        assert!(
            cosine > 0.9999,
            "DirectML and CPU features diverged: cosine={cosine}"
        );
    }

    #[cfg(windows)]
    #[test]
    fn directml_runtime_error_switches_to_cpu() {
        let mut session = InferenceSession::from_static(SFACE, "SFace").unwrap();
        if session.backend() != ComputeBackend::DirectMl {
            return;
        }
        let error = session
            .run(&vec![0.0; 3 * 113 * 112], [1, 3, 113, 112])
            .expect_err("the fixed-shape model must reject a wrong input shape");
        assert!(!error.is_empty());
        assert_eq!(session.backend(), ComputeBackend::Cpu);
        assert!(session
            .fallback_reason()
            .is_some_and(|reason| reason.contains("DirectML 推理失败")));
    }
}
