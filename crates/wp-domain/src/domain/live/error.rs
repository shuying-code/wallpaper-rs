//! Error type adapted from `ysp-live` (`crates/ysp-core/src/error.rs`).（中文说明：错误）
//! Upstream license: MIT.（中文说明：许可）

#[derive(Debug)] // 派生常用特征实现
pub enum CoreError { // 定义枚举 CoreError
    Json(serde_json::Error), // 调用 Json
    Url(url::ParseError), // 调用 Url
    EmptyPlayUrl, // 构造或分支 EmptyPlayUrl
    UnsupportedScheme(String), // 调用 UnsupportedScheme
    MissingHost, // 构造或分支 MissingHost
    PlayUrlTooLong, // 构造或分支 PlayUrlTooLong
    PlayUrlHasCredentials, // 构造或分支 PlayUrlHasCredentials
    NotHls, // 构造或分支 NotHls
    MissingField(&'static str), // 调用 MissingField
    UnknownBridgeEvent(String), // 调用 UnknownBridgeEvent
    ChannelNameMissing, // 构造或分支 ChannelNameMissing
    InvalidPid(String), // 调用 InvalidPid
    DuplicatePid(String), // 调用 DuplicatePid
    InvalidDate, // 构造或分支 InvalidDate
    EmptyCatalog, // 构造或分支 EmptyCatalog
} // 结束代码块

impl std::fmt::Display for CoreError { // 实现方法或特征
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { // 定义函数 fmt
        match self { // 模式匹配分支
            Self::Json(error) => write!(f, "JSON 解析失败: {error}"), // 匹配分支处理
            Self::Url(error) => write!(f, "URL 解析失败: {error}"), // 匹配分支处理
            Self::EmptyPlayUrl => f.write_str("播放地址为空"), // 匹配分支处理
            Self::UnsupportedScheme(scheme) => { // 匹配分支处理
                write!(f, "播放地址协议不受支持: {scheme}") // 执行语句
            } // 结束代码块
            Self::MissingHost => f.write_str("播放地址缺少主机名"), // 匹配分支处理
            Self::PlayUrlTooLong => f.write_str("播放地址长度超过限制"), // 匹配分支处理
            Self::PlayUrlHasCredentials => f.write_str("播放地址包含用户凭据"), // 匹配分支处理
            Self::NotHls => f.write_str("播放地址不是受支持的直播流(.m3u8/.flv)"), // 匹配分支处理
            Self::MissingField(field) => write!(f, "桥消息缺少字段: {field}"), // 匹配分支处理
            Self::UnknownBridgeEvent(event) => write!(f, "未知桥消息类型: {event}"), // 匹配分支处理
            Self::ChannelNameMissing => f.write_str("频道数据缺少名称"), // 匹配分支处理
            Self::InvalidPid(pid) => write!(f, "频道 PID 非法: {pid}"), // 匹配分支处理
            Self::DuplicatePid(pid) => write!(f, "频道 PID 重复: {pid}"), // 匹配分支处理
            Self::InvalidDate => f.write_str("日期必须为 yyyyMMdd"), // 匹配分支处理
            Self::EmptyCatalog => f.write_str("频道目录为空"), // 匹配分支处理
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

impl std::error::Error for CoreError { // 实现方法或特征
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> { // 定义函数 source
        match self { // 模式匹配分支
            Self::Json(error) => Some(error), // 匹配分支处理
            Self::Url(error) => Some(error), // 匹配分支处理
            _ => None, // 匹配分支处理
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

impl From<serde_json::Error> for CoreError { // 实现方法或特征
    fn from(error: serde_json::Error) -> Self { // 定义函数 from
        Self::Json(error) // 执行语句
    } // 结束代码块
} // 结束代码块

impl From<url::ParseError> for CoreError { // 实现方法或特征
    fn from(error: url::ParseError) -> Self { // 定义函数 from
        Self::Url(error) // 执行语句
    } // 结束代码块
} // 结束代码块
