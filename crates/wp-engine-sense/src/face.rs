//! 本地人脸检测、对齐与特征库。
//!
//! 推理使用 YuNet（MIT）与 SFace / ArcFace（Apache-2.0）。Windows 优先
//! 走 ONNX Runtime DirectML（NVIDIA / AMD / Intel GPU），不可用时自动
//! 回退到纯 Rust 的 `tract-onnx`；其他平台使用 tract CPU。
//! YuNet 检测模型编译进可执行文件；特征模型按需下载/导入到本机配置目录。
//! 用户人脸只保存到本机配置目录。

use image::{Rgb, RgbImage}; // 引入模块 image::
use serde::{Deserialize, Serialize}; // 引入模块 serde::
use std::path::{Path, PathBuf}; // 引入模块 std::path::

use crate::infer::{ComputeBackend, InferenceSession}; // 引入模块 crate::infer::
use wp_domain::domain::sense::model::FaceModelKind; // 引入模块 wp_domain::domain::sense::model::Face...

const YUNET: &[u8] = include_bytes!("../../../assets/models/face_detection_yunet_2023mar.onnx"); // 定义常量 YUNET
const DET_SIZE: usize = 640; // 定义常量 DET_SIZE
/// 检测阈值。低于 0.75 会让逆光 / 夜间画面也能进入后续质量筛选；
/// 真正用于身份比对的人脸还会再按尺寸、检测分和清晰度过滤。
const DETECT_SCORE: f32 = 0.68; // 定义常量 DETECT_SCORE
const ALIGN_SIZE: usize = 112; // 定义常量 ALIGN_SIZE
const EMBED_INPUT: [[f32; 2]; 5] = [ // 定义常量 EMBED_INPUT
    [38.2946, 51.6963], // 执行语句
    [73.5318, 51.5014], // 执行语句
    [56.0252, 71.7366], // 执行语句
    [41.5493, 92.3655], // 执行语句
    [70.7299, 92.2041], // 执行语句
]; // 执行语句
const DET_STRIDES: [usize; 3] = [8, 16, 32]; // 定义常量 DET_STRIDES

/// 一张检测到的人脸。坐标相对原始画面，范围 0–1。
#[derive(Clone, Debug, PartialEq)] // 派生常用特征实现
pub struct FaceDetection { // 定义结构体 FaceDetection
    pub bbox: (f32, f32, f32, f32), // 字段/参数 bbox
    pub landmarks: [[f32; 2]; 5], // 字段/参数 landmarks
    pub score: f32, // 字段/参数 score
} // 结束代码块

pub use wp_domain::contracts::sense::FacePose; // 引入模块 wp_domain::contracts::sense::FacePose

/// 由 YuNet 的 5 个关键点估算的头部姿态。
///
/// `yaw` 以两眼间距归一化：正脸约为 0，鼻尖偏向画面左 / 右时会变为负 / 正。
/// `pitch` 是鼻尖在“眼睛—嘴角”之间的相对高度，用于和正面基线做差，
/// 避免不同摄像头安装高度造成绝对阈值失效。
#[derive(Clone, Copy, Debug, Default, PartialEq)] // 派生常用特征实现
pub struct PoseEstimate { // 定义结构体 PoseEstimate
    pub yaw: f32, // 字段/参数 yaw
    pub pitch: f32, // 字段/参数 pitch
} // 结束代码块

/// 根据人脸框和关键点估算头部姿态。
pub fn estimate_pose(face: &FaceDetection) -> PoseEstimate { // 定义公开函数 estimate_pose
    let [right_eye, left_eye, nose, right_mouth, left_mouth] = face.landmarks; // 解构绑定变量
    let eye_mid = ( // 绑定变量 eye_mid
        (right_eye[0] + left_eye[0]) * 0.5, // 执行语句
        (right_eye[1] + left_eye[1]) * 0.5, // 执行语句
    ); // 执行语句
    let mouth_mid = ( // 绑定变量 mouth_mid
        (right_mouth[0] + left_mouth[0]) * 0.5, // 执行语句
        (right_mouth[1] + left_mouth[1]) * 0.5, // 执行语句
    ); // 执行语句
    let interocular = ((right_eye[0] - left_eye[0]).powi(2) + (right_eye[1] - left_eye[1]).powi(2)) // 绑定变量 interocular
        .sqrt() // 调用方法 sqrt
        .max(1.0); // 调用方法 max
    let eye_mouth = (mouth_mid.1 - eye_mid.1).abs().max(1.0); // 绑定变量 eye_mouth
    PoseEstimate { // 构造或分支 PoseEstimate
        yaw: (nose[0] - eye_mid.0) / interocular, // 字段/参数 yaw
        pitch: (nose[1] - eye_mid.1) / eye_mouth, // 字段/参数 pitch
    } // 结束代码块
} // 结束代码块

/// 当前姿态是否满足目标步骤。抬头 / 低头以正面样本为基线做相对判断。
pub fn pose_matches(target: FacePose, pose: PoseEstimate, front: Option<PoseEstimate>) -> bool { // 定义公开函数 pose_matches
    match target { // 模式匹配分支
        FacePose::Front => pose.yaw.abs() <= 0.12, // 匹配分支处理
        FacePose::Left => pose.yaw <= -0.16, // 匹配分支处理
        FacePose::Right => pose.yaw >= 0.16, // 匹配分支处理
        FacePose::Up => front // 匹配分支处理
            .map(|base| pose.pitch <= base.pitch - 0.045) // 映射转换值
            .unwrap_or(false), // 调用方法 unwrap_or
        FacePose::Down => front // 匹配分支处理
            .map(|base| pose.pitch >= base.pitch + 0.045) // 映射转换值
            .unwrap_or(false), // 调用方法 unwrap_or
    } // 结束代码块
} // 结束代码块

/// 给出下一步提示；无法满足目标时告诉用户往哪个方向调整。
pub fn pose_hint(target: FacePose, pose: PoseEstimate, front: Option<PoseEstimate>) -> String { // 定义公开函数 pose_hint
    match target { // 模式匹配分支
        FacePose::Front => { // 匹配分支处理
            if pose.yaw < -0.12 { // 条件判断
                "请把头稍微向右转回，正对镜头".to_string() // 执行语句
            } else if pose.yaw > 0.12 { // 否则若满足条件
                "请把头稍微向左转回，正对镜头".to_string() // 执行语句
            } else { // 否则分支
                target.instruction().to_string() // 执行语句
            } // 结束代码块
        } // 结束代码块
        FacePose::Left => { // 匹配分支处理
            if pose.yaw > -0.16 { // 条件判断
                "请继续把脸转向画面左侧".to_string() // 执行语句
            } else { // 否则分支
                target.instruction().to_string() // 执行语句
            } // 结束代码块
        } // 结束代码块
        FacePose::Right => { // 匹配分支处理
            if pose.yaw < 0.16 { // 条件判断
                "请继续把脸转向画面右侧".to_string() // 执行语句
            } else { // 否则分支
                target.instruction().to_string() // 执行语句
            } // 结束代码块
        } // 结束代码块
        FacePose::Up => match front { // 匹配分支处理
            None => "先完成正面采样，再做抬头动作".to_string(), // 匹配分支处理
            Some(base) if pose.pitch <= base.pitch - 0.045 => target.instruction().to_string(), // 构造有值选项
            Some(_) => "请稍微抬头（视线保持看向镜头）".to_string(), // 构造有值选项
        }, // 结束代码块
        FacePose::Down => match front { // 匹配分支处理
            None => "先完成正面采样，再低头".to_string(), // 匹配分支处理
            Some(base) if pose.pitch >= base.pitch + 0.045 => target.instruction().to_string(), // 构造有值选项
            Some(_) => "请稍微低头（视线保持看向镜头）".to_string(), // 构造有值选项
        }, // 结束代码块
    } // 结束代码块
} // 结束代码块

/// 本地特征库中的一次匹配。
#[derive(Clone, Debug, PartialEq)] // 派生常用特征实现
pub struct FaceMatch { // 定义结构体 FaceMatch
    pub name: String, // 字段/参数 name
    pub similarity: f32, // 字段/参数 similarity
} // 结束代码块

