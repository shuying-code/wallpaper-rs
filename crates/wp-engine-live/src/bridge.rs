//! Official-page bridge protocol adapted from `ysp-live`（中文说明）
//! (`crates/ysp-core/src/bridge.rs`). Upstream license: MIT.（中文说明：许可）

use serde::Deserialize; // 引入模块 serde::Deserialize
use std::fmt; // 引入模块 std::fmt
use url::Url; // 引入模块 url::Url

use wp_domain::domain::live::error::CoreError; // 引入模块 wp_domain::domain::live::error::CoreE...

const MAX_PLAY_URL_LEN: usize = 8192; // 定义常量 MAX_PLAY_URL_LEN

#[derive(Clone, PartialEq, Eq)] // 派生常用特征实现
pub struct PlayUrl { // 定义结构体 PlayUrl
    raw: String, // 字段/参数 raw
    host: String, // 字段/参数 host
    https: bool, // 字段/参数 https
    flv: bool, // 是否为 HTTP-FLV 流
} // 结束代码块

impl PlayUrl { // 实现方法或特征
    pub fn parse(input: &str) -> Result<Self, CoreError> { // 定义公开函数 parse
        let raw = input.trim(); // 绑定变量 raw
        if raw.is_empty() { // 条件判断
            return Err(CoreError::EmptyPlayUrl); // 返回结果
        } // 结束代码块
        if raw.len() > MAX_PLAY_URL_LEN { // 条件判断
            return Err(CoreError::PlayUrlTooLong); // 返回结果
        } // 结束代码块

        let url = Url::parse(raw)?; // 绑定变量 url
        let scheme = url.scheme().to_ascii_lowercase(); // 绑定变量 scheme
        if scheme != "https" && scheme != "http" { // 条件判断
            return Err(CoreError::UnsupportedScheme(scheme)); // 返回结果
        } // 结束代码块
        if !url.username().is_empty() || url.password().is_some() { // 条件判断
            return Err(CoreError::PlayUrlHasCredentials); // 返回结果
        } // 结束代码块

        let host = url // 绑定变量 host
            .host_str() // 调用方法 host_str
            .filter(|host| !host.is_empty()) // 按条件过滤
            .ok_or(CoreError::MissingHost)? // 错误处理与转换
            .to_ascii_lowercase(); // 调用方法 to_ascii_lowercase
        let lower_path = url.path().to_ascii_lowercase();
        let is_m3u8 = lower_path.ends_with(".m3u8");
        let flv = lower_path.ends_with(".flv");
        if !is_m3u8 && !flv { // 条件判断
            return Err(CoreError::NotHls); // 返回结果
        } // 结束代码块

        Ok(Self { // 返回成功结果
            raw: raw.to_string(), // 字段/参数 raw
            host, // 传入或列举 host
            https: scheme == "https", // 字段/参数 https
            flv, // 传入或列举 flv
        }) // 结束代码块
    } // 结束代码块

    pub fn as_str(&self) -> &str { // 定义公开函数 as_str
        &self.raw // 执行语句
    } // 结束代码块

    pub fn host(&self) -> &str { // 定义公开函数 host
        &self.host // 执行语句
    } // 结束代码块

    pub fn is_https(&self) -> bool { // 定义公开函数 is_https
        self.https // 执行语句
    } // 结束代码块

    pub fn is_flv(&self) -> bool { // 定义公开函数 is_flv
        self.flv // 执行语句
    } // 结束代码块
} // 结束代码块

