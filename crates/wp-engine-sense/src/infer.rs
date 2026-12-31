//! 人脸模型推理后端。
//!
//! Windows 上优先使用 ONNX Runtime 的 DirectML Execution Provider，同一份
//! 代码即可调用 NVIDIA / AMD / Intel 的 DirectX 12 GPU；DirectML 初始化、
//! 建会话或首次推理失败时回退到纯 Rust 的 tract CPU，保证摄像头线程不会因
//! 显卡驱动、虚拟机或远程桌面环境直接退出。其他平台继续使用 CPU。

use std::path::{Path, PathBuf}; // 引入模块 std::path::
use std::sync::atomic::{AtomicBool, Ordering}; // 引入模块 std::sync::atomic::
use std::sync::Arc; // 引入模块 std::sync::Arc
#[cfg(windows)] // 条件编译属性
use std::time::{Duration, Instant}; // 引入模块 std::time::
use tract_onnx::prelude::*; // 引入模块 tract_onnx::prelude::*

/// 实际用于人脸推理的计算后端。
#[derive(Clone, Copy, Debug, PartialEq, Eq)] // 派生常用特征实现
pub enum ComputeBackend { // 定义枚举 ComputeBackend
    DirectMl, // 构造或分支 DirectMl
    Cpu, // 构造或分支 Cpu
} // 结束代码块

