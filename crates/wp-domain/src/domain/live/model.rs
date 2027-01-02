//! Channel catalog adapted from `ysp-live` (`crates/ysp-core/src/model.rs`).（中文说明：通道、模型）
//! Upstream license: MIT.（中文说明：许可）

use serde::{Deserialize, Deserializer, Serialize}; // 引入模块 serde::
use std::fmt; // 引入模块 std::fmt
use url::Url; // 引入模块 url::Url

use super::error::CoreError; // 引入模块 super::error::CoreError

const ALLOWED_OFFICIAL_HOSTS: [&str; 8] = [
    "yangshipin.cn",
    "cctv.com",
    "cctv.cn",
    "cntv.cn",
    "fengshows.com",
    "fengshows.cn",
    "gdtv.cn",
    "itouchtv.cn",
];

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)] // 派生常用特征实现
#[serde(rename_all = "snake_case")] // 序列化/反序列化属性
pub enum ChannelSource { // 定义枚举 ChannelSource
    #[default] // 标记默认枚举分支
    Yangshipin, // 构造或分支 Yangshipin
    Fengshows, // 构造或分支 Fengshows
    Gdtv, // 构造或分支 Gdtv
} // 结束代码块

impl ChannelSource { // 实现方法或特征
    pub fn referer(self) -> &'static str { // 定义公开函数 referer
        match self { // 模式匹配分支
            Self::Yangshipin => "https://yangshipin.cn/", // 匹配分支处理
            Self::Fengshows => "https://www.fengshows.com/", // 匹配分支处理
            Self::Gdtv => "https://www.gdtv.cn/", // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    pub fn origin(self) -> &'static str { // 定义公开函数 origin
        match self { // 模式匹配分支
            Self::Yangshipin => "https://yangshipin.cn", // 匹配分支处理
            Self::Fengshows => "https://www.fengshows.com", // 匹配分支处理
            Self::Gdtv => "https://www.gdtv.cn", // 匹配分支处理
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

impl<'de> Deserialize<'de> for ChannelSource { // 实现方法或特征
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error> // 定义函数 deserialize
    where // 泛型约束条件
        D: Deserializer<'de>, // 执行语句
    { // 开始代码块
        let value = String::deserialize(deserializer)?; // 绑定变量 value
        Ok(match value.to_ascii_lowercase().as_str() { // 返回成功结果
            "fengshows" | "phoenix" => Self::Fengshows, // 匹配分支处理
            "gdtv" | "guangdong" => Self::Gdtv, // 匹配分支处理
            _ => Self::Yangshipin, // 匹配分支处理
        }) // 结束代码块
    } // 结束代码块
} // 结束代码块

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)] // 派生常用特征实现
pub struct QualityOption { // 定义结构体 QualityOption
    pub definition: String, // 字段/参数 definition
    pub label: String, // 字段/参数 label
} // 结束代码块

/// 播放器悬浮控制面板的只读状态。宿主进程用它同步频道、清晰度、窗口模式
/// 等按钮；不包含播放地址或任何鉴权参数。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)] // 派生常用特征实现
#[serde(rename_all = "camelCase")] // 序列化/反序列化属性
pub struct OverlayState { // 定义结构体 OverlayState
    pub channel: Option<String>, // 字段/参数 channel
    pub mode: Option<String>, // 字段/参数 mode
    pub fullscreen: bool, // 字段/参数 fullscreen
    pub busy: bool, // 字段/参数 busy
    pub qualities: Vec<QualityOption>, // 字段/参数 qualities
    pub current_quality: Option<String>, // 字段/参数 current_quality
    pub player_pid: Option<u32>, // 字段/参数 player_pid
} // 结束代码块

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)] // 派生常用特征实现
#[serde(rename_all = "snake_case")] // 序列化/反序列化属性
pub enum ChannelKind { // 定义枚举 ChannelKind
    Cctv, // 构造或分支 Cctv
    Satellite, // 构造或分支 Satellite
    Guangdong, // 构造或分支 Guangdong
    Phoenix, // 构造或分支 Phoenix
    #[default] // 标记默认枚举分支
    Other, // 构造或分支 Other
} // 结束代码块