impl fmt::Debug for PlayUrl { // 实现方法或特征
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { // 定义函数 fmt
        f.debug_struct("PlayUrl") // 执行语句
            .field("host", &self.host) // 调用方法 field
            .field("https", &self.https) // 调用方法 field
            .field("query", &"<redacted>") // 调用方法 field
            .finish() // 调用方法 finish
    } // 结束代码块
} // 结束代码块

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)] // 派生常用特征实现
pub struct StreamFormat { // 定义结构体 StreamFormat
    #[serde(default)] // 序列化/反序列化属性
    pub id: Option<i64>, // 字段/参数 id
    #[serde(default, deserialize_with = "deserialize_encrypt")] // 序列化/反序列化属性
    pub encrypt: Option<i64>, // 字段/参数 encrypt
    #[serde(rename = "fn", default)] // 序列化/反序列化属性
    pub fn_name: Option<String>, // 字段/参数 fn_name
    #[serde(default)] // 序列化/反序列化属性
    pub fnname: Option<String>, // 字段/参数 fnname
    #[serde(default)] // 序列化/反序列化属性
    pub defnname: Option<String>, // 字段/参数 defnname
    #[serde(default)] // 序列化/反序列化属性
    pub defnrate: Option<String>, // 字段/参数 defnrate
} // 结束代码块

impl StreamFormat { // 实现方法或特征
    pub fn label(&self) -> String { // 定义公开函数 label
        self.fnname // 执行语句
            .clone() // 克隆数据
            .or_else(|| self.defnname.clone()) // 调用方法 or_else
            .unwrap_or_else(|| { // 调用方法 unwrap_or_else
                self.fn_name // 执行语句
                    .clone() // 克隆数据
                    .unwrap_or_else(|| "未知清晰度".to_string()) // 调用方法 unwrap_or_else
            }) // 结束代码块
    } // 结束代码块

    pub fn is_audio(&self) -> bool { // 定义公开函数 is_audio
        self.fn_name // 执行语句
            .as_deref() // 调用方法 as_deref
            .is_some_and(|name| name.eq_ignore_ascii_case("audio")) // 调用方法 is_some_and
            || [self.fnname.as_deref(), self.defnname.as_deref()] // 执行语句
                .into_iter() // 调用方法 into_iter
                .flatten() // 调用方法 flatten
                .any(|label| label.to_ascii_lowercase().contains("audio")) // 调用方法 any
    } // 结束代码块

