//! Error type adapted from `ysp-live` (`crates/ysp-core/src/error.rs`).
//! Upstream license: MIT.

#[derive(Debug)]
pub enum CoreError {
    Json(serde_json::Error),
    Url(url::ParseError),
    EmptyPlayUrl,
    UnsupportedScheme(String),
    MissingHost,
    PlayUrlTooLong,
    PlayUrlHasCredentials,
    NotHls,
    MissingField(&'static str),
    UnknownBridgeEvent(String),
    ChannelNameMissing,
    InvalidPid(String),
    DuplicatePid(String),
    InvalidDate,
    EmptyCatalog,
}

impl std::fmt::Display for CoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Json(error) => write!(f, "JSON 解析失败: {error}"),
            Self::Url(error) => write!(f, "URL 解析失败: {error}"),
            Self::EmptyPlayUrl => f.write_str("播放地址为空"),
            Self::UnsupportedScheme(scheme) => {
                write!(f, "播放地址协议不受支持: {scheme}")
            }
            Self::MissingHost => f.write_str("播放地址缺少主机名"),
            Self::PlayUrlTooLong => f.write_str("播放地址长度超过限制"),
            Self::PlayUrlHasCredentials => f.write_str("播放地址包含用户凭据"),
            Self::NotHls => f.write_str("播放地址不是 HLS(.m3u8)"),
            Self::MissingField(field) => write!(f, "桥消息缺少字段: {field}"),
            Self::UnknownBridgeEvent(event) => write!(f, "未知桥消息类型: {event}"),
            Self::ChannelNameMissing => f.write_str("频道数据缺少名称"),
            Self::InvalidPid(pid) => write!(f, "频道 PID 非法: {pid}"),
            Self::DuplicatePid(pid) => write!(f, "频道 PID 重复: {pid}"),
            Self::InvalidDate => f.write_str("日期必须为 yyyyMMdd"),
            Self::EmptyCatalog => f.write_str("频道目录为空"),
        }
    }
}

impl std::error::Error for CoreError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Json(error) => Some(error),
            Self::Url(error) => Some(error),
            _ => None,
        }
    }
}

impl From<serde_json::Error> for CoreError {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error)
    }
}

impl From<url::ParseError> for CoreError {
    fn from(error: url::ParseError) -> Self {
        Self::Url(error)
    }
}