impl ChannelKind { // 实现方法或特征
    pub fn label(self) -> &'static str { // 定义公开函数 label
        match self { // 模式匹配分支
            Self::Cctv => "央视", // 匹配分支处理
            Self::Satellite => "卫视", // 匹配分支处理
            Self::Guangdong => "广东", // 匹配分支处理
            Self::Phoenix => "凤凰", // 匹配分支处理
            Self::Other => "其他", // 匹配分支处理
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

impl<'de> Deserialize<'de> for ChannelKind { // 实现方法或特征
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error> // 定义函数 deserialize
    where // 泛型约束条件
        D: Deserializer<'de>, // 执行语句
    { // 开始代码块
        let value = String::deserialize(deserializer)?; // 绑定变量 value
        Ok(match value.to_ascii_lowercase().as_str() { // 返回成功结果
            "cctv" | "yangshi" | "cctv_hd" => Self::Cctv, // 匹配分支处理
            "satellite" | "weishi" | "local" => Self::Satellite, // 匹配分支处理
            "gdtv" | "guangdong" => Self::Guangdong, // 匹配分支处理
            "fengshows" | "phoenix" => Self::Phoenix, // 匹配分支处理
            _ => Self::Other, // 匹配分支处理
        }) // 结束代码块
    } // 结束代码块
} // 结束代码块

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)] // 派生常用特征实现
pub struct Channel { // 定义结构体 Channel
    #[serde(rename = "channelName", alias = "name")] // 序列化/反序列化属性
    pub name: String, // 字段/参数 name

    #[serde(default)] // 序列化/反序列化属性
    pub pid: String, // 字段/参数 pid

    #[serde(rename = "streamId", alias = "stream_id", default)] // 序列化/反序列化属性
    pub stream_id: String, // 字段/参数 stream_id

    #[serde(rename = "channelType", alias = "kind", default)] // 序列化/反序列化属性
    pub kind: ChannelKind, // 字段/参数 kind

    #[serde(default)] // 序列化/反序列化属性
    pub source: ChannelSource, // 字段/参数 source

    #[serde(rename = "pageUrl", alias = "page_url", default)] // 序列化/反序列化属性
    pub page_url: Option<String>, // 字段/参数 page_url

    #[serde(rename = "payType", alias = "pay_type", default)] // 序列化/反序列化属性
    pub pay_type: String, // 字段/参数 pay_type

    #[serde(rename = "isVip", alias = "is_vip", default)] // 序列化/反序列化属性
    pub is_vip: bool, // 字段/参数 is_vip

    #[serde(rename = "isLimitedFree", alias = "is_limited_free", default)] // 序列化/反序列化属性
    pub is_limited_free: bool, // 字段/参数 is_limited_free

    #[serde(rename = "is4K", alias = "is_4k", default)] // 序列化/反序列化属性
    pub is_4k: bool, // 字段/参数 is_4k

    #[serde(rename = "isScreenFlag", alias = "is_screen_supported", default)] // 序列化/反序列化属性
    pub is_screen_supported: bool, // 字段/参数 is_screen_supported
} // 结束代码块

