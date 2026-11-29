//! 人脸模型推理后端。
//!
//! Windows 上优先使用 ONNX Runtime 的 DirectML Execution Provider，同一份
//! 代码即可调用 NVIDIA / AMD / Intel 的 DirectX 12 GPU；DirectML 初始化、
//! 建会话或首次推理失败时回退到纯 Rust 的 tract CPU，保证摄像头线程不会因
//! 显卡驱动、虚拟机或远程桌面环境直接退出。其他平台继续使用 tract。

use std::path::{Path, PathBuf};
use std::sync::Arc;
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
            let model = load_tract(bytes)
                .map_err(|e| format!("{model_name}加载失败：{e}"))?;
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
fn run_directml(
    session: &mut ort::session::Session,
    input: &[f32],
    shape: [usize; 4],
) -> Result<Vec<Vec<f32>>, String> {
    let tensor = ort::value::Tensor::from_array((shape, input.to_vec().into_boxed_slice()))
        .map_err(|e| format!("准备 DirectML 输入失败：{e}"))?;
    let outputs = session
        .run(ort::inputs![tensor])
        .map_err(|e| format!("DirectML 推理失败：{e}"))?;
    outputs
        .iter()
        .map(|(_, value)| {
            value
                .try_extract_tensor::<f32>()
                .map(|(_, data)| data.to_vec())
                .map_err(|e| format!("读取 DirectML 输出失败：{e}"))
        })
        .collect()
}

fn run_tract(
    model: &mut Arc<TypedRunnableModel>,
    input: &[f32],
    shape: [usize; 4],
) -> Result<Vec<Vec<f32>>, String> {
    let tensor =
        Tensor::from_shape(&shape, input).map_err(|e| format!("准备模型输入失败：{e}"))?;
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
fn load_directml(bytes: &[u8]) -> Result<ort::session::Session, String> {
    use ort::{
        execution_providers::DirectMLExecutionProvider,
        session::{builder::GraphOptimizationLevel, Session},
    };
    use std::sync::OnceLock;

    static ORT_ENV: OnceLock<Result<(), String>> = OnceLock::new();
    ORT_ENV
        .get_or_init(|| {
            ort::init()
                .with_name("wallpaper-rs-face")
                .commit()
                .map(|_| ())
                .map_err(|e| format!("初始化 ONNX Runtime 失败：{e}"))
        })
        .clone()?;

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
        include_bytes!("../../assets/models/face_detection_yunet_2023mar.onnx");
    const SFACE: &[u8] =
        include_bytes!("../../assets/models/face_recognition_sface_2021dec.onnx");

    #[test]
    fn cpu_yunet_runs_with_all_outputs() {
        let mut session = InferenceSession::from_bytes_cpu(YUNET, "YuNet").unwrap();
        let outputs = session.run(&vec![0.0; 3 * 640 * 640], [1, 3, 640, 640]).unwrap();
        assert_eq!(outputs.len(), 12);
        assert_eq!(outputs[0].len(), 80 * 80);
    }

    #[test]
    fn cpu_sface_runs_with_128_dimensions() {
        let mut session = InferenceSession::from_bytes_cpu(SFACE, "SFace").unwrap();
        let outputs = session.run(&vec![0.0; 3 * 112 * 112], [1, 3, 112, 112]).unwrap();
        assert_eq!(outputs.len(), 1);
        assert_eq!(outputs[0].len(), 128);
        assert!(outputs[0].iter().all(|v| v.is_finite()));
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
        if gpu.backend() != ComputeBackend::DirectMl {
            return;
        }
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