impl ComputeBackend { // 实现方法或特征
    pub fn label(self) -> &'static str { // 定义公开函数 label
        match self { // 模式匹配分支
            ComputeBackend::DirectMl => "DirectML GPU", // 匹配分支处理
            ComputeBackend::Cpu => "CPU", // 匹配分支处理
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

enum SessionImpl { // 定义枚举 SessionImpl
    Tract(Arc<TypedRunnableModel>), // 调用 Tract
    #[cfg(windows)] // 条件编译属性
    DirectMl(ort::session::Session), // 调用 DirectMl
} // 结束代码块

enum ModelSource { // 定义枚举 ModelSource
    Static(&'static [u8]), // 调用 Static
    File(PathBuf), // 调用 File
    #[cfg(test)] // 仅测试环境编译
    None, // 空选项值
} // 结束代码块

impl ModelSource { // 实现方法或特征
    fn load(&self) -> Result<Vec<u8>, String> { // 定义函数 load
        match self { // 模式匹配分支
            ModelSource::Static(bytes) => Ok(bytes.to_vec()), // 匹配分支处理
            ModelSource::File(path) => { // 匹配分支处理
                std::fs::read(path).map_err(|e| format!("重新读取模型失败：{e}")) // 字段/参数 std
            } // 结束代码块
            #[cfg(test)] // 仅测试环境编译
            ModelSource::None => Err("模型来源不可用，无法回退 CPU".to_string()), // 匹配分支处理
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

/// 一个只接受单输入、可返回多输出的 ONNX 会话。
///
/// 人脸链路里的 YuNet 固定输入 `[1,3,640,640]` 并返回 12 个输出，
/// SFace / ArcFace 固定输入 `[1,3,112,112]` 并返回 1 个特征输出。
/// 固定 shape 正好符合 DirectML EP 的性能建议。
pub struct InferenceSession { // 定义结构体 InferenceSession
    inner: SessionImpl, // 字段/参数 inner
    backend: ComputeBackend, // 字段/参数 backend
    fallback_reason: Option<String>, // 字段/参数 fallback_reason
    source: ModelSource, // 字段/参数 source
} // 结束代码块

impl InferenceSession { // 实现方法或特征
    /// 加载模型并优先尝试 DirectML；失败时自动回退到 CPU。
    #[cfg(test)] // 仅测试环境编译
    pub fn from_bytes(bytes: &[u8], model_name: &str) -> Result<Self, String> { // 定义公开函数 from_bytes
        Self::build(bytes, model_name, ModelSource::None) // 执行语句
    } // 结束代码块

    /// 从编译进可执行文件的内嵌模型加载，并保留运行时回退所需的源数据。
    pub fn from_static(bytes: &'static [u8], model_name: &str) -> Result<Self, String> { // 定义公开函数 from_static
        Self::build(bytes, model_name, ModelSource::Static(bytes)) // 执行语句
    } // 结束代码块

    /// 从本地模型文件加载，并保留路径以便 DirectML 运行失败时重建 CPU 会话。
    pub fn from_file(path: &Path, model_name: &str) -> Result<Self, String> { // 定义公开函数 from_file
        let bytes = std::fs::read(path).map_err(|e| format!("读取{model_name}失败：{e}"))?; // 绑定变量 bytes
        Self::build(&bytes, model_name, ModelSource::File(path.to_path_buf())) // 执行语句
    } // 结束代码块

    fn build(bytes: &[u8], model_name: &str, source: ModelSource) -> Result<Self, String> { // 定义函数 build
        #[cfg(windows)] // 条件编译属性
        { // 开始代码块
            match load_directml(bytes) { // 模式匹配分支
                Ok(session) => { // 返回成功结果
                    return Ok(Self { // 返回结果
                        inner: SessionImpl::DirectMl(session), // 字段/参数 inner
                        backend: ComputeBackend::DirectMl, // 字段/参数 backend
                        fallback_reason: None, // 字段/参数 fallback_reason
                        source, // 传入或列举 source
                    }); // 结束代码块
                } // 结束代码块
                Err(gpu_error) => match load_tract(bytes) { // 返回错误结果
                    Ok(model) => Ok(Self { // 返回成功结果
                        inner: SessionImpl::Tract(model), // 字段/参数 inner
                        backend: ComputeBackend::Cpu, // 字段/参数 backend
                        fallback_reason: Some(gpu_error), // 字段/参数 fallback_reason
                        source, // 传入或列举 source
                    }), // 执行语句
                    Err(cpu_error) => Err(format!( // 返回错误结果
                        "{model_name}加载失败；DirectML：{gpu_error}；CPU：{cpu_error}" // 执行语句
                    )), // 执行语句
                }, // 结束代码块
            } // 结束代码块
        } // 结束代码块

        #[cfg(not(windows))] // 条件编译属性
        { // 开始代码块
            let model = load_tract(bytes).map_err(|e| format!("{model_name}加载失败：{e}"))?; // 绑定变量 model
            Ok(Self { // 返回成功结果
                inner: SessionImpl::Tract(model), // 字段/参数 inner
                backend: ComputeBackend::Cpu, // 字段/参数 backend
                fallback_reason: None, // 字段/参数 fallback_reason
                source, // 传入或列举 source
            }) // 结束代码块
        } // 结束代码块
    } // 结束代码块

    #[cfg(test)] // 仅测试环境编译
    pub fn from_bytes_cpu(bytes: &[u8], model_name: &str) -> Result<Self, String> { // 定义公开函数 from_bytes_cpu
        let model = load_tract(bytes).map_err(|e| format!("{model_name}加载失败：{e}"))?; // 绑定变量 model
        Ok(Self { // 返回成功结果
            inner: SessionImpl::Tract(model), // 字段/参数 inner
            backend: ComputeBackend::Cpu, // 字段/参数 backend
            fallback_reason: None, // 字段/参数 fallback_reason
            source: ModelSource::None, // 字段/参数 source
        }) // 结束代码块
    } // 结束代码块

    pub fn backend(&self) -> ComputeBackend { // 定义公开函数 backend
        self.backend // 执行语句
    } // 结束代码块

    pub fn fallback_reason(&self) -> Option<&str> { // 定义公开函数 fallback_reason
        self.fallback_reason.as_deref() // 执行语句
    } // 结束代码块

    /// 运行一次固定四维输入的推理，按模型输出顺序复制为连续 `f32`。
    pub fn run(&mut self, input: &[f32], shape: [usize; 4]) -> Result<Vec<Vec<f32>>, String> { // 定义公开函数 run
        let expected = shape.iter().product::<usize>(); // 绑定变量 expected
        if input.len() != expected { // 条件判断
            return Err(format!( // 返回结果
                "模型输入长度异常：{}（应为 {expected}）", // 执行语句
                input.len() // 执行语句
            )); // 执行语句
        } // 结束代码块

        #[cfg(windows)] // 条件编译属性
        if let SessionImpl::DirectMl(session) = &mut self.inner { // 模式匹配条件分支
            match run_directml(session, input, shape) { // 模式匹配分支
                Ok(outputs) => return Ok(outputs), // 返回成功结果
                Err(error) => { // 返回错误结果
                    let reason = format!("DirectML 推理失败，已切换到 CPU：{error}"); // 绑定变量 reason
                    let bytes = self.source.load()?; // 绑定变量 bytes
                    let model = load_tract(&bytes)?; // 绑定变量 model
                    self.inner = SessionImpl::Tract(model); // 赋值 self.inner
                    self.backend = ComputeBackend::Cpu; // 赋值 self.backend
                    self.fallback_reason = Some(reason); // 赋值 self.fallback_reason
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块

        match &mut self.inner { // 模式匹配分支
            SessionImpl::Tract(model) => run_tract(model, input, shape), // 匹配分支处理
            #[cfg(windows)] // 条件编译属性
            SessionImpl::DirectMl(_) => Err("DirectML 会话不可用".to_string()), // 匹配分支处理
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn run_ort( // 定义函数 run_ort
    session: &mut ort::session::Session, // 字段/参数 session
    input: &[f32], // 字段/参数 input
    shape: [usize; 4], // 字段/参数 shape
) -> Result<Vec<Vec<f32>>, String> { // 执行语句
    let tensor = ort::value::Tensor::from_array((shape, input.to_vec().into_boxed_slice())) // 绑定变量 tensor
        .map_err(|e| format!("准备模型输入失败：{e}"))?; // 错误处理与转换
    let outputs = session // 绑定变量 outputs
        .run(ort::inputs![tensor]) // 调用方法 run
        .map_err(|e| format!("模型推理失败：{e}"))?; // 错误处理与转换
    outputs // 执行语句
        .iter() // 调用方法 iter
        .map(|(_, value)| { // 映射转换值
            value // 执行语句
                .try_extract_tensor::<f32>() // 调用方法 try_extract_tensor
                .map(|(_, data)| data.to_vec()) // 映射转换值
                .map_err(|e| format!("读取模型输出失败：{e}")) // 错误处理与转换
        }) // 结束代码块
        .collect() // 收集为集合
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn run_directml( // 定义函数 run_directml
    session: &mut ort::session::Session, // 字段/参数 session
    input: &[f32], // 字段/参数 input
    shape: [usize; 4], // 字段/参数 shape
) -> Result<Vec<Vec<f32>>, String> { // 执行语句
    run_ort(session, input, shape).map_err(|e| format!("DirectML 推理失败：{e}")) // 调用 run_ort
} // 结束代码块

fn run_tract( // 定义函数 run_tract
    model: &mut Arc<TypedRunnableModel>, // 字段/参数 model
    input: &[f32], // 字段/参数 input
    shape: [usize; 4], // 字段/参数 shape
) -> Result<Vec<Vec<f32>>, String> { // 执行语句
    let tensor = Tensor::from_shape(&shape, input).map_err(|e| format!("准备模型输入失败：{e}"))?; // 绑定变量 tensor
    let outputs = model // 绑定变量 outputs
        .run(tvec!(tensor.into())) // 调用方法 run
        .map_err(|e| format!("模型推理失败：{e}"))?; // 错误处理与转换
    outputs.iter().map(tract_tensor_slice).collect() // 执行语句
} // 结束代码块

fn load_tract(bytes: &[u8]) -> Result<Arc<TypedRunnableModel>, String> { // 定义函数 load_tract
    tract_onnx::onnx() // 字段/参数 tract_onnx
        .model_for_read(&mut &bytes[..]) // 调用方法 model_for_read
        .map_err(|e| format!("解析模型失败：{e}"))? // 错误处理与转换
        .into_optimized() // 调用方法 into_optimized
        .map_err(|e| format!("优化模型失败：{e}"))? // 错误处理与转换
        .into_runnable() // 调用方法 into_runnable
        .map_err(|e| format!("准备 CPU 会话失败：{e}")) // 错误处理与转换
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn init_ort(dylib: &Path) -> Result<(), String> { // 定义函数 init_ort
    use std::sync::OnceLock; // 引入模块 std::sync::OnceLock

    static ORT_ENV: OnceLock<Result<(), String>> = OnceLock::new(); // 定义静态变量 ORT_ENV
    ORT_ENV // 执行语句
        .get_or_init(|| { // 调用方法 get_or_init
            ort::init_from(dylib.to_string_lossy()) // 字段/参数 ort
                .with_name("wallpaper-rs-face") // 调用方法 with_name
                .commit() // 调用方法 commit
                .map(|_| ()) // 映射转换值
                .map_err(|e| format!("初始化 ONNX Runtime 失败：{e}")) // 错误处理与转换
        }) // 结束代码块
        .clone() // 克隆数据
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn load_directml(bytes: &[u8]) -> Result<ort::session::Session, String> { // 定义函数 load_directml
    use ort::{ // 引入模块 ort::
        execution_providers::DirectMLExecutionProvider, // 字段/参数 execution_providers
        session::{builder::GraphOptimizationLevel, Session}, // 字段/参数 session
    }; // 结束代码块

    let dylib = ensure_ort_gpu_runtime()?; // 绑定变量 dylib
    init_ort(&dylib)?; // 调用 init_ort

    let mut builder = Session::builder().map_err(|e| format!("创建会话失败：{e}"))?; // 声明可变变量 builder
    builder = builder // 赋值 builder
        .with_execution_providers([DirectMLExecutionProvider::default() // 调用方法 with_execution_providers
            .with_device_id(0) // 调用方法 with_device_id
            .build()]) // 调用方法 build
        .map_err(|e| format!("注册 DirectML 失败：{e}"))?; // 错误处理与转换
    let session = builder // 绑定变量 session
        .with_optimization_level(GraphOptimizationLevel::Level3) // 调用方法 with_optimization_level
        .map_err(|e| format!("设置图优化级别失败：{e}"))? // 错误处理与转换
        .commit_from_memory(bytes) // 调用方法 commit_from_memory
        .map_err(|e| format!("DirectML 建会话失败：{e}"))?; // 错误处理与转换
    Ok(session) // 返回成功结果
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn ensure_ort_gpu_runtime() -> Result<PathBuf, String> { // 定义函数 ensure_ort_gpu_runtime
    ensure_ort_gpu_runtime_impl(false, None) // 调用 ensure_ort_gpu_runtime_impl
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn ensure_ort_gpu_runtime_impl( // 定义函数 ensure_ort_gpu_runtime_impl
    force: bool, // 字段/参数 force
    cancel: Option<&AtomicBool>, // 字段/参数 cancel
) -> Result<PathBuf, String> { // 执行语句
    use std::sync::{Mutex, OnceLock}; // 引入模块 std::sync::

    struct RuntimeCache { // 定义结构体 RuntimeCache
        ready: Option<PathBuf>, // 字段/参数 ready
        failed_at: Option<Instant>, // 字段/参数 failed_at
        error: String, // 字段/参数 error
    } // 结束代码块

    const RETRY_AFTER: Duration = Duration::from_secs(10 * 60); // 定义常量 RETRY_AFTER
    static RUNTIME: OnceLock<Mutex<RuntimeCache>> = OnceLock::new(); // 定义静态变量 RUNTIME
    if cancel.is_some_and(|flag| flag.load(Ordering::SeqCst)) { // 条件判断
        return Err("已取消".to_string()); // 返回结果
    } // 结束代码块
    let mut cache = RUNTIME // 声明可变变量 cache
        .get_or_init(|| { // 调用方法 get_or_init
            Mutex::new(RuntimeCache { // 执行语句
                ready: None, // 字段/参数 ready
                failed_at: None, // 字段/参数 failed_at
                error: String::new(), // 字段/参数 error
            }) // 结束代码块
        }) // 结束代码块
        .lock() // 调用方法 lock
        .unwrap_or_else(|e| e.into_inner()); // 调用方法 unwrap_or_else
    if let Some(path) = cache.ready.as_ref() { // 模式匹配条件分支
        return Ok(path.clone()); // 返回结果
    } // 结束代码块
    if force { // 条件判断
        cache.failed_at = None; // 赋值 cache.failed_at
        cache.error.clear(); // 执行语句
    } // 结束代码块
    if cache.failed_at.is_some_and(|at| at.elapsed() < RETRY_AFTER) { // 条件判断
        return Err(cache.error.clone()); // 返回结果
    } // 结束代码块
    match load_or_install_ort_gpu(cancel) { // 模式匹配分支
        Ok(path) => { // 返回成功结果
            cache.ready = Some(path.clone()); // 赋值 cache.ready
            cache.failed_at = None; // 赋值 cache.failed_at
            cache.error.clear(); // 执行语句
            Ok(path) // 返回成功结果
        } // 结束代码块
        Err(error) => { // 返回错误结果
            if cancel.is_some_and(|flag| flag.load(Ordering::SeqCst)) { // 条件判断
                return Err("已取消".to_string()); // 返回结果
            } // 结束代码块
            cache.failed_at = Some(Instant::now()); // 赋值 cache.failed_at
            cache.error = error.clone(); // 赋值 cache.error
            Err(error) // 返回错误结果
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

/// 启动时在后台准备 GPU 运行库。未安装时自动下载；失败后
/// [`ensure_ort_gpu_runtime`] 会间隔 10 分钟再试。
pub fn prefetch_runtime(cancel: Arc<AtomicBool>) -> Result<String, String> { // 定义公开函数 prefetch_runtime
    prefetch_runtime_impl(false, &cancel) // 调用 prefetch_runtime_impl
} // 结束代码块

/// 用户手动点击下载时立即重试，不等待后台 10 分钟冷却。
pub fn prefetch_runtime_manual(cancel: Arc<AtomicBool>) -> Result<String, String> { // 定义公开函数 prefetch_runtime_manual
    prefetch_runtime_impl(true, &cancel) // 调用 prefetch_runtime_impl
} // 结束代码块

fn prefetch_runtime_impl(force: bool, cancel: &AtomicBool) -> Result<String, String> { // 定义函数 prefetch_runtime_impl
    #[cfg(windows)] // 条件编译属性
    { // 开始代码块
        let path = ensure_ort_gpu_runtime_impl(force, Some(cancel))?; // 绑定变量 path
        Ok(path.display().to_string()) // 返回成功结果
    } // 结束代码块
    #[cfg(not(windows))] // 条件编译属性
    { // 开始代码块
        let _ = force; // 绑定变量 _
        let _ = cancel; // 绑定变量 _
        Ok("CPU（无需额外运行库）".to_string()) // 返回成功结果
    } // 结束代码块
} // 结束代码块

/// 当前是否已经能复用现成的 ONNX Runtime（不触发下载）。
pub fn runtime_present() -> bool { // 定义公开函数 runtime_present
    #[cfg(windows)] // 条件编译属性
    { // 开始代码块
        if std::env::var_os("ORT_DYLIB_PATH") // 条件判断
            .map(PathBuf::from) // 映射转换值
            .is_some_and(|path| path.is_file()) // 调用方法 is_some_and
        { // 开始代码块
            return true; // 返回结果
        } // 结束代码块
        ort_runtime_dirs() // 调用 ort_runtime_dirs
            .iter() // 调用方法 iter
            .any(|dir| dir.join("onnxruntime.dll").is_file()) // 调用方法 any
            || ort_cache_dir().join("onnxruntime.dll").is_file() // 执行语句
    } // 结束代码块
    #[cfg(not(windows))] // 条件编译属性
    { // 开始代码块
        true // 布尔常量值
    } // 结束代码块
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn load_or_install_ort_gpu(cancel: Option<&AtomicBool>) -> Result<PathBuf, String> { // 定义函数 load_or_install_ort_gpu
    if cancel.is_some_and(|flag| flag.load(Ordering::SeqCst)) { // 条件判断
        return Err("已取消".to_string()); // 返回结果
    } // 结束代码块
    if let Some(ort) = std::env::var_os("ORT_DYLIB_PATH") // 模式匹配条件分支
        .map(PathBuf::from) // 映射转换值
        .and_then(|path| load_runtime_candidate(&path)) // 映射转换值
    { // 开始代码块
        return Ok(ort); // 返回结果
    } // 结束代码块
    for dir in ort_runtime_dirs() { // 遍历循环
        if dir.join("onnxruntime.dll").is_file() { // 条件判断
            if let Some(ort) = load_runtime_candidate(&dir.join("onnxruntime.dll")) { // 模式匹配条件分支
                return Ok(ort); // 返回结果
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
    let cache = ort_cache_dir(); // 绑定变量 cache
    if let Some(ort) = load_runtime_candidate(&cache.join("onnxruntime.dll")) { // 模式匹配条件分支
        return Ok(ort); // 返回结果
    } // 结束代码块
    download_ort_gpu_pack(&cache, cancel)?; // 调用 download_ort_gpu_pack
    if cancel.is_some_and(|flag| flag.load(Ordering::SeqCst)) { // 条件判断
        return Err("已取消".to_string()); // 返回结果
    } // 结束代码块
    cleanup_old_ort_runtimes(&cache); // 调用 cleanup_old_ort_runtimes
    load_runtime_candidate(&cache.join("onnxruntime.dll")).ok_or_else(|| { // 调用 load_runtime_candidate
        format!( // 格式化字符串
            "已下载 ONNX Runtime / DirectML，但无法加载：{}", // 执行语句
            cache.display() // 执行语句
        ) // 结束代码块
    }) // 结束代码块
} // 结束代码块

/// 加载 ONNX Runtime 前先显式加载 DirectML。Windows 的依赖解析只按 exe 目录、
/// 系统目录和 PATH 搜索，不一定包含 DLL 自身所在目录；预加载后同一模块已在进程
/// 内，`onnxruntime.dll` 的延迟依赖可以正确解析，缓存目录也不必写进 PATH。
#[cfg(windows)] // 条件编译属性
fn load_runtime_candidate(ort: &Path) -> Option<PathBuf> { // 定义函数 load_runtime_candidate
    if !ort.is_file() { // 条件判断
        return None; // 返回结果
    } // 结束代码块
    let dir = ort.parent()?; // 绑定变量 dir
    preload_ort_vc_runtime(dir); // 调用 preload_ort_vc_runtime
    let local_directml = dir.join("DirectML.dll"); // 绑定变量 local_directml
    if local_directml.is_file() { // 条件判断
        if load_library(local_directml.as_os_str()) && ort_dll_compatible(ort) { // 条件判断
            return Some(ort.to_path_buf()); // 返回结果
        } // 结束代码块
        return None; // 返回结果
    } // 结束代码块
    for directml in system_directml_paths() { // 遍历循环
        if directml.is_file() && load_library(directml.as_os_str()) && ort_dll_compatible(ort) { // 条件判断
            return Some(ort.to_path_buf()); // 返回结果
        } // 结束代码块
    } // 结束代码块
    // 最后允许系统按普通 DLL 搜索规则找到 DirectML（例如显卡驱动附带的版本）。
    (load_library(std::ffi::OsStr::new("DirectML.dll")) && ort_dll_compatible(ort)) // 执行语句
        .then(|| ort.to_path_buf()) // 调用方法 then
} // 结束代码块

/// 校验候选 `onnxruntime.dll` 是否与当前 `ort` 绑定的 C API 版本兼容。
///
/// `ort 2.0.0-rc.10` 只接受 ONNX Runtime 1.22.x；加载到 1.10 / 1.17 等系统
/// 自带版本时 `ort::api()` 会直接 panic（release 下 panic=abort，整个程序退出）。
/// 这里在交给 `ort` 之前主动读取 DLL 的 `OrtGetApiBase().GetVersionString`，
/// 不兼容就跳过该候选，让后续逻辑继续找应用缓存 / 下载运行库，或回退 CPU。
#[cfg(windows)] // 条件编译属性
fn ort_dll_compatible(ort: &Path) -> bool { // 定义函数 ort_dll_compatible
    use std::ffi::{c_char, c_void, CStr}; // 引入模块 std::ffi::
    use std::os::windows::ffi::OsStrExt; // 引入模块 std::os::windows::ffi::OsStrExt

    #[repr(C)] // 指定内存布局方式
    struct OrtApiBase { // 定义结构体 OrtApiBase
        get_api: Option<unsafe extern "system" fn(u32) -> *const c_void>, // 字段/参数 get_api
        get_version_string: Option<unsafe extern "system" fn() -> *const c_char>, // 字段/参数 get_version_string
    } // 结束代码块

    #[link(name = "kernel32")] // 编译属性配置
    extern "system" { // 执行语句
        fn LoadLibraryExW(name: *const u16, file: *mut c_void, flags: u32) -> *mut c_void; // 定义函数 LoadLibraryExW
        fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void; // 定义函数 GetProcAddress
        fn FreeLibrary(module: *mut c_void) -> i32; // 定义函数 FreeLibrary
    } // 结束代码块

    // LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_DEFAULT_DIRS：（中文说明）
    // 让 onnxruntime.dll 的依赖（DirectML / providers_shared / VC 运行库）
    // 优先从它自己所在目录解析，而不是 System32。
    const LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR: u32 = 0x0000_0100; // 定义常量 LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR
    const LOAD_LIBRARY_SEARCH_DEFAULT_DIRS: u32 = 0x0000_1000; // 定义常量 LOAD_LIBRARY_SEARCH_DEFAULT_DIRS

    let wide: Vec<u16> = ort // 绑定变量 wide
        .as_os_str() // 调用方法 as_os_str
        .encode_wide() // 调用方法 encode_wide
        .chain(std::iter::once(0)) // 调用方法 chain
        .collect(); // 收集为集合
    let handle = unsafe { // 绑定变量 handle
        LoadLibraryExW( // 调用 LoadLibraryExW
            wide.as_ptr(), // 执行语句
            std::ptr::null_mut(), // 字段/参数 std
            LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_DEFAULT_DIRS, // 执行语句
        ) // 结束代码块
    }; // 结束代码块
    if handle.is_null() { // 条件判断
        return false; // 返回结果
    } // 结束代码块
    let proc = unsafe { GetProcAddress(handle, c"OrtGetApiBase".as_ptr() as *const u8) }; // 绑定变量 proc
    let compatible = if proc.is_null() { // 绑定变量 compatible
        false // 布尔常量值
    } else { // 否则分支
        let get_base: unsafe extern "system" fn() -> *const OrtApiBase = // 绑定变量 get_base
            unsafe { std::mem::transmute(proc) }; // 不安全代码块
        let base = unsafe { get_base() }; // 绑定变量 base
        if base.is_null() { // 条件判断
            false // 布尔常量值
        } else { // 否则分支
            match unsafe { (*base).get_version_string } { // 模式匹配分支
                Some(get_version) => { // 构造有值选项
                    let ptr = unsafe { get_version() }; // 绑定变量 ptr
                    if ptr.is_null() { // 条件判断
                        false // 布尔常量值
                    } else { // 否则分支
                        let version = unsafe { CStr::from_ptr(ptr) }.to_string_lossy(); // 绑定变量 version
                        ort_minor_version(&version) == Some(22) // 调用 ort_minor_version
                    } // 结束代码块
                } // 结束代码块
                None => false, // 匹配分支处理
            } // 结束代码块
        } // 结束代码块
    }; // 结束代码块
    if compatible { // 条件判断
        // 故意保留已加载的模块：`ort` 随后用完整路径再次 LoadLibrary 时会
        // 直接复用这个实例，依赖目录也就固定为 DLL 自身目录。
    } else { // 否则分支
        unsafe { FreeLibrary(handle) }; // 不安全代码块
    } // 结束代码块
    compatible // 执行语句
} // 结束代码块

/// 取 ONNX Runtime 版本字符串的次版本号，例如 `1.22.0` → `Some(22)`。
#[cfg(windows)] // 条件编译属性
fn ort_minor_version(version: &str) -> Option<u32> { // 定义函数 ort_minor_version
    version.trim().split('.').nth(1)?.parse().ok() // 执行语句
} // 结束代码块

/// ONNX Runtime 的 Windows 构建依赖 MSVC 运行库。运行库包会把它们放在同一
/// 目录；显式预加载后，即使系统没有安装 VC++ Redistributable，ORT 也能解析
/// 这些依赖。缺失时仍交给系统搜索，不把 CPU 回退误判为致命错误。
#[cfg(windows)] // 条件编译属性
fn preload_ort_vc_runtime(dir: &Path) { // 定义函数 preload_ort_vc_runtime
    for name in [ // 遍历循环
        "msvcp140.dll", // 执行语句
        "msvcp140_1.dll", // 执行语句
        "vcruntime140.dll", // 执行语句
        "vcruntime140_1.dll", // 执行语句
    ] { // 执行语句
        let path = dir.join(name); // 绑定变量 path
        if path.is_file() { // 条件判断
            let _ = load_library(path.as_os_str()); // 绑定变量 _
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

/// 本机运行库搜索目录。发布版优先使用 exe 同目录的离线包；开发与测试时也
/// 复用 Cargo 构建产物，避免为了跑单元测试重新联网下载几十 MB。
#[cfg(windows)] // 条件编译属性
fn ort_runtime_dirs() -> Vec<PathBuf> { // 定义函数 ort_runtime_dirs
    let mut dirs = Vec::new(); // 声明可变变量 dirs
    if let Ok(exe) = std::env::current_exe() { // 模式匹配条件分支
        if let Some(dir) = exe.parent() { // 模式匹配条件分支
            push_unique_path(&mut dirs, dir.to_path_buf()); // 调用 push_unique_path
            if let Some(build_dir) = dir.parent() { // 模式匹配条件分支
                push_unique_path(&mut dirs, build_dir.to_path_buf()); // 调用 push_unique_path
                if let Some(target_dir) = build_dir.parent() { // 模式匹配条件分支
                    push_unique_path(&mut dirs, target_dir.join("release")); // 调用 push_unique_path
                    push_unique_path(&mut dirs, target_dir.join("debug")); // 调用 push_unique_path
                    push_unique_path(&mut dirs, target_dir.join("release").join("deps")); // 调用 push_unique_path
                    push_unique_path(&mut dirs, target_dir.join("debug").join("deps")); // 调用 push_unique_path
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
    // 注意：绝不能搜索「当前工作目录」。通过任务计划 / 开机启动拉起时，
    // 工作目录常常是 C:\Windows\System32，那里正好有系统自带的旧版
    // onnxruntime.dll（Windows ML，1.10 / 1.17 等）。把它当成本应用的
    // GPU 运行库会让 ort 因版本不匹配直接 panic，而不是回退 CPU。
    #[cfg(test)] // 仅测试环境编译
    { // 开始代码块
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."); // 绑定变量 manifest
        push_unique_path(&mut dirs, manifest.join("target").join("release")); // 调用 push_unique_path
        push_unique_path(&mut dirs, manifest.join("target").join("debug")); // 调用 push_unique_path
    } // 结束代码块
    dirs // 执行语句
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn push_unique_path(paths: &mut Vec<PathBuf>, path: PathBuf) { // 定义函数 push_unique_path
    if !paths.iter().any(|existing| existing == &path) { // 条件判断
        paths.push(path); // 执行语句
    } // 结束代码块
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn system_directml_paths() -> Vec<PathBuf> { // 定义函数 system_directml_paths
    let mut paths = Vec::new(); // 声明可变变量 paths
    if let Some(windir) = std::env::var_os("WINDIR") { // 模式匹配条件分支
        let windir = PathBuf::from(windir); // 绑定变量 windir
        paths.push(windir.join("System32").join("DirectML.dll")); // 执行语句
        paths.push(windir.join("SysWOW64").join("DirectML.dll")); // 执行语句
    } // 结束代码块
    if let Some(system_root) = std::env::var_os("SystemRoot") { // 模式匹配条件分支
        let path = PathBuf::from(system_root) // 绑定变量 path
            .join("System32") // 调用方法 join
            .join("DirectML.dll"); // 调用方法 join
        if !paths.iter().any(|existing| existing == &path) { // 条件判断
            paths.push(path); // 执行语句
        } // 结束代码块
    } // 结束代码块
    paths // 执行语句
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn load_library(path: &std::ffi::OsStr) -> bool { // 定义函数 load_library
    use std::os::windows::ffi::OsStrExt; // 引入模块 std::os::windows::ffi::OsStrExt

    #[link(name = "kernel32")] // 编译属性配置
    extern "system" { // 执行语句
        fn LoadLibraryW(name: *const u16) -> isize; // 定义函数 LoadLibraryW
    } // 结束代码块
    let wide: Vec<u16> = path.encode_wide().chain(std::iter::once(0)).collect(); // 绑定变量 wide
    unsafe { LoadLibraryW(wide.as_ptr()) != 0 } // 不安全代码块
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn ort_cache_dir() -> std::path::PathBuf { // 定义函数 ort_cache_dir
    std::env::var_os("LOCALAPPDATA") // 字段/参数 std
        .map(std::path::PathBuf::from) // 映射转换值
        .unwrap_or_else(std::env::temp_dir) // 调用方法 unwrap_or_else
        .join("wallpaper-rs") // 调用方法 join
        .join("runtimes") // 调用方法 join
        .join("onnxruntime-directml") // 调用方法 join
        .join(ORT_RUNTIME_VERSION) // 调用方法 join
} // 结束代码块

/// `ort` / `ort-sys` 编译时绑定 ONNX Runtime 1.22 C API。缓存目录带 ORT 与
/// DirectML 版本号，应用升级运行库时自动下载新目录，成功后清理旧版本，既不
/// 永久复用过期运行库，也不会在 DLL 正被加载时原地覆盖。
///
/// DirectML 固定为 1.15.4：1.15.6 在部分 AMD 驱动上建会话时会以
/// `0x80070715`（资源类型不存在）失败。目录名同时带 DirectML 后缀，确保
/// 已缓存坏版本的机器在升级后重新下载。
#[cfg(windows)] // 条件编译属性
const ORT_RUNTIME_VERSION: &str = "1.22.0-dml1.15.4"; // 定义常量 ORT_RUNTIME_VERSION

#[cfg(windows)] // 条件编译属性
fn cleanup_old_ort_runtimes(current: &Path) { // 定义函数 cleanup_old_ort_runtimes
    let Some(root) = current.parent() else { // 绑定变量 Some
        return; // 返回结果
    }; // 结束代码块
    let Ok(entries) = std::fs::read_dir(root) else { // 绑定变量 Ok
        return; // 返回结果
    }; // 结束代码块
    for entry in entries.flatten() { // 遍历循环
        let path = entry.path(); // 绑定变量 path
        if path != current && path.is_dir() { // 条件判断
            let _ = std::fs::remove_dir_all(path); // 绑定变量 _
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

/// ONNX Runtime + DirectML 是可选 GPU 加速组件：主安装包不再内置。缺失时从应用
/// Release 资产的多个 GitHub 加速渠道按需下载并覆盖旧缓存，全部失败只回退 CPU。
#[cfg(windows)] // 条件编译属性
fn download_ort_gpu_pack(dir: &Path, cancel: Option<&AtomicBool>) -> Result<(), String> { // 定义函数 download_ort_gpu_pack
    if cancel.is_some_and(|flag| flag.load(Ordering::SeqCst)) { // 条件判断
        return Err("已取消".to_string()); // 返回结果
    } // 结束代码块
    let release = resolve_ort_gpu_pack(); // 绑定变量 release
    std::fs::create_dir_all(dir).map_err(|e| format!("创建 DirectML 缓存目录失败：{e}"))?; // 字段/参数 std
    let archive = dir.join("directml-runtime.zip"); // 绑定变量 archive
    let mut urls = Vec::new(); // 声明可变变量 urls
    for name in ["WALLPAPER_DIRECTML_URLS", "WALLPAPER_DIRECTML_URL"] { // 遍历循环
        if let Ok(list) = std::env::var(name) { // 模式匹配条件分支
            for url in list.split([',', ';', '\n', '\r', ' ', '\t']) { // 遍历循环
                let url = url.trim(); // 绑定变量 url
                if !url.is_empty() { // 条件判断
                    urls.push(url.to_string()); // 执行语句
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
    for prefix in wp_domain::config::mirrors::GITHUB_PROXIES { // 遍历循环
        urls.push(format!("{prefix}{}", release.url)); // 执行语句
    } // 结束代码块
    urls.push(release.url); // 执行语句
    let urls = order_zip_urls(urls); // 绑定变量 urls
    if urls.is_empty() { // 条件判断
        return Err("DirectML 运行库没有可用下载渠道，已回退 CPU".to_string()); // 返回结果
    } // 结束代码块

    let mut last = String::new(); // 声明可变变量 last
    for url in urls { // 遍历循环
        if cancel.is_some_and(|flag| flag.load(Ordering::SeqCst)) { // 条件判断
            let _ = std::fs::remove_file(&archive); // 绑定变量 _
            return Err("已取消".to_string()); // 返回结果
        } // 结束代码块
        match download_file(&url, &archive, &release.sha256, cancel) { // 模式匹配分支
            Ok(()) if is_zip(&archive) => { // 返回成功结果
                let stage = dir.join("stage"); // 绑定变量 stage
                let _ = std::fs::remove_dir_all(&stage); // 绑定变量 _
                std::fs::create_dir_all(&stage) // 字段/参数 std
                    .map_err(|e| format!("创建 DirectML 解压目录失败：{e}"))?; // 错误处理与转换
                if let Err(error) = extract_zip(&archive, &stage) { // 模式匹配条件分支
                    last = format!("{error}（{url}）"); // 赋值 last
                    let _ = std::fs::remove_dir_all(&stage); // 绑定变量 _
                    let _ = std::fs::remove_file(&archive); // 绑定变量 _
                    continue; // 跳过本轮继续循环
                } // 结束代码块
                let (Some(ort), Some(directml)) = ( // 解构绑定变量
                    find_file(&stage, "onnxruntime.dll", 4), // 调用 find_file
                    find_file(&stage, "DirectML.dll", 4), // 调用 find_file
                ) else { // 执行语句
                    last = format!("运行库包中缺少 onnxruntime.dll 或 DirectML.dll（{url}）"); // 赋值 last
                    let _ = std::fs::remove_dir_all(&stage); // 绑定变量 _
                    continue; // 跳过本轮继续循环
                }; // 结束代码块
                if let Err(error) = install_runtime_file(&directml, &dir.join("DirectML.dll")) { // 模式匹配条件分支
                    last = format!("{error}（{url}）"); // 赋值 last
                    let _ = std::fs::remove_dir_all(&stage); // 绑定变量 _
                    let _ = std::fs::remove_file(&archive); // 绑定变量 _
                    continue; // 跳过本轮继续循环
                } // 结束代码块
                for name in [ // 遍历循环
                    "onnxruntime_providers_shared.dll", // 执行语句
                    "msvcp140.dll", // 执行语句
                    "msvcp140_1.dll", // 执行语句
                    "vcruntime140.dll", // 执行语句
                    "vcruntime140_1.dll", // 执行语句
                ] { // 执行语句
                    if let Some(path) = find_file(&stage, name, 4) { // 模式匹配条件分支
                        let _ = install_runtime_file(&path, &dir.join(name)); // 绑定变量 _
                    } // 结束代码块
                } // 结束代码块
                if let Err(error) = install_runtime_file(&ort, &dir.join("onnxruntime.dll")) { // 模式匹配条件分支
                    last = format!("{error}（{url}）"); // 赋值 last
                    let _ = std::fs::remove_dir_all(&stage); // 绑定变量 _
                    let _ = std::fs::remove_file(&archive); // 绑定变量 _
                    continue; // 跳过本轮继续循环
                } // 结束代码块
                let _ = std::fs::remove_dir_all(&stage); // 绑定变量 _
                let _ = std::fs::remove_file(&archive); // 绑定变量 _
                return Ok(()); // 返回结果
            } // 结束代码块
            Ok(()) => { // 返回成功结果
                last = format!("下载内容不是有效的 zip（{url}）"); // 赋值 last
                let _ = std::fs::remove_file(&archive); // 绑定变量 _
            } // 结束代码块
            Err(error) => last = error, // 返回错误结果
        } // 结束代码块
    } // 结束代码块
    Err(format!( // 返回错误结果
        "DirectML 运行库下载失败，已回退 CPU（最后错误：{last}）" // 执行语句
    )) // 执行语句
} // 结束代码块

#[cfg(windows)] // 条件编译属性
struct OrtGpuPack { // 定义结构体 OrtGpuPack
    url: String, // 字段/参数 url
    sha256: String, // 字段/参数 sha256
} // 结束代码块

/// 优先从 GitHub API 直连取得运行库资产和 SHA-256；直连不可用时才并发尝试
/// 加速代理。全部失败时回退到内置版本；下载仍强制校验固定哈希。
#[cfg(windows)] // 条件编译属性
fn resolve_ort_gpu_pack() -> OrtGpuPack { // 定义函数 resolve_ort_gpu_pack
    const API: &str = "https://api.github.com/repos/shuying-code/wallpaper-rs/releases/latest"; // 定义常量 API
    const FALLBACK_URL: &str = "https://github.com/shuying-code/wallpaper-rs/releases/download/v0.15.17/wallpaper-rs-directml-runtime.zip"; // 定义常量 FALLBACK_URL
    const FALLBACK_SHA256: &str = // 定义常量 FALLBACK_SHA256
        "a8fdeac99ffd0ffb138f6647186941ab5ed901ded62065b00b51aec6c67bec83"; // 执行语句

    if let Some(pack) = query_ort_gpu_pack(API) { // 模式匹配条件分支
        return pack; // 返回结果
    } // 结束代码块
    let (tx, rx) = std::sync::mpsc::channel(); // 解构绑定变量
    for prefix in wp_domain::config::mirrors::GITHUB_PROXIES { // 遍历循环
        let url = format!("{prefix}{API}"); // 绑定变量 url
        let tx = tx.clone(); // 绑定变量 tx
        std::thread::spawn(move || { // 字段/参数 std
            let _ = tx.send(query_ort_gpu_pack(&url)); // 绑定变量 _
        }); // 结束代码块
    } // 结束代码块
    drop(tx); // 调用 drop
    rx.into_iter() // 执行语句
        .flatten() // 调用方法 flatten
        .next() // 调用方法 next
        .unwrap_or_else(|| OrtGpuPack { // 调用方法 unwrap_or_else
            url: FALLBACK_URL.to_string(), // 字段/参数 url
            sha256: FALLBACK_SHA256.to_string(), // 字段/参数 sha256
        }) // 结束代码块
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn query_ort_gpu_pack(api: &str) -> Option<OrtGpuPack> { // 定义函数 query_ort_gpu_pack
    let value = wp_domain::config::mirrors::fetch_github_json( // 绑定变量 value
        api, // 传入或列举 api
        concat!("wallpaper-rs/", env!("CARGO_PKG_VERSION")), // 执行语句
        Duration::from_secs(8), // 执行语句
        2 * 1024 * 1024, // 执行语句
    )?; // 错误向上传播
    let asset = value.get("assets")?.as_array()?.iter().find(|asset| { // 绑定变量 asset
        asset // 执行语句
            .get("name") // 调用方法 get
            .and_then(|value| value.as_str()) // 映射转换值
            .is_some_and(|name| name == "wallpaper-rs-directml-runtime.zip") // 调用方法 is_some_and
    })?; // 错误向上传播
    let url = asset.get("browser_download_url")?.as_str()?; // 绑定变量 url
    if !url.starts_with("https://github.com/shuying-code/wallpaper-rs/releases/download/") { // 条件判断
        return None; // 返回结果
    } // 结束代码块
    let sha256 = asset // 绑定变量 sha256
        .get("digest")? // 调用方法 get
        .as_str()? // 调用方法 as_str
        .strip_prefix("sha256:")? // 调用方法 strip_prefix
        .to_ascii_lowercase(); // 调用方法 to_ascii_lowercase
    if sha256.len() != 64 || !sha256.chars().all(|c| c.is_ascii_hexdigit()) { // 条件判断
        return None; // 返回结果
    } // 结束代码块
    Some(OrtGpuPack { // 构造有值选项
        url: url.to_string(), // 字段/参数 url
        sha256, // 传入或列举 sha256
    }) // 结束代码块
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn install_runtime_file(src: &Path, dest: &Path) -> Result<(), String> { // 定义函数 install_runtime_file
    if dest.exists() { // 条件判断
        let _ = std::fs::remove_file(dest); // 绑定变量 _
    } // 结束代码块
    std::fs::rename(src, dest) // 字段/参数 std
        .or_else(|_| std::fs::copy(src, dest).map(|_| ())) // 调用方法 or_else
        .map_err(|e| format!("安装 {} 失败：{e}", dest.display())) // 错误处理与转换
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn order_zip_urls(urls: Vec<String>) -> Vec<String> { // 定义函数 order_zip_urls
    use std::io::Read; // 引入模块 std::io::Read
    use std::sync::mpsc; // 引入模块 std::sync::mpsc
    use std::time::Instant; // 引入模块 std::time::Instant

    let (tx, rx) = mpsc::channel(); // 解构绑定变量
    for (index, url) in urls.iter().enumerate() { // 遍历循环
        let url = url.clone(); // 绑定变量 url
        let tx = tx.clone(); // 绑定变量 tx
        std::thread::spawn(move || { // 字段/参数 std
            let agent = ureq::AgentBuilder::new() // 绑定变量 agent
                .user_agent(concat!("wallpaper-rs/", env!("CARGO_PKG_VERSION"))) // 调用方法 user_agent
                .timeout_connect(Duration::from_secs(4)) // 调用方法 timeout_connect
                .timeout_read(Duration::from_secs(5)) // 调用方法 timeout_read
                .timeout(Duration::from_secs(8)) // 调用方法 timeout
                .build(); // 调用方法 build
            let started = Instant::now(); // 绑定变量 started
            let mut sample = Vec::new(); // 声明可变变量 sample
            let ok = agent // 绑定变量 ok
                .get(&url) // 调用方法 get
                .set("Range", "bytes=0-4095") // 调用方法 set
                .call() // 调用方法 call
                .ok() // 调用方法 ok
                .and_then(|resp| resp.into_reader().take(4096).read_to_end(&mut sample).ok()) // 映射转换值
                .is_some_and(|_| sample.starts_with(&[0x50, 0x4B, 0x03, 0x04])); // 调用方法 is_some_and
            let _ = tx.send((index, ok.then(|| started.elapsed()), url)); // 绑定变量 _
        }); // 结束代码块
    } // 结束代码块
    drop(tx); // 调用 drop
    let mut available = Vec::new(); // 声明可变变量 available
    let mut unavailable = Vec::new(); // 声明可变变量 unavailable
    for (index, elapsed, url) in rx { // 遍历循环
        if let Some(elapsed) = elapsed { // 模式匹配条件分支
            available.push((index, elapsed, url)); // 执行语句
        } else { // 否则分支
            unavailable.push((index, url)); // 执行语句
        } // 结束代码块
    } // 结束代码块
    available.sort_by_key(|(_, elapsed, _)| *elapsed); // 执行语句
    unavailable.sort_by_key(|(index, _)| *index); // 执行语句
    available // 执行语句
        .into_iter() // 调用方法 into_iter
        .map(|(_, _, url)| url) // 映射转换值
        .chain(unavailable.into_iter().map(|(_, url)| url)) // 调用方法 chain
        .collect() // 收集为集合
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn download_file( // 定义函数 download_file
    url: &str, // 字段/参数 url
    dest: &Path, // 字段/参数 dest
    expected_sha256: &str, // 字段/参数 expected_sha256
    cancel: Option<&AtomicBool>, // 字段/参数 cancel
) -> Result<(), String> { // 执行语句
    use sha2::{Digest, Sha256}; // 引入模块 sha2::
    use std::io::{Read, Write}; // 引入模块 std::io::

    const MAX_ORT_BYTES: u64 = 64 * 1024 * 1024; // 定义常量 MAX_ORT_BYTES
    if expected_sha256.len() != 64 // 条件判断
        || !expected_sha256 // 执行语句
            .chars() // 调用方法 chars
            .all(|character| character.is_ascii_hexdigit()) // 调用方法 all
    { // 开始代码块
        return Err("DirectML 运行库缺少有效的 SHA-256，已拒绝下载".to_string()); // 返回结果
    } // 结束代码块
    if cancel.is_some_and(|flag| flag.load(Ordering::SeqCst)) { // 条件判断
        return Err("已取消".to_string()); // 返回结果
    } // 结束代码块
    let agent = ureq::AgentBuilder::new() // 绑定变量 agent
        .user_agent(concat!("wallpaper-rs/", env!("CARGO_PKG_VERSION"))) // 调用方法 user_agent
        .timeout_connect(Duration::from_secs(20)) // 调用方法 timeout_connect
        .timeout_read(Duration::from_secs(60)) // 调用方法 timeout_read
        .timeout(Duration::from_secs(600)) // 调用方法 timeout
        .build(); // 调用方法 build
    let resp = agent // 绑定变量 resp
        .get(url) // 调用方法 get
        .call() // 调用方法 call
        .map_err(|e| format!("下载 DirectML 运行库失败：{e}"))?; // 错误处理与转换
    let tmp = dest.with_extension("part"); // 绑定变量 tmp
    let result = (|| -> Result<(), String> { // 绑定变量 result
        let mut file = // 声明可变变量 file
            std::fs::File::create(&tmp).map_err(|e| format!("创建运行库临时文件失败：{e}"))?; // 字段/参数 std
        let mut reader = resp.into_reader(); // 声明可变变量 reader
        let mut hasher = Sha256::new(); // 声明可变变量 hasher
        let mut total = 0u64; // 声明可变变量 total
        let mut buf = [0u8; 64 * 1024]; // 声明可变变量 buf
        loop { // 持续循环
            if cancel.is_some_and(|flag| flag.load(Ordering::SeqCst)) { // 条件判断
                return Err("已取消".to_string()); // 返回结果
            } // 结束代码块
            let n = reader // 绑定变量 n
                .read(&mut buf) // 调用方法 read
                .map_err(|e| format!("下载 DirectML 运行库中断：{e}"))?; // 错误处理与转换
            if n == 0 { // 条件判断
                break; // 跳出循环
            } // 结束代码块
            total = total.saturating_add(n as u64); // 赋值 total
            if total > MAX_ORT_BYTES { // 条件判断
                return Err("DirectML 运行库超过 64 MiB 上限，已拒绝".to_string()); // 返回结果
            } // 结束代码块
            file.write_all(&buf[..n]) // 执行语句
                .map_err(|e| format!("写入 DirectML 运行库失败：{e}"))?; // 错误处理与转换
            hasher.update(&buf[..n]); // 执行语句
        } // 结束代码块
        file.flush() // 执行语句
            .map_err(|e| format!("写入 DirectML 运行库失败：{e}"))?; // 错误处理与转换
        drop(file); // 调用 drop
        let got = format!("{:x}", hasher.finalize()); // 绑定变量 got
        if !got.eq_ignore_ascii_case(expected_sha256) { // 条件判断
            return Err(format!( // 返回结果
                "DirectML 运行库 SHA-256 校验失败（得到 {got}），可能是镜像被篡改或内容已更新" // 执行语句
            )); // 执行语句
        } // 结束代码块
        if dest.exists() { // 条件判断
            std::fs::remove_file(dest).map_err(|e| format!("替换旧 DirectML 运行库失败：{e}"))?; // 字段/参数 std
        } // 结束代码块
        std::fs::rename(&tmp, dest).map_err(|e| format!("保存 DirectML 运行库失败：{e}"))?; // 字段/参数 std
        Ok(()) // 返回成功结果
    })(); // 执行语句
    if result.is_err() { // 条件判断
        let _ = std::fs::remove_file(&tmp); // 绑定变量 _
    } // 结束代码块
    result // 执行语句
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn is_zip(path: &Path) -> bool { // 定义函数 is_zip
    use std::io::Read; // 引入模块 std::io::Read

    let mut buf = [0u8; 4]; // 声明可变变量 buf
    std::fs::File::open(path) // 字段/参数 std
        .and_then(|mut f| f.read_exact(&mut buf)) // 映射转换值
        .map(|_| buf == [0x50, 0x4B, 0x03, 0x04]) // 映射转换值
        .unwrap_or(false) // 调用方法 unwrap_or
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn extract_zip(archive: &Path, dir: &Path) -> Result<(), String> { // 定义函数 extract_zip
    use std::os::windows::process::CommandExt; // 引入模块 std::os::windows::process::CommandExt
    use std::process::Command; // 引入模块 std::process::Command

    const CREATE_NO_WINDOW: u32 = 0x0800_0000; // 定义常量 CREATE_NO_WINDOW
    let mut cmd = Command::new("tar"); // 声明可变变量 cmd
    cmd.arg("-xf").arg(archive).arg("-C").arg(dir); // 执行语句
    cmd.creation_flags(CREATE_NO_WINDOW); // 执行语句
    let status = cmd // 绑定变量 status
        .status() // 调用方法 status
        .map_err(|e| format!("调用系统 tar 解压 DirectML 失败：{e}"))?; // 错误处理与转换
    if status.success() { // 条件判断
        Ok(()) // 返回成功结果
    } else { // 否则分支
        Err("系统 tar 无法解压 DirectML 运行库包".to_string()) // 返回错误结果
    } // 结束代码块
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn find_file(dir: &Path, name: &str, depth: usize) -> Option<PathBuf> { // 定义函数 find_file
    if depth == 0 { // 条件判断
        return None; // 返回结果
    } // 结束代码块
    for entry in std::fs::read_dir(dir).ok()?.flatten() { // 遍历循环
        let path = entry.path(); // 绑定变量 path
        if path.is_file() // 条件判断
            && path // 执行语句
                .file_name() // 调用方法 file_name
                .is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case(name)) // 调用方法 is_some_and
        { // 开始代码块
            return Some(path); // 返回结果
        } // 结束代码块
        if path.is_dir() { // 条件判断
            if let Some(found) = find_file(&path, name, depth - 1) { // 模式匹配条件分支
                return Some(found); // 返回结果
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
    None // 空选项值
} // 结束代码块

fn tract_tensor_slice(t: &TValue) -> Result<Vec<f32>, String> { // 定义函数 tract_tensor_slice
    let view = t // 绑定变量 view
        .to_plain_array_view::<f32>() // 调用方法 to_plain_array_view
        .map_err(|e| format!("读取 CPU 模型输出失败：{e}"))?; // 错误处理与转换
    view.as_slice() // 执行语句
        .map(<[f32]>::to_vec) // 映射转换值
        .ok_or_else(|| "CPU 模型输出不是连续内存".to_string()) // 错误处理与转换
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*

    const YUNET: &[u8] = // 定义常量 YUNET
        include_bytes!("../../../assets/models/face_detection_yunet_2023mar.onnx"); // 执行语句
    const SFACE: &[u8] = // 定义常量 SFACE
        include_bytes!("../../../assets/models/face_recognition_sface_2021dec.onnx"); // 执行语句

    #[test] // 单元测试用例标记
    fn cpu_yunet_runs_with_all_outputs() { // 定义函数 cpu_yunet_runs_with_all_outputs
        let mut session = InferenceSession::from_bytes_cpu(YUNET, "YuNet").unwrap(); // 声明可变变量 session
        let outputs = session // 绑定变量 outputs
            .run(&vec![0.0; 3 * 640 * 640], [1, 3, 640, 640]) // 调用方法 run
            .unwrap(); // 提取结果值
        assert_eq!(outputs.len(), 12); // 断言校验结果
        assert_eq!(outputs[0].len(), 80 * 80); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn cpu_sface_runs_with_128_dimensions() { // 定义函数 cpu_sface_runs_with_128_dimensions
        let mut session = InferenceSession::from_bytes_cpu(SFACE, "SFace").unwrap(); // 声明可变变量 session
        let outputs = session // 绑定变量 outputs
            .run(&vec![0.0; 3 * 112 * 112], [1, 3, 112, 112]) // 调用方法 run
            .unwrap(); // 提取结果值
        assert_eq!(outputs.len(), 1); // 断言校验结果
        assert_eq!(outputs[0].len(), 128); // 断言校验结果
        assert!(outputs[0].iter().all(|v| v.is_finite())); // 断言校验结果
    } // 结束代码块

    #[cfg(windows)] // 条件编译属性
    #[test] // 单元测试用例标记
    fn ort_version_parser_matches_runtime_contract() { // 定义函数 ort_version_parser_matches_runtime_contract
        assert_eq!(ort_minor_version("1.22.0"), Some(22)); // 断言校验结果
        assert_eq!(ort_minor_version("1.10.0"), Some(10)); // 断言校验结果
        assert_eq!(ort_minor_version("1.17.2504.1701"), Some(17)); // 断言校验结果
        assert_eq!(ort_minor_version("not-a-version"), None); // 断言校验结果
    } // 结束代码块

    #[cfg(windows)] // 条件编译属性
    #[test] // 单元测试用例标记
    fn preferred_backend_loads_and_runs() { // 定义函数 preferred_backend_loads_and_runs
        let mut detector = InferenceSession::from_bytes(YUNET, "YuNet").unwrap(); // 声明可变变量 detector
        let outputs = detector // 绑定变量 outputs
            .run(&vec![0.0; 3 * 640 * 640], [1, 3, 640, 640]) // 调用方法 run
            .unwrap(); // 提取结果值
        assert_eq!(outputs.len(), 12); // 断言校验结果

        let mut recognizer = InferenceSession::from_bytes(SFACE, "SFace").unwrap(); // 声明可变变量 recognizer
        let features = recognizer // 绑定变量 features
            .run(&vec![0.0; 3 * 112 * 112], [1, 3, 112, 112]) // 调用方法 run
            .unwrap(); // 提取结果值
        assert_eq!(features.len(), 1); // 断言校验结果
        assert_eq!(features[0].len(), 128); // 断言校验结果

        if let Some(reason) = detector.fallback_reason() { // 模式匹配条件分支
            assert_eq!(detector.backend(), ComputeBackend::Cpu); // 断言校验结果
            assert!(!reason.is_empty()); // 断言校验结果
        } // 结束代码块
        if let Some(reason) = recognizer.fallback_reason() { // 模式匹配条件分支
            assert_eq!(recognizer.backend(), ComputeBackend::Cpu); // 断言校验结果
            assert!(!reason.is_empty()); // 断言校验结果
        } // 结束代码块
    } // 结束代码块

    #[cfg(windows)] // 条件编译属性
    #[test] // 单元测试用例标记
    #[ignore = "requires a usable DirectML GPU; compares GPU and CPU feature numerics"] // 默认忽略此测试
    fn directml_features_match_cpu() { // 定义函数 directml_features_match_cpu
        let input: Vec<f32> = (0..3 * 112 * 112) // 绑定变量 input
            .map(|i| ((i * 37 % 251) as f32) / 255.0) // 映射转换值
            .collect(); // 收集为集合
        let mut cpu = InferenceSession::from_bytes_cpu(SFACE, "SFace").unwrap(); // 声明可变变量 cpu
        let mut gpu = InferenceSession::from_bytes(SFACE, "SFace").unwrap(); // 声明可变变量 gpu
        assert_eq!( // 断言校验结果
            gpu.backend(), // 执行语句
            ComputeBackend::DirectMl, // 执行语句
            "DirectML 不可用：{:?}", // 执行语句
            gpu.fallback_reason() // 执行语句
        ); // 执行语句
        let a = cpu.run(&input, [1, 3, 112, 112]).unwrap().remove(0); // 绑定变量 a
        let b = gpu.run(&input, [1, 3, 112, 112]).unwrap().remove(0); // 绑定变量 b
        assert_eq!(a.len(), b.len()); // 断言校验结果
        let dot = a.iter().zip(&b).map(|(x, y)| x * y).sum::<f32>(); // 绑定变量 dot
        let norm_a = a.iter().map(|x| x * x).sum::<f32>().sqrt(); // 绑定变量 norm_a
        let norm_b = b.iter().map(|x| x * x).sum::<f32>().sqrt(); // 绑定变量 norm_b
        let cosine = dot / (norm_a * norm_b).max(f32::EPSILON); // 绑定变量 cosine
        assert!( // 断言校验结果
            cosine > 0.9999, // 执行语句
            "DirectML and CPU features diverged: cosine={cosine}" // 执行语句
        ); // 执行语句
    } // 结束代码块

    #[cfg(windows)] // 条件编译属性
    #[test] // 单元测试用例标记
    fn directml_runtime_error_switches_to_cpu() { // 定义函数 directml_runtime_error_switches_to_cpu
        let mut session = InferenceSession::from_static(SFACE, "SFace").unwrap(); // 声明可变变量 session
        if session.backend() != ComputeBackend::DirectMl { // 条件判断
            return; // 返回结果
        } // 结束代码块
        let error = session // 绑定变量 error
            .run(&vec![0.0; 3 * 113 * 112], [1, 3, 113, 112]) // 调用方法 run
            .expect_err("the fixed-shape model must reject a wrong input shape"); // 调用方法 expect_err
        assert!(!error.is_empty()); // 断言校验结果
        assert_eq!(session.backend(), ComputeBackend::Cpu); // 断言校验结果
        assert!(session // 断言校验结果
            .fallback_reason() // 调用方法 fallback_reason
            .is_some_and(|reason| reason.contains("DirectML 推理失败"))); // 调用方法 is_some_and
    } // 结束代码块
} // 结束代码块