/// 一条本地人脸档案。每位用户可保存多张样本，匹配时取最高分。
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)] // 派生常用特征实现
pub struct FaceProfile { // 定义结构体 FaceProfile
    pub name: String, // 字段/参数 name
    pub embeddings: Vec<Vec<f32>>, // 字段/参数 embeddings
    /// 该档案由哪种特征模型生成。旧档案没有此字段时按 SFace 处理；
    /// 不同模型的特征空间不可比较，匹配时按模型隔离。
    #[serde(default)] // 序列化/反序列化属性
    pub model: FaceModelKind, // 字段/参数 model
    #[serde(default)] // 序列化/反序列化属性
    pub thumbnail: Option<String>, // 字段/参数 thumbnail
    #[serde(default)] // 序列化/反序列化属性
    pub created_ms: u64, // 字段/参数 created_ms
    #[serde(default)] // 序列化/反序列化属性
    pub updated_ms: u64, // 字段/参数 updated_ms
} // 结束代码块

impl FaceProfile { // 实现方法或特征
    pub fn best_similarity(&self, query: &[f32]) -> f32 { // 定义公开函数 best_similarity
        self.embeddings // 执行语句
            .iter() // 调用方法 iter
            .map(|e| cosine(query, e)) // 映射转换值
            .fold(f32::NEG_INFINITY, f32::max) // 调用方法 fold
    } // 结束代码块
} // 结束代码块

/// 本地人脸库。只保存特征向量与小尺寸对齐缩略图，不上传任何数据。
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)] // 派生常用特征实现
pub struct FaceStore { // 定义结构体 FaceStore
    #[serde(default = "store_version")] // 序列化/反序列化属性
    pub version: u32, // 字段/参数 version
    #[serde(default)] // 序列化/反序列化属性
    pub faces: Vec<FaceProfile>, // 字段/参数 faces
} // 结束代码块

fn store_version() -> u32 { // 定义函数 store_version
    1 // 执行语句
} // 结束代码块