impl Channel { // 实现方法或特征
    pub fn page_url(&self) -> Result<String, CoreError> { // 定义公开函数 page_url
        validate_pid(&self.pid)?; // 调用 validate_pid
        if let Some(raw) = self.page_url.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            let url = Url::parse(raw)?;
            let scheme = url.scheme().to_ascii_lowercase();
            if scheme != "https" {
                return Err(CoreError::UnsupportedScheme(scheme));
            }
            if !url.username().is_empty() || url.password().is_some() {
                return Err(CoreError::PlayUrlHasCredentials);
            }
            let host = url
                .host_str()
                .filter(|h| !h.is_empty())
                .ok_or(CoreError::MissingHost)?;
            if !is_allowed_official_host(host) {
                return Err(CoreError::UnsupportedScheme(host.to_ascii_lowercase()));
            }
            return Ok(raw.to_string());
        }
        Ok(format!("https://yangshipin.cn/tv/home?pid={}", self.pid)) // 返回成功结果
    } // 结束代码块

    pub fn requires_membership(&self) -> bool { // 定义公开函数 requires_membership
        self.is_vip || self.pay_type == "880" // 执行语句
    } // 结束代码块

    pub fn badge(&self) -> Option<&'static str> { // 定义公开函数 badge
        if self.is_limited_free { // 条件判断
            Some("限免") // 构造有值选项
        } else if self.requires_membership() { // 否则若满足条件
            Some("VIP") // 构造有值选项
        } else { // 否则分支
            None // 空选项值
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

impl fmt::Display for Channel { // 实现方法或特征
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { // 定义函数 fmt
        match self.badge() { // 模式匹配分支
            Some(badge) => write!(f, "{} ({badge})", self.name), // 构造有值选项
            None => f.write_str(&self.name), // 匹配分支处理
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)] // 派生常用特征实现
#[serde(transparent)] // 序列化/反序列化属性
pub struct ChannelCatalog { // 定义结构体 ChannelCatalog
    pub channels: Vec<Channel>, // 字段/参数 channels
} // 结束代码块

impl ChannelCatalog { // 实现方法或特征
    pub fn from_json(input: &str) -> Result<Self, CoreError> { // 定义公开函数 from_json
        let catalog: Self = serde_json::from_str(input)?; // 绑定变量 catalog
        catalog.validate()?; // 错误向上传播
        Ok(catalog) // 返回成功结果
    } // 结束代码块

    pub fn bundled() -> Result<Self, CoreError> { // 定义公开函数 bundled
        Self::from_json(include_str!("../../../../../assets/live/channels.json")) // 执行语句
    } // 结束代码块

    pub fn validate(&self) -> Result<(), CoreError> { // 定义公开函数 validate
        if self.channels.is_empty() { // 条件判断
            return Err(CoreError::EmptyCatalog); // 返回结果
        } // 结束代码块

        let mut seen = std::collections::HashSet::new(); // 声明可变变量 seen
        for channel in &self.channels { // 遍历循环
            if channel.name.trim().is_empty() { // 条件判断
                return Err(CoreError::ChannelNameMissing); // 返回结果
            } // 结束代码块
            channel.page_url()?; // 校验 PID 与自定义官方页面地址
            if !seen.insert(channel.pid.as_str()) { // 条件判断
                return Err(CoreError::DuplicatePid(channel.pid.clone())); // 返回结果
            } // 结束代码块
        } // 结束代码块
        Ok(()) // 返回成功结果
    } // 结束代码块

    pub fn cctv(&self) -> impl Iterator<Item = &Channel> { // 定义公开函数 cctv
        self.channels // 执行语句
            .iter() // 调用方法 iter
            .filter(|channel| channel.kind == ChannelKind::Cctv) // 按条件过滤
    } // 结束代码块

    pub fn satellite(&self) -> impl Iterator<Item = &Channel> { // 定义公开函数 satellite
        self.channels // 执行语句
            .iter() // 调用方法 iter
            .filter(|channel| channel.kind == ChannelKind::Satellite) // 按条件过滤
    } // 结束代码块

    pub fn guangdong(&self) -> impl Iterator<Item = &Channel> { // 定义公开函数 guangdong
        self.channels // 执行语句
            .iter() // 调用方法 iter
            .filter(|channel| channel.kind == ChannelKind::Guangdong) // 按条件过滤
    } // 结束代码块

    pub fn phoenix(&self) -> impl Iterator<Item = &Channel> { // 定义公开函数 phoenix
        self.channels // 执行语句
            .iter() // 调用方法 iter
            .filter(|channel| channel.kind == ChannelKind::Phoenix) // 按条件过滤
    } // 结束代码块

    pub fn find_pid(&self, pid: &str) -> Option<&Channel> { // 定义公开函数 find_pid
        self.channels.iter().find(|channel| channel.pid == pid) // 执行语句
    } // 结束代码块

    pub fn find_name(&self, name: &str) -> Option<&Channel> { // 定义公开函数 find_name
        let wanted = name.trim().to_ascii_lowercase(); // 绑定变量 wanted
        self.channels // 执行语句
            .iter() // 调用方法 iter
            .find(|channel| channel.name.trim().to_ascii_lowercase() == wanted) // 调用方法 find
    } // 结束代码块
} // 结束代码块

pub fn is_allowed_official_host(host: &str) -> bool { // 定义公开函数 is_allowed_official_host
    let host = host.to_ascii_lowercase(); // 绑定变量 host
    ALLOWED_OFFICIAL_HOSTS
        .iter()
        .any(|domain| host == *domain || host.ends_with(&format!(".{domain}")))
} // 结束代码块

pub fn is_yangshipin_pid(pid: &str) -> bool { // 定义公开函数 is_yangshipin_pid
    !pid.is_empty() && pid.len() <= 32 && pid.bytes().all(|byte| byte.is_ascii_digit())
} // 结束代码块

pub fn validate_pid(pid: &str) -> Result<(), CoreError> { // 定义公开函数 validate_pid
    if pid.is_empty()
        || pid.len() > 64
        || !pid
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
    { // 条件判断
        return Err(CoreError::InvalidPid(pid.to_string())); // 返回结果
    } // 结束代码块
    Ok(()) // 返回成功结果
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*

    #[test] // 单元测试用例标记
    fn bundled_catalog_has_cctv_and_satellite_channels() { // 定义函数 bundled_catalog_has_cctv_and_satellite_channels
        let catalog = ChannelCatalog::bundled().expect("bundled catalog must parse"); // 绑定变量 catalog
        assert_eq!(catalog.channels.len(), 85); // 断言校验结果
        assert_eq!(catalog.cctv().count(), 40); // 断言校验结果
        assert_eq!(catalog.satellite().count(), 24); // 断言校验结果
        assert_eq!(catalog.guangdong().count(), 18); // 断言校验结果
        assert_eq!(catalog.phoenix().count(), 3); // 断言校验结果
        assert_eq!( // 断言校验结果
            catalog // 执行语句
                .find_pid("600152137") // 调用方法 find_pid
                .map(|channel| channel.name.as_str()), // 映射转换值
            Some("天津卫视") // 构造有值选项
        ); // 执行语句
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn channel_page_url_is_built_from_pid() { // 定义函数 channel_page_url_is_built_from_pid
        let catalog = ChannelCatalog::bundled().unwrap(); // 绑定变量 catalog
        let channel = catalog.find_name("cctv1").unwrap(); // 绑定变量 channel
        assert_eq!( // 断言校验结果
            channel.page_url().unwrap(), // 执行语句
            "https://yangshipin.cn/tv/home?pid=600001859" // 执行语句
        ); // 执行语句
        let gdtv = catalog.find_name("大湾区卫视").unwrap();
        assert_eq!(gdtv.source, ChannelSource::Gdtv);
        assert_eq!(
            gdtv.page_url().unwrap(),
            "https://www.gdtv.cn/tvChannelDetail/51"
        );
        let phoenix = catalog.find_name("凤凰资讯台").unwrap();
        assert_eq!(phoenix.source, ChannelSource::Fengshows);
        assert_eq!(
            phoenix.page_url().unwrap(),
            "https://www.fengshows.com/live/7c96b084-60e1-40a9-89c5-682b994fb680"
        );
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn duplicate_pid_is_rejected() { // 定义函数 duplicate_pid_is_rejected
        let json = r#"[
            {"channelName":"A","pid":"1","channelType":"yangshi"},
            {"channelName":"B","pid":"1","channelType":"weishi"}
        ]"#; // 执行语句
        assert!(matches!( // 断言校验结果
            ChannelCatalog::from_json(json), // 执行语句
            Err(CoreError::DuplicatePid(_)) // 返回错误结果
        )); // 执行语句
    } // 结束代码块
} // 结束代码块