    /// 从清晰度名称中尽量提取数值档位；官方接口不同频道返回的命名并不统一。
    pub fn quality_score(&self) -> u32 { // 定义公开函数 quality_score
        let mut best = 0; // 声明可变变量 best
        for value in [ // 遍历循环
            self.fn_name.as_deref(), // 执行语句
            self.fnname.as_deref(), // 执行语句
            self.defnname.as_deref(), // 执行语句
            self.defnrate.as_deref(), // 执行语句
        ] // 结束代码块
        .into_iter() // 调用方法 into_iter
        .flatten() // 调用方法 flatten
        { // 开始代码块
            best = best.max(quality_score_text(value)); // 赋值 best
        } // 结束代码块
        if best > 0 { // 条件判断
            return best; // 返回结果
        } // 结束代码块
        match self // 模式匹配分支
            .fn_name // 调用方法 fn_name
            .as_deref() // 调用方法 as_deref
            .unwrap_or_default() // 调用方法 unwrap_or_default
            .to_ascii_lowercase() // 调用方法 to_ascii_lowercase
            .as_str() // 调用方法 as_str
        { // 开始代码块
            "8k" | "uhd8" => 4320, // 匹配分支处理
            "4k" | "uhd" => 2160, // 匹配分支处理
            "2k" | "qhd" => 1440, // 匹配分支处理
            "fhd" => 1080, // 匹配分支处理
            "shd" => 720, // 匹配分支处理
            "hd" => 540, // 匹配分支处理
            "sd" => 360, // 匹配分支处理
            _ => 0, // 匹配分支处理
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

fn quality_score_text(input: &str) -> u32 { // 定义函数 quality_score_text
    let lower = input.to_ascii_lowercase(); // 绑定变量 lower
    let mut best = 0; // 声明可变变量 best
    if lower.contains("8k") { // 条件判断
        best = 4320; // 赋值 best
    } else if lower.contains("4k") || lower.contains("2160") { // 否则若满足条件
        best = 2160; // 赋值 best
    } else if lower.contains("2k") || lower.contains("1440") { // 否则若满足条件
        best = 1440; // 赋值 best
    } // 结束代码块

    let bytes = lower.as_bytes(); // 绑定变量 bytes
    let mut index = 0; // 声明可变变量 index
    while index < bytes.len() { // 条件循环
        if !bytes[index].is_ascii_digit() { // 条件判断
            index += 1; // 执行语句
            continue; // 跳过本轮继续循环
        } // 结束代码块
        let start = index; // 绑定变量 start
        let mut value = 0u32; // 声明可变变量 value
        while index < bytes.len() && bytes[index].is_ascii_digit() { // 条件循环
            value = value // 赋值 value
                .saturating_mul(10) // 调用方法 saturating_mul
                .saturating_add((bytes[index] - b'0') as u32); // 调用方法 saturating_add
            index += 1; // 执行语句
        } // 结束代码块
        if index - start <= 4 && (240..=4320).contains(&value) { // 条件判断
            best = best.max(value); // 赋值 best
        } // 结束代码块
    } // 结束代码块

    if best == 0 { // 条件判断
        if lower.contains("蓝光") { // 条件判断
            best = 1080; // 赋值 best
        } else if lower.contains("超清") { // 否则若满足条件
            best = 720; // 赋值 best
        } else if lower.contains("高清") { // 否则若满足条件
            best = 480; // 赋值 best
        } else if lower.contains("标清") { // 否则若满足条件
            best = 360; // 赋值 best
        } // 结束代码块
    } // 结束代码块
    best // 执行语句
} // 结束代码块

/// 返回去重后的视频清晰度，按从高到低排列。官方接口通常按低到高排列，
/// 同档位时保留后面的条目，避免切台回退时重复选择同一个定义。
pub fn formats_high_to_low(formats: &[StreamFormat]) -> Vec<StreamFormat> { // 定义公开函数 formats_high_to_low
    let mut ranked: Vec<(usize, StreamFormat, u32)> = formats // 声明可变变量 ranked
        .iter() // 调用方法 iter
        .enumerate() // 调用方法 enumerate
        .filter(|(_, format)| !format.is_audio() && format.fn_name.is_some()) // 按条件过滤
        .map(|(index, format)| (index, format.clone(), format.quality_score())) // 映射转换值
        .collect(); // 收集为集合
    ranked.sort_by(|left, right| right.2.cmp(&left.2).then_with(|| right.0.cmp(&left.0))); // 执行语句

    let mut seen = std::collections::HashSet::new(); // 声明可变变量 seen
    ranked // 执行语句
        .into_iter() // 调用方法 into_iter
        .filter_map(|(_, format, _)| { // 调用方法 filter_map
            let key = format.fn_name.clone()?; // 绑定变量 key
            seen.insert(key).then_some(format) // 执行语句
        }) // 结束代码块
        .collect() // 收集为集合
} // 结束代码块

fn deserialize_encrypt<'de, D>(deserializer: D) -> Result<Option<i64>, D::Error> // 定义函数 deserialize_encrypt
where // 泛型约束条件
    D: serde::Deserializer<'de>, // 执行语句
{ // 开始代码块
    let raw = Option::<serde_json::Value>::deserialize(deserializer)?; // 绑定变量 raw
    Ok(raw.and_then(|value| match value { // 返回成功结果
        serde_json::Value::Number(number) => number.as_i64(), // 匹配分支处理
        serde_json::Value::String(text) => text.parse().ok(), // 匹配分支处理
        _ => None, // 匹配分支处理
    })) // 执行语句
} // 结束代码块

#[derive(Debug, Clone, PartialEq, Eq)] // 派生常用特征实现
pub struct LiveInfo { // 定义结构体 LiveInfo
    pub play_url: PlayUrl, // 字段/参数 play_url
    pub definition: Option<String>, // 字段/参数 definition
    pub formats: Vec<StreamFormat>, // 字段/参数 formats
    pub live_pid: Option<String>, // 字段/参数 live_pid
    pub encrypt: Option<i64>, // 字段/参数 encrypt
} // 结束代码块

impl LiveInfo { // 实现方法或特征
    pub fn encryption(&self) -> Option<i64> { // 定义公开函数 encryption
        self.encrypt // 执行语句
            .or_else(|| self.formats.iter().find_map(|format| format.encrypt)) // 调用方法 or_else
    } // 结束代码块

    /// A non-zero upstream encryption flag means the raw HLS video cannot be（中文说明：视频）
    /// decoded by mpv. Those channels must stay on the official player.（中文说明：通道）
    pub fn encrypted(&self) -> bool { // 定义公开函数 encrypted
        self.encryption().is_some_and(|value| value != 0) // 调用 encryption
    } // 结束代码块
} // 结束代码块

#[derive(Debug, Clone, PartialEq)] // 派生常用特征实现
pub struct PlaybackStatus { // 定义结构体 PlaybackStatus
    pub kind: String, // 字段/参数 kind
    pub width: u32, // 字段/参数 width
    pub height: u32, // 字段/参数 height
    pub current_time: Option<f64>, // 字段/参数 current_time
    pub backup: bool, // 字段/参数 backup
    pub message: Option<String>, // 字段/参数 message
} // 结束代码块

#[derive(Debug, Clone, PartialEq)] // 派生常用特征实现
pub enum BridgeEvent { // 定义枚举 BridgeEvent
    LiveInfo(LiveInfo), // 调用 LiveInfo
    Playback(PlaybackStatus), // 调用 Playback
    Ready { // 构造或分支 Ready
        url: Option<String>, // 字段/参数 url
    }, // 结束代码块
    Error { // 构造或分支 Error
        code: Option<String>, // 字段/参数 code
        message: String, // 字段/参数 message
    }, // 结束代码块
    Ignored { // 构造或分支 Ignored
        kind: String, // 字段/参数 kind
    }, // 结束代码块
} // 结束代码块

impl BridgeEvent { // 实现方法或特征
    pub fn from_ipc(raw: &str) -> Result<Self, CoreError> { // 定义公开函数 from_ipc
        let value: serde_json::Value = serde_json::from_str(raw)?; // 绑定变量 value
        let kind = value // 绑定变量 kind
            .get("type") // 调用方法 get
            .and_then(serde_json::Value::as_str) // 映射转换值
            .ok_or(CoreError::MissingField("type"))?; // 错误处理与转换

        match kind { // 模式匹配分支
            "live_info" => { // 匹配分支处理
                let playurl = value // 绑定变量 playurl
                    .get("playurl") // 调用方法 get
                    .and_then(serde_json::Value::as_str) // 映射转换值
                    .ok_or(CoreError::MissingField("playurl"))?; // 错误处理与转换
                let play_url = PlayUrl::parse(playurl)?; // 绑定变量 play_url
                let formats = value // 绑定变量 formats
                    .get("formats") // 调用方法 get
                    .cloned() // 调用方法 cloned
                    .map(serde_json::from_value) // 映射转换值
                    .transpose()? // 调用方法 transpose
                    .unwrap_or_default(); // 调用方法 unwrap_or_default

                let encrypt = value.get("encrypt").and_then(|raw| { // 绑定变量 encrypt
                    raw.as_i64() // 执行语句
                        .or_else(|| raw.as_str().and_then(|text| text.parse().ok())) // 调用方法 or_else
                }); // 结束代码块

                Ok(Self::LiveInfo(LiveInfo { // 返回成功结果
                    play_url, // 传入或列举 play_url
                    definition: value // 字段/参数 definition
                        .get("defn") // 调用方法 get
                        .and_then(serde_json::Value::as_str) // 映射转换值
                        .map(str::to_owned), // 映射转换值
                    formats, // 传入或列举 formats
                    live_pid: value // 字段/参数 live_pid
                        .get("livepid") // 调用方法 get
                        .and_then(serde_json::Value::as_str) // 映射转换值
                        .map(str::to_owned), // 映射转换值
                    encrypt, // 传入或列举 encrypt
                })) // 执行语句
            } // 结束代码块
            "bridge_ready" => Ok(Self::Ready { // 匹配分支处理
                url: value // 字段/参数 url
                    .get("url") // 调用方法 get
                    .and_then(serde_json::Value::as_str) // 映射转换值
                    .map(str::to_owned), // 映射转换值
            }), // 执行语句
            "error" => Ok(Self::Error { // 匹配分支处理
                code: value // 字段/参数 code
                    .get("code") // 调用方法 get
                    .and_then(serde_json::Value::as_str) // 映射转换值
                    .map(str::to_owned), // 映射转换值
                message: value // 字段/参数 message
                    .get("message") // 调用方法 get
                    .and_then(serde_json::Value::as_str) // 映射转换值
                    .unwrap_or("鉴权桥未知错误") // 调用方法 unwrap_or
                    .to_string(), // 类型/字符串转换
            }), // 执行语句
            "playing" | "buffering" | "video_size" | "video_progress" | "playback_error" => { // 匹配分支处理
                Ok(Self::Playback(PlaybackStatus { // 返回成功结果
                    kind: kind.to_string(), // 字段/参数 kind
                    width: value // 字段/参数 width
                        .get("width") // 调用方法 get
                        .and_then(serde_json::Value::as_u64) // 映射转换值
                        .unwrap_or(0) as u32, // 调用方法 unwrap_or
                    height: value // 字段/参数 height
                        .get("height") // 调用方法 get
                        .and_then(serde_json::Value::as_u64) // 映射转换值
                        .unwrap_or(0) as u32, // 调用方法 unwrap_or
                    current_time: value.get("currentTime").and_then(serde_json::Value::as_f64), // 字段/参数 current_time
                    backup: value // 字段/参数 backup
                        .get("backup") // 调用方法 get
                        .and_then(serde_json::Value::as_bool) // 映射转换值
                        .unwrap_or(false), // 调用方法 unwrap_or
                    message: value // 字段/参数 message
                        .get("message") // 调用方法 get
                        .and_then(serde_json::Value::as_str) // 映射转换值
                        .map(str::to_owned), // 映射转换值
                })) // 执行语句
            } // 结束代码块
            other => Err(CoreError::UnknownBridgeEvent(other.to_string())), // 匹配分支处理
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*

    #[test] // 单元测试用例标记
    fn parses_realistic_bridge_message() { // 定义函数 parses_realistic_bridge_message
        let raw = r#"{
            "type":"live_info",
            "playurl":"https://live.example.ysp.cctv.cn/opaque/2024078203_web.m3u8?from=player&svrtime=1&pid=600001859",
            "defn":"fhd",
            "livepid":"600001859",
            "formats":[{"id":2024078203,"fn":"fhd","fnname":"蓝光 1080P","defnrate":"1080P"}]
        }"#; // 执行语句
        let event = BridgeEvent::from_ipc(raw).unwrap(); // 绑定变量 event
        let BridgeEvent::LiveInfo(info) = event else { // 绑定变量 BridgeEvent
            panic!("expected live_info"); // 异常终止或未实现分支
        }; // 结束代码块
        assert_eq!(info.play_url.host(), "live.example.ysp.cctv.cn"); // 断言校验结果
        assert_eq!(info.definition.as_deref(), Some("fhd")); // 断言校验结果
        assert_eq!(info.formats[0].label(), "蓝光 1080P"); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn rejects_non_hls_and_unsafe_urls() { // 定义函数 rejects_non_hls_and_unsafe_urls
        assert!(matches!( // 断言校验结果
            PlayUrl::parse("javascript:alert(1)"), // 执行语句
            Err(CoreError::UnsupportedScheme(_)) // 返回错误结果
        )); // 执行语句
        assert!(matches!( // 断言校验结果
            PlayUrl::parse("file:///etc/passwd.m3u8"), // 执行语句
            Err(CoreError::UnsupportedScheme(_)) // 返回错误结果
        )); // 执行语句
        assert!(matches!( // 断言校验结果
            PlayUrl::parse("https://example.com/video.mp4"), // 执行语句
            Err(CoreError::NotHls) // 返回错误结果
        )); // 执行语句
        let flv_url = PlayUrl::parse("https://tlive.fengshows.com/live/0701pin48.flv?txSecret=abc").unwrap();
        assert!(flv_url.is_flv());
        assert!(flv_url.is_https());
        let hls_url = PlayUrl::parse("https://tcdn.itouchtv.cn/live/nfws.m3u8?t_token=abc").unwrap();
        assert!(!hls_url.is_flv());
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn debug_redacts_query_and_path_secrets() { // 定义函数 debug_redacts_query_and_path_secrets
        let url = // 绑定变量 url
            PlayUrl::parse("https://cdn.example.com/secret-token/channel.m3u8?ysign=super-secret") // 执行语句
                .unwrap(); // 提取结果值
        let debug = format!("{url:?}"); // 绑定变量 debug
        assert!(debug.contains("cdn.example.com")); // 断言校验结果
        assert!(!debug.contains("super-secret")); // 断言校验结果
        assert!(!debug.contains("secret-token")); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn optional_playback_events_are_parsed() { // 定义函数 optional_playback_events_are_parsed
        for kind in [ // 遍历循环
            "playing", // 执行语句
            "buffering", // 执行语句
            "video_size", // 执行语句
            "video_progress", // 执行语句
            "playback_error", // 执行语句
        ] { // 执行语句
            let raw = format!(r#"{{"type":"{kind}","width":1280,"height":720,"currentTime":3.5}}"#); // 绑定变量 raw
            let event = BridgeEvent::from_ipc(&raw).unwrap(); // 绑定变量 event
            let BridgeEvent::Playback(status) = event else { // 绑定变量 BridgeEvent
                panic!("expected playback status for {kind}"); // 异常终止或未实现分支
            }; // 结束代码块
            assert_eq!(status.kind, kind); // 断言校验结果
            assert_eq!(status.width, 1280); // 断言校验结果
            assert_eq!(status.height, 720); // 断言校验结果
            assert_eq!(status.current_time, Some(3.5)); // 断言校验结果
        } // 结束代码块
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn parses_encryption_flag_from_live_info() { // 定义函数 parses_encryption_flag_from_live_info
        let raw = r#"{
            "type":"live_info",
            "playurl":"https://live.example.ysp.cctv.cn/opaque/channel.m3u8?pid=600002521",
            "defn":"fhd",
            "livepid":"600002521",
            "encrypt":2,
            "formats":[{"id":1,"fn":"fhd","fnname":"蓝光 1080P","encrypt":2}]
        }"#; // 执行语句
        let BridgeEvent::LiveInfo(info) = BridgeEvent::from_ipc(raw).unwrap() else { // 绑定变量 BridgeEvent
            panic!("expected live_info"); // 异常终止或未实现分支
        }; // 结束代码块
        assert_eq!(info.encryption(), Some(2)); // 断言校验结果
        assert!(info.encrypted()); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn encryption_falls_back_to_format_flags() { // 定义函数 encryption_falls_back_to_format_flags
        let raw = r#"{
            "type":"live_info",
            "playurl":"https://live.example.ysp.cctv.cn/opaque/channel.m3u8?pid=600002521",
            "defn":"fhd",
            "formats":[{"id":1,"fn":"fhd","fnname":"蓝光 1080P","encrypt":"2"}]
        }"#; // 执行语句
        let BridgeEvent::LiveInfo(info) = BridgeEvent::from_ipc(raw).unwrap() else { // 绑定变量 BridgeEvent
            panic!("expected live_info"); // 异常终止或未实现分支
        }; // 结束代码块
        assert_eq!(info.encryption(), Some(2)); // 断言校验结果
        assert!(info.encrypted()); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn clear_stream_is_not_encrypted() { // 定义函数 clear_stream_is_not_encrypted
        let raw = r#"{
            "type":"live_info",
            "playurl":"https://live.example.ysp.cctv.cn/opaque/channel.m3u8?pid=600152137",
            "defn":"fhd",
            "encrypt":0,
            "formats":[{"id":1,"fn":"fhd","fnname":"蓝光 1080P","encrypt":0}]
        }"#; // 执行语句
        let BridgeEvent::LiveInfo(info) = BridgeEvent::from_ipc(raw).unwrap() else { // 绑定变量 BridgeEvent
            panic!("expected live_info"); // 异常终止或未实现分支
        }; // 结束代码块
        assert_eq!(info.encryption(), Some(0)); // 断言校验结果
        assert!(!info.encrypted()); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn formats_are_ranked_high_to_low_and_audio_is_removed() { // 定义函数 formats_are_ranked_high_to_low_and_audio_is_removed
        let formats = vec![ // 绑定变量 formats
            StreamFormat { // 构造或分支 StreamFormat
                id: Some(1), // 字段/参数 id
                encrypt: Some(0), // 字段/参数 encrypt
                fn_name: Some("sd".into()), // 字段/参数 fn_name
                fnname: Some("标清 360P".into()), // 字段/参数 fnname
                defnname: None, // 字段/参数 defnname
                defnrate: Some("360P".into()), // 字段/参数 defnrate
            }, // 结束代码块
            StreamFormat { // 构造或分支 StreamFormat
                id: Some(2), // 字段/参数 id
                encrypt: Some(0), // 字段/参数 encrypt
                fn_name: Some("audio".into()), // 字段/参数 fn_name
                fnname: Some("audio".into()), // 字段/参数 fnname
                defnname: None, // 字段/参数 defnname
                defnrate: None, // 字段/参数 defnrate
            }, // 结束代码块
            StreamFormat { // 构造或分支 StreamFormat
                id: Some(3), // 字段/参数 id
                encrypt: Some(0), // 字段/参数 encrypt
                fn_name: Some("fhd".into()), // 字段/参数 fn_name
                fnname: Some("蓝光 1080P".into()), // 字段/参数 fnname
                defnname: None, // 字段/参数 defnname
                defnrate: Some("1080P".into()), // 字段/参数 defnrate
            }, // 结束代码块
            StreamFormat { // 构造或分支 StreamFormat
                id: Some(4), // 字段/参数 id
                encrypt: Some(0), // 字段/参数 encrypt
                fn_name: Some("uhd".into()), // 字段/参数 fn_name
                fnname: Some("4K".into()), // 字段/参数 fnname
                defnname: None, // 字段/参数 defnname
                defnrate: Some("2160P".into()), // 字段/参数 defnrate
            }, // 结束代码块
        ]; // 执行语句
        let ranked = formats_high_to_low(&formats); // 绑定变量 ranked
        let names = ranked // 绑定变量 names
            .iter() // 调用方法 iter
            .filter_map(|format| format.fn_name.as_deref()) // 调用方法 filter_map
            .collect::<Vec<_>>(); // 收集为集合
        assert_eq!(names, ["uhd", "fhd", "sd"]); // 断言校验结果
    } // 结束代码块
} // 结束代码块