impl Default for FaceStore { // 实现方法或特征
    fn default() -> Self { // 定义函数 default
        Self { // 构造或分支 Self
            version: store_version(), // 字段/参数 version
            faces: Vec::new(), // 字段/参数 faces
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

impl FaceStore { // 实现方法或特征
    pub fn gallery_path() -> PathBuf { // 定义公开函数 gallery_path
        wp_domain::config::config_dir() // 字段/参数 wp_domain
            .join("faces") // 调用方法 join
            .join("gallery.json") // 调用方法 join
    } // 结束代码块

    pub fn face_dir() -> PathBuf { // 定义公开函数 face_dir
        wp_domain::config::config_dir().join("faces") // 字段/参数 wp_domain
    } // 结束代码块

    pub fn load() -> Self { // 定义公开函数 load
        Self::load_from(&Self::gallery_path()) // 执行语句
    } // 结束代码块

    pub fn load_from(path: &Path) -> Self { // 定义公开函数 load_from
        let mut store = std::fs::read_to_string(path) // 声明可变变量 store
            .ok() // 调用方法 ok
            .and_then(|s| serde_json::from_str::<Self>(&s).ok()) // 映射转换值
            .unwrap_or_default(); // 调用方法 unwrap_or_default
        store.faces.retain(|f| { // 执行语句
            let dim = f.model.embed_dim(); // 绑定变量 dim
            !f.name.trim().is_empty() // 执行语句
                && f.embeddings // 执行语句
                    .iter() // 调用方法 iter
                    .any(|e| e.len() == dim && e.iter().all(|v| v.is_finite())) // 调用方法 any
        }); // 结束代码块
        for face in &mut store.faces { // 遍历循环
            let dim = face.model.embed_dim(); // 绑定变量 dim
            face.embeddings // 执行语句
                .retain(|e| e.len() == dim && e.iter().all(|v| v.is_finite())); // 调用方法 retain
            for e in &mut face.embeddings { // 遍历循环
                normalize(e); // 调用 normalize
            } // 结束代码块
        } // 结束代码块
        store // 执行语句
    } // 结束代码块

    pub fn save(&self) -> Result<(), String> { // 定义公开函数 save
        self.save_to(&Self::gallery_path()) // 调用 save_to
    } // 结束代码块

    pub fn save_to(&self, path: &Path) -> Result<(), String> { // 定义公开函数 save_to
        if let Some(dir) = path.parent() { // 模式匹配条件分支
            std::fs::create_dir_all(dir).map_err(|e| format!("创建人脸目录失败：{e}"))?; // 字段/参数 std
        } // 结束代码块
        let json = // 绑定变量 json
            serde_json::to_string_pretty(self).map_err(|e| format!("序列化人脸库失败：{e}"))?; // 字段/参数 serde_json
        let tmp = path.with_extension("json.tmp"); // 绑定变量 tmp
        std::fs::write(&tmp, json.as_bytes()).map_err(|e| format!("写入人脸库失败：{e}"))?; // 字段/参数 std
        if std::fs::rename(&tmp, path).is_err() { // 条件判断
            let _ = std::fs::remove_file(&tmp); // 绑定变量 _
            return Err("替换人脸库文件失败".to_string()); // 返回结果
        } // 结束代码块
        Ok(()) // 返回成功结果
    } // 结束代码块

    pub fn names(&self) -> Vec<String> { // 定义公开函数 names
        self.faces.iter().map(|f| f.name.clone()).collect() // 执行语句
    } // 结束代码块

    pub fn get(&self, name: &str) -> Option<&FaceProfile> { // 定义公开函数 get
        self.faces.iter().find(|f| f.name == name) // 执行语句
    } // 结束代码块

    pub fn get_for(&self, name: &str, model: FaceModelKind) -> Option<&FaceProfile> { // 定义公开函数 get_for
        self.faces // 执行语句
            .iter() // 调用方法 iter
            .find(|f| f.name == name && f.model == model) // 调用方法 find
    } // 结束代码块

    /// 指定模型可用的档案。两套模型各自匹配，特征空间不会混用。
    pub fn faces_for(&self, model: FaceModelKind) -> Vec<&FaceProfile> { // 定义公开函数 faces_for
        self.faces.iter().filter(|f| f.model == model).collect() // 执行语句
    } // 结束代码块

    pub fn has_model(&self, model: FaceModelKind) -> bool { // 定义公开函数 has_model
        self.faces.iter().any(|f| f.model == model) // 执行语句
    } // 结束代码块

    pub fn remove(&mut self, name: &str, model: FaceModelKind) -> bool { // 定义公开函数 remove
        let thumbnail = self.get_for(name, model).and_then(|f| f.thumbnail.clone()); // 绑定变量 thumbnail
        let before = self.faces.len(); // 绑定变量 before
        self.faces.retain(|f| !(f.name == name && f.model == model)); // 执行语句
        let removed = self.faces.len() != before; // 绑定变量 removed
        if removed { // 条件判断
            if let Some(rel) = thumbnail { // 模式匹配条件分支
                // 同名的另一模型档案可能仍在引用旧版共享缩略图；
                // 只有没有其它档案引用时才删除文件。
                let still_used = self // 绑定变量 still_used
                    .faces // 调用方法 faces
                    .iter() // 调用方法 iter
                    .any(|f| f.thumbnail.as_deref() == Some(rel.as_str())); // 调用方法 any
                if !still_used { // 条件判断
                    let _ = std::fs::remove_file(Self::face_dir().join(rel)); // 绑定变量 _
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        removed // 执行语句
    } // 结束代码块

    /// 删除同名用户在两个模型下的全部档案。双模型录入后按「人」删除更符合
    /// 界面语义，避免只删掉其中一套特征后仍能识别。
    pub fn remove_name(&mut self, name: &str) -> usize { // 定义公开函数 remove_name
        let thumbnails: Vec<String> = self // 绑定变量 thumbnails
            .faces // 调用方法 faces
            .iter() // 调用方法 iter
            .filter(|f| f.name == name) // 按条件过滤
            .filter_map(|f| f.thumbnail.clone()) // 调用方法 filter_map
            .collect(); // 收集为集合
        let before = self.faces.len(); // 绑定变量 before
        self.faces.retain(|f| f.name != name); // 执行语句
        let removed = before - self.faces.len(); // 绑定变量 removed
        for rel in thumbnails { // 遍历循环
            let still_used = self // 绑定变量 still_used
                .faces // 调用方法 faces
                .iter() // 调用方法 iter
                .any(|f| f.thumbnail.as_deref() == Some(rel.as_str())); // 调用方法 any
            if !still_used { // 条件判断
                let _ = std::fs::remove_file(Self::face_dir().join(rel)); // 绑定变量 _
            } // 结束代码块
        } // 结束代码块
        removed // 执行语句
    } // 结束代码块

    /// 新增或替换一位用户。缩略图写入本地 faces/thumbs。
    pub fn upsert( // 定义公开函数 upsert
        &mut self, // 执行语句
        name: &str, // 字段/参数 name
        model: FaceModelKind, // 字段/参数 model
        embeddings: Vec<Vec<f32>>, // 字段/参数 embeddings
        thumbnail: Option<&RgbImage>, // 字段/参数 thumbnail
    ) -> Result<(), String> { // 执行语句
        let name = name.trim(); // 绑定变量 name
        if name.is_empty() { // 条件判断
            return Err("姓名不能为空".to_string()); // 返回结果
        } // 结束代码块
        let dim = model.embed_dim(); // 绑定变量 dim
        let mut embeddings: Vec<Vec<f32>> = embeddings // 声明可变变量 embeddings
            .into_iter() // 调用方法 into_iter
            .filter(|e| e.len() == dim && e.iter().all(|v| v.is_finite())) // 按条件过滤
            .collect(); // 收集为集合
        if embeddings.is_empty() { // 条件判断
            return Err("没有有效的特征样本".to_string()); // 返回结果
        } // 结束代码块
        for e in &mut embeddings { // 遍历循环
            normalize(e); // 调用 normalize
        } // 结束代码块
        embeddings.truncate(8); // 执行语句

        let thumb_rel = if let Some(img) = thumbnail { // 绑定变量 thumb_rel
            let dir = Self::face_dir().join("thumbs"); // 绑定变量 dir
            std::fs::create_dir_all(&dir).map_err(|e| format!("创建缩略图目录失败：{e}"))?; // 字段/参数 std
            let mut key = name.as_bytes().to_vec(); // 声明可变变量 key
            key.push(0); // 执行语句
            key.extend_from_slice(model.file_name().as_bytes()); // 执行语句
            let file = format!("{:016x}.png", stable_hash(&key)); // 绑定变量 file
            let path = dir.join(&file); // 绑定变量 path
            img.save(&path) // 执行语句
                .map_err(|e| format!("保存人脸缩略图失败：{e}"))?; // 错误处理与转换
            Some(format!("thumbs/{file}")) // 构造有值选项
        } else { // 否则分支
            self.get_for(name, model).and_then(|f| f.thumbnail.clone()) // 调用 get_for
        }; // 结束代码块

        let now = unix_ms(); // 绑定变量 now
        if let Some(face) = self // 模式匹配条件分支
            .faces // 调用方法 faces
            .iter_mut() // 调用方法 iter_mut
            .find(|f| f.name == name && f.model == model) // 调用方法 find
        { // 开始代码块
            face.embeddings = embeddings; // 赋值 face.embeddings
            face.model = model; // 赋值 face.model
            face.thumbnail = thumb_rel; // 赋值 face.thumbnail
            face.updated_ms = now; // 赋值 face.updated_ms
        } else { // 否则分支
            self.faces.push(FaceProfile { // 执行语句
                name: name.to_string(), // 字段/参数 name
                embeddings, // 传入或列举 embeddings
                model, // 传入或列举 model
                thumbnail: thumb_rel, // 字段/参数 thumbnail
                created_ms: now, // 字段/参数 created_ms
                updated_ms: now, // 字段/参数 updated_ms
            }); // 结束代码块
        } // 结束代码块
        self.save() // 调用 save
    } // 结束代码块

    pub fn match_embedding( // 定义公开函数 match_embedding
        &self, // 执行语句
        query: &[f32], // 字段/参数 query
        model: FaceModelKind, // 字段/参数 model
        threshold: f32, // 字段/参数 threshold
    ) -> Option<FaceMatch> { // 执行语句
        // `best_candidate` 故意传入负无穷，表示“不设阈值”；不要把哨兵值夹成 0，
        // 否则负相似度会被误当成没有候选。
        let threshold = if threshold.is_finite() { // 绑定变量 threshold
            threshold.clamp(0.0, 1.0) // 执行语句
        } else { // 否则分支
            threshold // 执行语句
        }; // 结束代码块
        self.faces // 执行语句
            .iter() // 调用方法 iter
            .filter(|f| f.model == model && query.len() == model.embed_dim()) // 按条件过滤
            .filter_map(|f| { // 调用方法 filter_map
                let similarity = f.best_similarity(query); // 绑定变量 similarity
                similarity.is_finite().then_some(FaceMatch { // 执行语句
                    name: f.name.clone(), // 字段/参数 name
                    similarity, // 传入或列举 similarity
                }) // 结束代码块
            }) // 结束代码块
            .filter(|m| m.similarity >= threshold) // 按条件过滤
            .max_by(|a, b| { // 调用方法 max_by
                a.similarity // 执行语句
                    .partial_cmp(&b.similarity) // 调用方法 partial_cmp
                    .unwrap_or(std::cmp::Ordering::Equal) // 调用方法 unwrap_or
            }) // 结束代码块
    } // 结束代码块

    pub fn best_candidate(&self, query: &[f32], model: FaceModelKind) -> Option<FaceMatch> { // 定义公开函数 best_candidate
        self.match_embedding(query, model, f32::NEG_INFINITY) // 调用 match_embedding
    } // 结束代码块
} // 结束代码块

/// 推理引擎。只应由单个采集线程持有。
pub struct FaceEngine { // 定义结构体 FaceEngine
    detector: InferenceSession, // 字段/参数 detector
    sface: Option<InferenceSession>, // 字段/参数 sface
    arcface: Option<InferenceSession>, // 字段/参数 arcface
    kind: FaceModelKind, // 字段/参数 kind
} // 结束代码块

impl FaceEngine { // 实现方法或特征
    /// 只加载 YuNet。没有 SFace 时仍能做在场检测和离开计时。
    pub fn load_detector_only(kind: FaceModelKind) -> Result<Self, String> { // 定义公开函数 load_detector_only
        let detector = InferenceSession::from_static(YUNET, "人脸检测模型")?; // 绑定变量 detector
        Ok(Self { // 返回成功结果
            detector, // 传入或列举 detector
            sface: None, // 字段/参数 sface
            arcface: None, // 字段/参数 arcface
            kind, // 传入或列举 kind
        }) // 结束代码块
    } // 结束代码块

    /// 加载首选模型。保留给旧调用方；实际识别会尽量同时加载两套模型。
    pub fn load(kind: FaceModelKind) -> Result<Self, String> { // 定义公开函数 load
        let mut engine = Self::load_detector_only(kind)?; // 声明可变变量 engine
        engine.ensure_recognizer()?; // 错误向上传播
        Ok(engine) // 返回成功结果
    } // 结束代码块

    /// 只要任一套特征模型可用就返回 `true`。双模型都下载后会同时参与识别。
    pub fn has_recognizer(&self) -> bool { // 定义公开函数 has_recognizer
        self.sface.is_some() || self.arcface.is_some() // 执行语句
    } // 结束代码块

    pub fn has_recognizer_for(&self, kind: FaceModelKind) -> bool { // 定义公开函数 has_recognizer_for
        match kind { // 模式匹配分支
            FaceModelKind::Sface128 => self.sface.is_some(), // 匹配分支处理
            FaceModelKind::ArcFace512 => self.arcface.is_some(), // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    pub fn ready_models(&self) -> Vec<FaceModelKind> { // 定义公开函数 ready_models
        FaceModelKind::ALL // 执行语句
            .into_iter() // 调用方法 into_iter
            .filter(|kind| self.has_recognizer_for(*kind)) // 按条件过滤
            .collect() // 收集为集合
    } // 结束代码块

    pub fn model_kind(&self) -> FaceModelKind { // 定义公开函数 model_kind
        self.kind // 执行语句
    } // 结束代码块

    /// 从本地缓存加载首选特征模型。模型不存在时返回可读错误，不触发网络请求。
    pub fn ensure_recognizer(&mut self) -> Result<(), String> { // 定义公开函数 ensure_recognizer
        self.ensure_recognizer_for(self.kind) // 调用 ensure_recognizer_for
    } // 结束代码块

    /// 从本地缓存加载指定特征模型。两个模型独立缓存，互不覆盖。
    pub fn ensure_recognizer_for(&mut self, kind: FaceModelKind) -> Result<(), String> { // 定义公开函数 ensure_recognizer_for
        if self.has_recognizer_for(kind) { // 条件判断
            return Ok(()); // 返回结果
        } // 结束代码块
        let path = wp_domain::domain::sense::model::resolve(kind).ok_or_else(|| { // 绑定变量 path
            format!( // 格式化字符串
                "{} 模型尚未下载（约 {:.0} MB）", // 执行语句
                kind.label(), // 执行语句
                kind.approx_mb() // 执行语句
            ) // 结束代码块
        })?; // 错误向上传播
        let recognizer = InferenceSession::from_file(&path, kind.label())?; // 绑定变量 recognizer
        match kind { // 模式匹配分支
            FaceModelKind::Sface128 => self.sface = Some(recognizer), // 匹配分支处理
            FaceModelKind::ArcFace512 => self.arcface = Some(recognizer), // 匹配分支处理
        } // 结束代码块
        Ok(()) // 返回成功结果
    } // 结束代码块

    /// 尝试同时加载两套模型；返回已成功的模型。全都不可用时才返回错误。
    pub fn ensure_recognizers(&mut self) -> Result<Vec<FaceModelKind>, String> { // 定义公开函数 ensure_recognizers
        let mut last_error = String::new(); // 声明可变变量 last_error
        for kind in FaceModelKind::ALL { // 遍历循环
            if let Err(error) = self.ensure_recognizer_for(kind) { // 模式匹配条件分支
                last_error = error; // 赋值 last_error
            } // 结束代码块
        } // 结束代码块
        let ready = self.ready_models(); // 绑定变量 ready
        if ready.is_empty() { // 条件判断
            Err(if last_error.is_empty() { // 返回错误结果
                "人脸特征模型均未就绪".to_string() // 执行语句
            } else { // 否则分支
                last_error // 执行语句
            }) // 结束代码块
        } else { // 否则分支
            Ok(ready) // 返回成功结果
        } // 结束代码块
    } // 结束代码块

    /// 当前实际使用的计算后端。检测与特征模型任一回退 CPU 都按 CPU 展示，
    /// 避免把「检测在 GPU、比对却在 CPU」误报成完整 GPU 加速。
    pub fn compute_backend(&self) -> ComputeBackend { // 定义公开函数 compute_backend
        let recognizers = [self.sface.as_ref(), self.arcface.as_ref()]; // 绑定变量 recognizers
        if self.detector.backend() == ComputeBackend::Cpu // 条件判断
            || recognizers // 执行语句
                .into_iter() // 调用方法 into_iter
                .flatten() // 调用方法 flatten
                .any(|r| r.backend() == ComputeBackend::Cpu) // 调用方法 any
        { // 开始代码块
            ComputeBackend::Cpu // 执行语句
        } else { // 否则分支
            self.detector.backend() // 执行语句
        } // 结束代码块
    } // 结束代码块

    pub fn backend_fallback_reason(&self) -> Option<&str> { // 定义公开函数 backend_fallback_reason
        self.sface // 执行语句
            .as_ref() // 调用方法 as_ref
            .and_then(InferenceSession::fallback_reason) // 映射转换值
            .or_else(|| { // 调用方法 or_else
                self.arcface // 执行语句
                    .as_ref() // 调用方法 as_ref
                    .and_then(InferenceSession::fallback_reason) // 映射转换值
            }) // 结束代码块
            .or_else(|| self.detector.fallback_reason()) // 调用方法 or_else
    } // 结束代码块

    /// 给 UI 的简短说明，例如 `DirectML GPU` 或
    /// `CPU（DirectML 不可用，已自动回退）`。
    pub fn backend_summary(&self) -> String { // 定义公开函数 backend_summary
        match self.compute_backend() { // 模式匹配分支
            ComputeBackend::DirectMl => "DirectML GPU（NVIDIA / AMD / Intel）".to_string(), // 匹配分支处理
            ComputeBackend::Cpu => { // 匹配分支处理
                if self.backend_fallback_reason().is_some() { // 条件判断
                    "CPU（DirectML 不可用，已自动回退）".to_string() // 执行语句
                } else { // 否则分支
                    "CPU".to_string() // 执行语句
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    /// 检测画面中的所有人脸，按置信度降序，最多返回 10 张。
    pub fn detect(&mut self, frame: &RgbImage) -> Result<Vec<FaceDetection>, String> { // 定义公开函数 detect
        let (fw, fh) = frame.dimensions(); // 解构绑定变量
        if fw == 0 || fh == 0 { // 条件判断
            return Ok(Vec::new()); // 返回结果
        } // 结束代码块
        let scale = (DET_SIZE as f32 / fw as f32).min(DET_SIZE as f32 / fh as f32); // 绑定变量 scale
        let nw = (fw as f32 * scale).round().clamp(1.0, DET_SIZE as f32) as usize; // 绑定变量 nw
        let nh = (fh as f32 * scale).round().clamp(1.0, DET_SIZE as f32) as usize; // 绑定变量 nh
        let pad_x = (DET_SIZE - nw) / 2; // 绑定变量 pad_x
        let pad_y = (DET_SIZE - nh) / 2; // 绑定变量 pad_y

        let mut input = vec![0f32; 3 * DET_SIZE * DET_SIZE]; // 声明可变变量 input
        for y in 0..nh { // 遍历循环
            let sy = ((y as f32 + 0.5) / scale - 0.5).clamp(0.0, fh as f32 - 1.0); // 绑定变量 sy
            for x in 0..nw { // 遍历循环
                let sx = ((x as f32 + 0.5) / scale - 0.5).clamp(0.0, fw as f32 - 1.0); // 绑定变量 sx
                let p = sample_bilinear(frame, sx, sy); // 绑定变量 p
                let dx = pad_x + x; // 绑定变量 dx
                let dy = pad_y + y; // 绑定变量 dy
                let idx = dy * DET_SIZE + dx; // 绑定变量 idx
                // YuNet / OpenCV blobFromImage 默认不交换通道，输入为 BGR。
                input[idx] = p[2] as f32; // 赋值 input[idx]
                input[DET_SIZE * DET_SIZE + idx] = p[1] as f32; // 赋值 input[DET_SIZE * DET_...
                input[2 * DET_SIZE * DET_SIZE + idx] = p[0] as f32; // 赋值 input[2 * DET_SIZE * ...
            } // 结束代码块
        } // 结束代码块
        let outputs = self // 绑定变量 outputs
            .detector // 调用方法 detector
            .run(&input, [1, 3, DET_SIZE, DET_SIZE]) // 调用方法 run
            .map_err(|e| format!("人脸检测推理失败：{e}"))?; // 错误处理与转换
        if outputs.len() < 12 { // 条件判断
            return Err("人脸检测模型输出不完整".to_string()); // 返回结果
        } // 结束代码块

        let mut raw = Vec::new(); // 声明可变变量 raw
        for (level, stride) in DET_STRIDES.iter().copied().enumerate() { // 遍历循环
            let cols = DET_SIZE / stride; // 绑定变量 cols
            let rows = DET_SIZE / stride; // 绑定变量 rows
            let cls = &outputs[level]; // 绑定变量 cls
            let obj = &outputs[level + 3]; // 绑定变量 obj
            let bbox = &outputs[level + 6]; // 绑定变量 bbox
            let kps = &outputs[level + 9]; // 绑定变量 kps
            for r in 0..rows { // 遍历循环
                for c in 0..cols { // 遍历循环
                    let idx = r * cols + c; // 绑定变量 idx
                    let cls_score = cls.get(idx).copied().unwrap_or(0.0).clamp(0.0, 1.0); // 绑定变量 cls_score
                    let obj_score = obj.get(idx).copied().unwrap_or(0.0).clamp(0.0, 1.0); // 绑定变量 obj_score
                    let score = (cls_score * obj_score).sqrt(); // 绑定变量 score
                    if score < DETECT_SCORE { // 条件判断
                        continue; // 跳过本轮继续循环
                    } // 结束代码块
                    let b = &bbox[idx * 4..idx * 4 + 4]; // 绑定变量 b
                    let cx = (c as f32 + b[0]) * stride as f32; // 绑定变量 cx
                    let cy = (r as f32 + b[1]) * stride as f32; // 绑定变量 cy
                    let w = b[2].exp() * stride as f32; // 绑定变量 w
                    let h = b[3].exp() * stride as f32; // 绑定变量 h
                    let x1 = ((cx - w / 2.0 - pad_x as f32) / scale).clamp(0.0, fw as f32); // 绑定变量 x1
                    let y1 = ((cy - h / 2.0 - pad_y as f32) / scale).clamp(0.0, fh as f32); // 绑定变量 y1
                    let x2 = ((cx + w / 2.0 - pad_x as f32) / scale).clamp(0.0, fw as f32); // 绑定变量 x2
                    let y2 = ((cy + h / 2.0 - pad_y as f32) / scale).clamp(0.0, fh as f32); // 绑定变量 y2
                    if x2 - x1 < 18.0 || y2 - y1 < 18.0 { // 条件判断
                        continue; // 跳过本轮继续循环
                    } // 结束代码块
                    let mut landmarks = [[0f32; 2]; 5]; // 声明可变变量 landmarks
                    for k in 0..5 { // 遍历循环
                        landmarks[k][0] = ((kps[idx * 10 + k * 2] + c as f32) * stride as f32 // 赋值 landmarks[k][0]
                            - pad_x as f32) // 执行语句
                            / scale; // 执行语句
                        landmarks[k][1] = ((kps[idx * 10 + k * 2 + 1] + r as f32) * stride as f32 // 赋值 landmarks[k][1]
                            - pad_y as f32) // 执行语句
                            / scale; // 执行语句
                    } // 结束代码块
                    raw.push(FaceDetection { // 执行语句
                        bbox: ( // 字段/参数 bbox
                            x1 / fw as f32, // 执行语句
                            y1 / fh as f32, // 执行语句
                            x2 / fw as f32, // 执行语句
                            y2 / fh as f32, // 执行语句
                        ), // 结束代码块
                        landmarks, // 传入或列举 landmarks
                        score, // 传入或列举 score
                    }); // 结束代码块
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        raw.sort_by(|a, b| { // 执行语句
            b.score // 执行语句
                .partial_cmp(&a.score) // 调用方法 partial_cmp
                .unwrap_or(std::cmp::Ordering::Equal) // 调用方法 unwrap_or
        }); // 结束代码块
        Ok(nms(raw, 0.3, 10)) // 返回成功结果
    } // 结束代码块

    /// 用 5 个关键点做人脸对齐，再提取首选模型维度的归一化特征。
    pub fn embed( // 定义公开函数 embed
        &mut self, // 执行语句
        frame: &RgbImage, // 字段/参数 frame
        detection: &FaceDetection, // 字段/参数 detection
    ) -> Result<(Vec<f32>, RgbImage), String> { // 执行语句
        let aligned = align(frame, &detection.landmarks); // 绑定变量 aligned
        let kind = self.kind; // 绑定变量 kind
        let embedding = self.embed_aligned(&aligned, kind)?; // 绑定变量 embedding
        Ok((embedding, aligned)) // 返回成功结果
    } // 结束代码块

    /// 同一张对齐人脸同时提取两套模型特征，供一次录入生成双模型档案。
    pub fn embed_all( // 定义公开函数 embed_all
        &mut self, // 执行语句
        frame: &RgbImage, // 字段/参数 frame
        detection: &FaceDetection, // 字段/参数 detection
    ) -> Result<(Vec<(FaceModelKind, Vec<f32>)>, RgbImage), String> { // 执行语句
        self.embed_models(frame, detection, &FaceModelKind::ALL) // 调用 embed_models
    } // 结束代码块

    /// 只提取指定模型的特征。日常巡逻可只跑轻量模型，验证时再传入全部模型。
    pub fn embed_models( // 定义公开函数 embed_models
        &mut self, // 执行语句
        frame: &RgbImage, // 字段/参数 frame
        detection: &FaceDetection, // 字段/参数 detection
        models: &[FaceModelKind], // 字段/参数 models
    ) -> Result<(Vec<(FaceModelKind, Vec<f32>)>, RgbImage), String> { // 执行语句
        let aligned = align(frame, &detection.landmarks); // 绑定变量 aligned
        let mut embeddings = Vec::new(); // 声明可变变量 embeddings
        for &kind in models { // 遍历循环
            if !self.has_recognizer_for(kind) { // 条件判断
                continue; // 跳过本轮继续循环
            } // 结束代码块
            embeddings.push((kind, self.embed_aligned(&aligned, kind)?)); // 执行语句
        } // 结束代码块
        if embeddings.is_empty() { // 条件判断
            return Err("人脸识别模型尚未下载，无法提取特征".to_string()); // 返回结果
        } // 结束代码块
        Ok((embeddings, aligned)) // 返回成功结果
    } // 结束代码块

    fn embed_aligned( // 定义函数 embed_aligned
        &mut self, // 执行语句
        aligned: &RgbImage, // 字段/参数 aligned
        kind: FaceModelKind, // 字段/参数 kind
    ) -> Result<Vec<f32>, String> { // 执行语句
        let mut data = vec![0f32; 3 * ALIGN_SIZE * ALIGN_SIZE]; // 声明可变变量 data
        for (i, pixel) in aligned.pixels().enumerate() { // 遍历循环
            data[i] = pixel[0] as f32; // 赋值 data[i]
            data[ALIGN_SIZE * ALIGN_SIZE + i] = pixel[1] as f32; // 赋值 data[ALIGN_SIZE * ALI...
            data[2 * ALIGN_SIZE * ALIGN_SIZE + i] = pixel[2] as f32; // 赋值 data[2 * ALIGN_SIZE *...
        } // 结束代码块
        let recognizer = match kind { // 绑定变量 recognizer
            FaceModelKind::Sface128 => self.sface.as_mut(), // 匹配分支处理
            FaceModelKind::ArcFace512 => self.arcface.as_mut(), // 匹配分支处理
        } // 结束代码块
        .ok_or_else(|| format!("{} 模型尚未下载，无法提取特征", kind.label()))?; // 错误处理与转换
        let outputs = recognizer // 绑定变量 outputs
            .run(&data, [1, 3, ALIGN_SIZE, ALIGN_SIZE]) // 调用方法 run
            .map_err(|e| format!("{} 人脸特征推理失败：{e}", kind.label()))?; // 错误处理与转换
        let mut embedding = outputs // 声明可变变量 embedding
            .into_iter() // 调用方法 into_iter
            .next() // 调用方法 next
            .ok_or_else(|| format!("{} 人脸特征模型无输出", kind.label()))?; // 错误处理与转换
        if embedding.len() != kind.embed_dim() { // 条件判断
            return Err(format!( // 返回结果
                "人脸特征维度异常：{}（{} 应为 {}）", // 执行语句
                embedding.len(), // 执行语句
                kind.label(), // 执行语句
                kind.embed_dim() // 执行语句
            )); // 执行语句
        } // 结束代码块
        normalize(&mut embedding); // 调用 normalize
        Ok(embedding) // 返回成功结果
    } // 结束代码块
} // 结束代码块

/// 在小于阈值的距离内合并重复人脸框（IoU）。
pub fn nms(mut faces: Vec<FaceDetection>, iou_threshold: f32, keep: usize) -> Vec<FaceDetection> { // 定义公开函数 nms
    let mut out = Vec::new(); // 声明可变变量 out
    while let Some(best) = faces.first().cloned() { // 模式匹配循环
        out.push(best.clone()); // 执行语句
        if out.len() >= keep { // 条件判断
            break; // 跳出循环
        } // 结束代码块
        faces.retain(|f| iou(best.bbox, f.bbox) < iou_threshold); // 执行语句
    } // 结束代码块
    out // 执行语句
} // 结束代码块

pub fn iou(a: (f32, f32, f32, f32), b: (f32, f32, f32, f32)) -> f32 { // 定义公开函数 iou
    let x1 = a.0.max(b.0); // 绑定变量 x1
    let y1 = a.1.max(b.1); // 绑定变量 y1
    let x2 = a.2.min(b.2); // 绑定变量 x2
    let y2 = a.3.min(b.3); // 绑定变量 y2
    let inter = (x2 - x1).max(0.0) * (y2 - y1).max(0.0); // 绑定变量 inter
    let area_a = (a.2 - a.0).max(0.0) * (a.3 - a.1).max(0.0); // 绑定变量 area_a
    let area_b = (b.2 - b.0).max(0.0) * (b.3 - b.1).max(0.0); // 绑定变量 area_b
    let union = area_a + area_b - inter; // 绑定变量 union
    if union <= f32::EPSILON { // 条件判断
        0.0 // 执行语句
    } else { // 否则分支
        inter / union // 执行语句
    } // 结束代码块
} // 结束代码块

/// 归一化框转像素尺寸。
pub fn bbox_px(bbox: (f32, f32, f32, f32), width: u32, height: u32) -> (f32, f32, f32, f32) { // 定义公开函数 bbox_px
    ( // 开始代码块
        bbox.0 * width as f32, // 执行语句
        bbox.1 * height as f32, // 执行语句
        bbox.2 * width as f32, // 执行语句
        bbox.3 * height as f32, // 执行语句
    ) // 结束代码块
} // 结束代码块

/// 原图人脸区域的拉普拉斯方差。数值越低越模糊，用于录入时拒绝运动模糊帧。
pub fn region_sharpness(frame: &RgbImage, bbox: (f32, f32, f32, f32)) -> f32 { // 定义公开函数 region_sharpness
    let (fw, fh) = frame.dimensions(); // 解构绑定变量
    if fw < 3 || fh < 3 { // 条件判断
        return 0.0; // 返回结果
    } // 结束代码块
    let (mut x1, mut y1, mut x2, mut y2) = bbox_px(bbox, fw, fh); // 解构绑定变量
    let pad_x = (x2 - x1) * 0.08; // 绑定变量 pad_x
    let pad_y = (y2 - y1) * 0.08; // 绑定变量 pad_y
    x1 = (x1 - pad_x).floor().clamp(0.0, fw as f32 - 2.0); // 赋值 x1
    y1 = (y1 - pad_y).floor().clamp(0.0, fh as f32 - 2.0); // 赋值 y1
    x2 = (x2 + pad_x).ceil().clamp(x1 + 1.0, fw as f32); // 赋值 x2
    y2 = (y2 + pad_y).ceil().clamp(y1 + 1.0, fh as f32); // 赋值 y2
    let w = (x2 - x1) as usize; // 绑定变量 w
    let h = (y2 - y1) as usize; // 绑定变量 h
    if w < 3 || h < 3 { // 条件判断
        return 0.0; // 返回结果
    } // 结束代码块
    let mut gray = vec![0f32; w * h]; // 声明可变变量 gray
    for y in 0..h { // 遍历循环
        for x in 0..w { // 遍历循环
            let p = frame.get_pixel(x1 as u32 + x as u32, y1 as u32 + y as u32); // 绑定变量 p
            gray[y * w + x] = 0.299 * p[0] as f32 + 0.587 * p[1] as f32 + 0.114 * p[2] as f32; // 赋值 gray[y * w + x]
        } // 结束代码块
    } // 结束代码块
    let mut sum = 0.0; // 声明可变变量 sum
    let mut sum_sq = 0.0; // 声明可变变量 sum_sq
    let mut count = 0.0; // 声明可变变量 count
    for y in 1..h - 1 { // 遍历循环
        for x in 1..w - 1 { // 遍历循环
            let idx = y * w + x; // 绑定变量 idx
            let lap = // 绑定变量 lap
                4.0 * gray[idx] - gray[idx - 1] - gray[idx + 1] - gray[idx - w] - gray[idx + w]; // 执行语句
            sum += lap; // 执行语句
            sum_sq += lap * lap; // 执行语句
            count += 1.0; // 执行语句
        } // 结束代码块
    } // 结束代码块
    if count <= 0.0 { // 条件判断
        return 0.0; // 返回结果
    } // 结束代码块
    let mean = sum / count; // 绑定变量 mean
    (sum_sq / count - mean * mean).max(0.0) // 执行语句
} // 结束代码块

/// 余弦相似度。输入会先归一化，空向量按 0 处理。
pub fn cosine(a: &[f32], b: &[f32]) -> f32 { // 定义公开函数 cosine
    if a.len() != b.len() { // 条件判断
        return f32::NEG_INFINITY; // 返回结果
    } // 结束代码块
    let mut dot = 0.0; // 声明可变变量 dot
    let mut na = 0.0; // 声明可变变量 na
    let mut nb = 0.0; // 声明可变变量 nb
    for (x, y) in a.iter().zip(b) { // 遍历循环
        dot += x * y; // 执行语句
        na += x * x; // 执行语句
        nb += y * y; // 执行语句
    } // 结束代码块
    if na <= f32::EPSILON || nb <= f32::EPSILON { // 条件判断
        0.0 // 执行语句
    } else { // 否则分支
        dot / (na.sqrt() * nb.sqrt()) // 执行语句
    } // 结束代码块
} // 结束代码块

/// 平均多张样本并重新归一化；失败返回错误。
pub fn average_embeddings(samples: &[Vec<f32>], dim: usize) -> Result<Vec<f32>, String> { // 定义公开函数 average_embeddings
    let valid: Vec<&Vec<f32>> = samples // 绑定变量 valid
        .iter() // 调用方法 iter
        .filter(|e| e.len() == dim && e.iter().all(|v| v.is_finite())) // 按条件过滤
        .collect(); // 收集为集合
    if valid.is_empty() { // 条件判断
        return Err("没有有效的人脸样本".to_string()); // 返回结果
    } // 结束代码块
    let mut avg = vec![0f32; dim]; // 声明可变变量 avg
    for e in &valid { // 遍历循环
        for (i, v) in e.iter().enumerate() { // 遍历循环
            avg[i] += *v; // 执行语句
        } // 结束代码块
    } // 结束代码块
    for v in &mut avg { // 遍历循环
        *v /= valid.len() as f32; // 执行语句
    } // 结束代码块
    normalize(&mut avg); // 调用 normalize
    Ok(avg) // 返回成功结果
} // 结束代码块

fn normalize(v: &mut [f32]) { // 定义函数 normalize
    let norm = v.iter().map(|x| x * x).sum::<f32>().sqrt(); // 绑定变量 norm
    if norm > f32::EPSILON { // 条件判断
        for x in v { // 遍历循环
            *x /= norm; // 执行语句
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

fn stable_hash(bytes: &[u8]) -> u64 { // 定义函数 stable_hash
    let mut h = 0xcbf29ce484222325u64; // 声明可变变量 h
    for b in bytes { // 遍历循环
        h ^= *b as u64; // 执行语句
        h = h.wrapping_mul(0x100000001b3); // 赋值 h
    } // 结束代码块
    h // 执行语句
} // 结束代码块

fn unix_ms() -> u64 { // 定义函数 unix_ms
    std::time::SystemTime::now() // 字段/参数 std
        .duration_since(std::time::UNIX_EPOCH) // 调用方法 duration_since
        .map(|d| d.as_millis() as u64) // 映射转换值
        .unwrap_or(0) // 调用方法 unwrap_or
} // 结束代码块

fn sample_bilinear(img: &RgbImage, x: f32, y: f32) -> [u8; 3] { // 定义函数 sample_bilinear
    let (w, h) = img.dimensions(); // 解构绑定变量
    let x = x.clamp(0.0, (w.saturating_sub(1)) as f32); // 绑定变量 x
    let y = y.clamp(0.0, (h.saturating_sub(1)) as f32); // 绑定变量 y
    let x0 = x.floor() as u32; // 绑定变量 x0
    let y0 = y.floor() as u32; // 绑定变量 y0
    let x1 = (x0 + 1).min(w.saturating_sub(1)); // 绑定变量 x1
    let y1 = (y0 + 1).min(h.saturating_sub(1)); // 绑定变量 y1
    let fx = x - x0 as f32; // 绑定变量 fx
    let fy = y - y0 as f32; // 绑定变量 fy
    let p00 = img.get_pixel(x0, y0); // 绑定变量 p00
    let p10 = img.get_pixel(x1, y0); // 绑定变量 p10
    let p01 = img.get_pixel(x0, y1); // 绑定变量 p01
    let p11 = img.get_pixel(x1, y1); // 绑定变量 p11
    let mut out = [0u8; 3]; // 声明可变变量 out
    for c in 0..3 { // 遍历循环
        let top = p00[c] as f32 * (1.0 - fx) + p10[c] as f32 * fx; // 绑定变量 top
        let bot = p01[c] as f32 * (1.0 - fx) + p11[c] as f32 * fx; // 绑定变量 bot
        out[c] = (top * (1.0 - fy) + bot * fy).round().clamp(0.0, 255.0) as u8; // 赋值 out[c]
    } // 结束代码块
    out // 执行语句
} // 结束代码块

/// 根据 YuNet 的 5 个关键点，把原图变换到 112×112 的 SFace 标准脸。
fn align(src: &RgbImage, src_pts: &[[f32; 2]; 5]) -> RgbImage { // 定义函数 align
    let mut src_mean = [0f32; 2]; // 声明可变变量 src_mean
    for p in src_pts { // 遍历循环
        src_mean[0] += p[0]; // 执行语句
        src_mean[1] += p[1]; // 执行语句
    } // 结束代码块
    src_mean[0] /= 5.0; // 执行语句
    src_mean[1] /= 5.0; // 执行语句
    let dst_mean = [56.0262, 71.9008]; // 绑定变量 dst_mean

    let mut a00 = 0f32; // 声明可变变量 a00
    let mut a01 = 0f32; // 声明可变变量 a01
    let mut a10 = 0f32; // 声明可变变量 a10
    let mut a11 = 0f32; // 声明可变变量 a11
    let mut var = 0f32; // 声明可变变量 var
    for (src, dst) in src_pts.iter().zip(EMBED_INPUT.iter()) { // 遍历循环
        let sx = src[0] - src_mean[0]; // 绑定变量 sx
        let sy = src[1] - src_mean[1]; // 绑定变量 sy
        let dx = dst[0] - dst_mean[0]; // 绑定变量 dx
        let dy = dst[1] - dst_mean[1]; // 绑定变量 dy
        a00 += dx * sx; // 执行语句
        a01 += dx * sy; // 执行语句
        a10 += dy * sx; // 执行语句
        a11 += dy * sy; // 执行语句
        var += sx * sx + sy * sy; // 执行语句
    } // 结束代码块
    a00 /= 5.0; // 执行语句
    a01 /= 5.0; // 执行语句
    a10 /= 5.0; // 执行语句
    a11 /= 5.0; // 执行语句
    var /= 5.0; // 执行语句

    // 2×2 的最优旋转可由闭式解直接得到，避免引入线性代数依赖。
    let angle = (a10 - a01).atan2(a00 + a11); // 绑定变量 angle
    let (sin, cos) = angle.sin_cos(); // 解构绑定变量
    let numerator = cos * (a00 + a11) + sin * (a10 - a01); // 绑定变量 numerator
    let scale = if var > f32::EPSILON { // 绑定变量 scale
        (numerator / var).max(0.05) // 执行语句
    } else { // 否则分支
        1.0 // 执行语句
    }; // 结束代码块
    let tx = dst_mean[0] - scale * (cos * src_mean[0] - sin * src_mean[1]); // 绑定变量 tx
    let ty = dst_mean[1] - scale * (sin * src_mean[0] + cos * src_mean[1]); // 绑定变量 ty

    let mut out = RgbImage::new(ALIGN_SIZE as u32, ALIGN_SIZE as u32); // 声明可变变量 out
    for y in 0..ALIGN_SIZE { // 遍历循环
        for x in 0..ALIGN_SIZE { // 遍历循环
            let dx = x as f32 + 0.5; // 绑定变量 dx
            let dy = y as f32 + 0.5; // 绑定变量 dy
            let ux = (dx - tx) / scale; // 绑定变量 ux
            let uy = (dy - ty) / scale; // 绑定变量 uy
            let sx = cos * ux + sin * uy; // 绑定变量 sx
            let sy = -sin * ux + cos * uy; // 绑定变量 sy
            let p = sample_bilinear(src, sx, sy); // 绑定变量 p
            out.put_pixel(x as u32, y as u32, Rgb(p)); // 执行语句
        } // 结束代码块
    } // 结束代码块
    out // 执行语句
} // 结束代码块

/// 摄像头查询结果（UI 用来显示可选项）。
#[derive(Clone, Debug, PartialEq, Eq)] // 派生常用特征实现
pub struct CameraChoice { // 定义结构体 CameraChoice
    pub id: String, // 字段/参数 id
    pub name: String, // 字段/参数 name
} // 结束代码块

pub fn list_cameras() -> Vec<CameraChoice> { // 定义公开函数 list_cameras
    nokhwa::query(nokhwa::utils::ApiBackend::Auto) // 字段/参数 nokhwa
        .map(|list| { // 映射转换值
            list.into_iter() // 执行语句
                .map(|c| CameraChoice { // 映射转换值
                    id: c.index().as_string(), // 字段/参数 id
                    name: c.human_name().to_string(), // 字段/参数 name
                }) // 结束代码块
                .collect() // 收集为集合
        }) // 结束代码块
        .unwrap_or_default() // 调用方法 unwrap_or_default
} // 结束代码块

/// 训练/匹配只依赖本地数据；不把模型实例暴露给 UI。
pub fn embed_size(kind: FaceModelKind) -> usize { // 定义公开函数 embed_size
    kind.embed_dim() // 执行语句
} // 结束代码块

/// 做一次最小自检，供“重新检测”按钮快速反馈模型是否可用。
pub fn selftest(kind: FaceModelKind) -> Result<(), String> { // 定义公开函数 selftest
    let mut engine = FaceEngine::load(kind)?; // 声明可变变量 engine
    let img = RgbImage::from_pixel(8, 8, Rgb([0, 0, 0])); // 绑定变量 img
    let _ = engine.detect(&img)?; // 绑定变量 _
    Ok(()) // 返回成功结果
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*

    fn det(x1: f32, y1: f32, x2: f32, y2: f32, score: f32) -> FaceDetection { // 定义函数 det
        FaceDetection { // 构造或分支 FaceDetection
            bbox: (x1, y1, x2, y2), // 字段/参数 bbox
            landmarks: [[0.0; 2]; 5], // 字段/参数 landmarks
            score, // 传入或列举 score
        } // 结束代码块
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn iou_and_nms_keep_best_overlap() { // 定义函数 iou_and_nms_keep_best_overlap
        let a = det(0.1, 0.1, 0.5, 0.5, 0.95); // 绑定变量 a
        let b = det(0.11, 0.11, 0.49, 0.49, 0.90); // 绑定变量 b
        let c = det(0.7, 0.7, 0.9, 0.9, 0.80); // 绑定变量 c
        assert!(iou(a.bbox, b.bbox) > 0.7); // 断言校验结果
        let kept = nms(vec![a.clone(), b, c.clone()], 0.3, 10); // 绑定变量 kept
        assert_eq!(kept.len(), 2); // 断言校验结果
        assert_eq!(kept[0], a); // 断言校验结果
        assert_eq!(kept[1], c); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn cosine_is_scale_invariant() { // 定义函数 cosine_is_scale_invariant
        let a = vec![1.0, 2.0, 3.0]; // 绑定变量 a
        let b = vec![2.0, 4.0, 6.0]; // 绑定变量 b
        assert!((cosine(&a, &b) - 1.0).abs() < 1e-6); // 断言校验结果
        assert!((cosine(&a, &[-1.0, -2.0, -3.0]) + 1.0).abs() < 1e-6); // 断言校验结果
    } // 结束代码块

    fn posed(yaw: f32, pitch: f32) -> FaceDetection { // 定义函数 posed
        // 标准 112×112 五点：眼睛在 y=51，鼻尖在 y=72，嘴角在 y=92。
        let eye_y = 51.0; // 绑定变量 eye_y
        let mouth_y = 92.0; // 绑定变量 mouth_y
        let eye_gap = 35.0; // 绑定变量 eye_gap
        let nose_y = eye_y + (mouth_y - eye_y) * pitch; // 绑定变量 nose_y
        FaceDetection { // 构造或分支 FaceDetection
            bbox: (0.2, 0.1, 0.8, 0.9), // 字段/参数 bbox
            landmarks: [ // 字段/参数 landmarks
                [36.0, eye_y], // 执行语句
                [36.0 + eye_gap, eye_y], // 执行语句
                [36.0 + eye_gap * 0.5 + yaw * eye_gap, nose_y], // 执行语句
                [42.0, mouth_y], // 执行语句
                [42.0 + 30.0, mouth_y], // 执行语句
            ], // 结束代码块
            score: 0.95, // 字段/参数 score
        } // 结束代码块
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn pose_estimate_tracks_yaw_and_pitch() { // 定义函数 pose_estimate_tracks_yaw_and_pitch
        let front = estimate_pose(&posed(0.0, 0.55)); // 绑定变量 front
        assert!(front.yaw.abs() < 1e-6); // 断言校验结果
        assert!((front.pitch - 0.55).abs() < 1e-6); // 断言校验结果
        assert!(pose_matches(FacePose::Front, front, None)); // 断言校验结果

        let left = estimate_pose(&posed(-0.30, 0.55)); // 绑定变量 left
        let right = estimate_pose(&posed(0.30, 0.55)); // 绑定变量 right
        assert!(pose_matches(FacePose::Left, left, Some(front))); // 断言校验结果
        assert!(!pose_matches(FacePose::Left, right, Some(front))); // 断言校验结果
        assert!(pose_matches(FacePose::Right, right, Some(front))); // 断言校验结果

        let up = estimate_pose(&posed(0.0, 0.42)); // 绑定变量 up
        let down = estimate_pose(&posed(0.0, 0.70)); // 绑定变量 down
        assert!(pose_matches(FacePose::Up, up, Some(front))); // 断言校验结果
        assert!(!pose_matches(FacePose::Up, down, Some(front))); // 断言校验结果
        assert!(pose_matches(FacePose::Down, down, Some(front))); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn sharpness_drops_for_blurred_region() { // 定义函数 sharpness_drops_for_blurred_region
        let mut sharp = RgbImage::new(120, 120); // 声明可变变量 sharp
        for (x, y, px) in sharp.enumerate_pixels_mut() { // 遍历循环
            let v = if (x / 6 + y / 6) % 2 == 0 { 240 } else { 30 }; // 绑定变量 v
            *px = Rgb([v, v, v]); // 赋值 *px
        } // 结束代码块
        let blurry = image::imageops::blur(&sharp, 5.0); // 绑定变量 blurry
        let box_ = (0.0, 0.0, 1.0, 1.0); // 绑定变量 box_
        assert!(region_sharpness(&sharp, box_) > region_sharpness(&blurry, box_)); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn store_matches_and_saves_roundtrip() { // 定义函数 store_matches_and_saves_roundtrip
        let dir = std::env::temp_dir().join(format!("wp_face_store_{}", std::process::id())); // 绑定变量 dir
        std::fs::create_dir_all(&dir).unwrap(); // 字段/参数 std
        let path = dir.join("gallery.json"); // 绑定变量 path
        let mut store = FaceStore::default(); // 声明可变变量 store
        let mut emb = vec![0f32; FaceModelKind::Sface128.embed_dim()]; // 声明可变变量 emb
        emb[0] = 1.0; // 赋值 emb[0]
        let img = RgbImage::from_pixel(112, 112, Rgb([120, 100, 90])); // 绑定变量 img
        // 缩略图固定写到真实配置目录，避免测试改变用户配置库；这里只测 JSON。
        store.faces.push(FaceProfile { // 执行语句
            name: "测试用户".into(), // 字段/参数 name
            embeddings: vec![emb.clone()], // 字段/参数 embeddings
            model: FaceModelKind::Sface128, // 字段/参数 model
            thumbnail: None, // 字段/参数 thumbnail
            created_ms: 1, // 字段/参数 created_ms
            updated_ms: 1, // 字段/参数 updated_ms
        }); // 结束代码块
        store.save_to(&path).unwrap(); // 执行语句
        let back = FaceStore::load_from(&path); // 绑定变量 back
        let hit = back // 绑定变量 hit
            .match_embedding(&emb, FaceModelKind::Sface128, 0.5) // 调用方法 match_embedding
            .expect("same face"); // 提取结果值
        assert_eq!(hit.name, "测试用户"); // 断言校验结果
        assert!(hit.similarity > 0.99); // 断言校验结果
        let _ = img; // 绑定变量 _
        let _ = std::fs::remove_dir_all(&dir); // 绑定变量 _
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn average_normalizes() { // 定义函数 average_normalizes
        let dim = FaceModelKind::Sface128.embed_dim(); // 绑定变量 dim
        let mut a = vec![0.0; dim]; // 声明可变变量 a
        let mut b = vec![0.0; dim]; // 声明可变变量 b
        a[0] = 2.0; // 赋值 a[0]
        b[0] = 1.0; // 赋值 b[0]
        let avg = average_embeddings(&[a, b], dim).unwrap(); // 绑定变量 avg
        assert!((avg[0] - 1.0).abs() < 1e-6); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn profiles_are_isolated_by_model() { // 定义函数 profiles_are_isolated_by_model
        let mut store = FaceStore::default(); // 声明可变变量 store
        let mut sface = vec![0.0; FaceModelKind::Sface128.embed_dim()]; // 声明可变变量 sface
        sface[0] = 1.0; // 赋值 sface[0]
        store.faces.push(FaceProfile { // 执行语句
            name: "旧模型用户".into(), // 字段/参数 name
            embeddings: vec![sface], // 字段/参数 embeddings
            model: FaceModelKind::Sface128, // 字段/参数 model
            thumbnail: None, // 字段/参数 thumbnail
            created_ms: 1, // 字段/参数 created_ms
            updated_ms: 1, // 字段/参数 updated_ms
        }); // 结束代码块
        let mut arc = vec![0.0; FaceModelKind::ArcFace512.embed_dim()]; // 声明可变变量 arc
        arc[0] = 1.0; // 赋值 arc[0]
        assert!( // 断言校验结果
            store // 执行语句
                .best_candidate(&arc, FaceModelKind::ArcFace512) // 调用方法 best_candidate
                .is_none(), // 调用方法 is_none
            "512-d query must not compare with 128-d profiles" // 执行语句
        ); // 执行语句
        assert!(!store.has_model(FaceModelKind::ArcFace512)); // 断言校验结果
        assert_eq!(store.faces_for(FaceModelKind::Sface128).len(), 1); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn same_name_can_keep_profiles_for_both_models() { // 定义函数 same_name_can_keep_profiles_for_both_models
        let mut store = FaceStore::default(); // 声明可变变量 store
        for model in FaceModelKind::ALL { // 遍历循环
            let mut embedding = vec![0.0; model.embed_dim()]; // 声明可变变量 embedding
            embedding[0] = 1.0; // 赋值 embedding[0]
            store.faces.push(FaceProfile { // 执行语句
                name: "双模型用户".into(), // 字段/参数 name
                embeddings: vec![embedding], // 字段/参数 embeddings
                model, // 传入或列举 model
                thumbnail: None, // 字段/参数 thumbnail
                created_ms: 1, // 字段/参数 created_ms
                updated_ms: 1, // 字段/参数 updated_ms
            }); // 结束代码块
        } // 结束代码块
        assert!(store // 断言校验结果
            .get_for("双模型用户", FaceModelKind::Sface128) // 调用方法 get_for
            .is_some()); // 调用方法 is_some
        assert!(store // 断言校验结果
            .get_for("双模型用户", FaceModelKind::ArcFace512) // 调用方法 get_for
            .is_some()); // 调用方法 is_some
        assert!(store.remove("双模型用户", FaceModelKind::Sface128)); // 断言校验结果
        assert!(!store.has_model(FaceModelKind::Sface128)); // 断言校验结果
        assert!(store.has_model(FaceModelKind::ArcFace512)); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn embedded_models_load_and_run() { // 定义函数 embedded_models_load_and_run
        let mut engine = // 声明可变变量 engine
            FaceEngine::load(FaceModelKind::Sface128).expect("embedded YuNet + SFace should load"); // 执行语句
        let blank = RgbImage::from_pixel(64, 48, Rgb([24, 24, 24])); // 绑定变量 blank
        assert!(engine.detect(&blank).unwrap().is_empty()); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    #[ignore = "set WP_FACE_TEST_IMAGE to a photo containing one frontal face"] // 默认忽略此测试
    fn external_face_image_smoke() { // 定义函数 external_face_image_smoke
        let path = std::env::var("WP_FACE_TEST_IMAGE").expect("WP_FACE_TEST_IMAGE"); // 绑定变量 path
        let img = image::open(&path).expect("open test image").to_rgb8(); // 绑定变量 img
        let mut engine = FaceEngine::load(FaceModelKind::Sface128).expect("models load"); // 声明可变变量 engine
        let faces = engine.detect(&img).expect("detect"); // 绑定变量 faces
        assert!(!faces.is_empty(), "no face detected in {path}"); // 断言校验结果
        println!( // 输出控制台信息
            "detections={} score={:.3} pose={:?} sharpness={:.1}", // 执行语句
            faces.len(), // 执行语句
            faces[0].score, // 执行语句
            estimate_pose(&faces[0]), // 调用 estimate_pose
            region_sharpness(&img, faces[0].bbox) // 调用 region_sharpness
        ); // 执行语句
        let (embedding, thumb) = engine.embed(&img, &faces[0]).expect("embed"); // 解构绑定变量
        assert_eq!(embedding.len(), FaceModelKind::Sface128.embed_dim()); // 断言校验结果
        assert_eq!(thumb.dimensions(), (ALIGN_SIZE as u32, ALIGN_SIZE as u32)); // 断言校验结果
    } // 结束代码块
} // 结束代码块
