//! 媒体播放器与在线音乐库纯数据契约。

use std::path::{Path, PathBuf}; // 引入模块 std::path::

#[derive(Clone, Copy, Debug, PartialEq, Eq)] // 派生常用特征实现
pub enum Kind { // 定义枚举 Kind
    Audio, // 构造或分支 Audio
    Video, // 构造或分支 Video
} // 结束代码块

impl Kind { // 实现方法或特征
    pub fn label(self) -> &'static str { // 定义公开函数 label
        match self { // 模式匹配分支
            Kind::Audio => "音乐", // 匹配分支处理
            Kind::Video => "视频", // 匹配分支处理
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

/// 媒体库中的一个文件。
#[derive(Clone, Debug, PartialEq, Eq)] // 派生常用特征实现
pub struct Track { // 定义结构体 Track
    pub id: u64, // 字段/参数 id
    pub path: PathBuf, // 字段/参数 path
    pub title: String, // 字段/参数 title
    /// 所在目录，列表里作为副标题显示。
    pub folder: String, // 字段/参数 folder
    pub kind: Kind, // 字段/参数 kind
    /// 文件大小（字节），用于排序 / 说明。
    pub bytes: u64, // 字段/参数 bytes
} // 结束代码块


/// 扫描结果：每个种类单独返回，页面切换时互不影响。
#[derive(Clone, Debug, Default)] // 派生常用特征实现
pub struct Library { // 定义结构体 Library
    pub audio: Vec<Track>, // 字段/参数 audio
    pub video: Vec<Track>, // 字段/参数 video
    pub scanned_dirs: Vec<PathBuf>, // 字段/参数 scanned_dirs
} // 结束代码块

impl Library { // 实现方法或特征
    pub fn tracks(&self, kind: Kind) -> &[Track] { // 定义公开函数 tracks
        match kind { // 模式匹配分支
            Kind::Audio => &self.audio, // 匹配分支处理
            Kind::Video => &self.video, // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    pub fn position(&self, kind: Kind, id: u64) -> Option<usize> { // 定义公开函数 position
        self.tracks(kind).iter().position(|t| t.id == id) // 调用 tracks
    } // 结束代码块
} // 结束代码块


#[derive(Clone, Debug, Default, PartialEq)] // 派生常用特征实现
pub struct State { // 定义结构体 State
    pub active: bool, // 字段/参数 active
    /// 当前文件自然播放结束；UI 消费一次后会自动切下一首。
    pub ended: bool, // 字段/参数 ended
    pub paused: bool, // 字段/参数 paused
    pub path: Option<PathBuf>, // 字段/参数 path
    pub title: String, // 字段/参数 title
    /// 当前媒体的来源（本地音乐 / 本地视频 / 咪咕音乐库）。
    pub source: String, // 字段/参数 source
    /// 当前是否是网络音频（音乐库歌曲），此时 `path` 为空。
    pub online: bool, // 字段/参数 online
    pub time: f64, // 字段/参数 time
    pub duration: f64, // 字段/参数 duration
    pub volume: f64, // 字段/参数 volume
    pub muted: bool, // 字段/参数 muted
    pub error: Option<String>, // 字段/参数 error
} // 结束代码块

impl State { // 实现方法或特征
    pub fn has_media(&self) -> bool { // 定义公开函数 has_media
        self.path.is_some() || self.online // 执行语句
    } // 结束代码块

    pub fn progress(&self) -> f32 { // 定义公开函数 progress
        if self.duration > 0.0 { // 条件判断
            (self.time / self.duration).clamp(0.0, 1.0) as f32 // 执行语句
        } else { // 否则分支
            0.0 // 执行语句
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

pub fn format_time(secs: f64) -> String { // 定义公开函数 format_time
    if !secs.is_finite() || secs < 0.0 { // 条件判断
        return "--:--".to_string(); // 返回结果
    } // 结束代码块
    let total = secs.round() as u64; // 绑定变量 total
    let h = total / 3600; // 绑定变量 h
    let m = (total % 3600) / 60; // 绑定变量 m
    let s = total % 60; // 绑定变量 s
    if h > 0 { // 条件判断
        format!("{h}:{m:02}:{s:02}") // 格式化字符串
    } else { // 否则分支
        format!("{m}:{s:02}") // 格式化字符串
    } // 结束代码块
} // 结束代码块

/// mpv 进程与 IPC 客户端。

pub fn short_name(path: &Path) -> String { // 定义公开函数 short_name
    path.file_name() // 执行语句
        .map(|s| s.to_string_lossy().to_string()) // 映射转换值
        .unwrap_or_else(|| path.display().to_string()) // 调用方法 unwrap_or_else
} // 结束代码块

pub fn dirs_label(dirs: &[PathBuf]) -> String { // 定义公开函数 dirs_label
    match dirs.len() { // 模式匹配分支
        0 => "尚未添加媒体文件夹".to_string(), // 匹配分支处理
        1 => dirs[0].display().to_string(), // 匹配分支处理
        n => format!("{} 个文件夹 · {} …", n, dirs[0].display()), // 匹配分支处理
    } // 结束代码块
} // 结束代码块


/// 咪咕音乐官方乐库页面（仅作为「在浏览器打开」的说明入口）。
pub const MUSIC_LIBRARY_URL: &str = "https://music.migu.cn/v5/#/musicLibrary"; // 定义常量 MUSIC_LIBRARY_URL
/// 音乐来源名称（显示在当前歌曲下方）。
pub const MUSIC_LIBRARY_SOURCE: &str = "音乐馆"; // 定义常量 MUSIC_LIBRARY_SOURCE
/// 音乐来源站点名。
pub const MUSIC_LIBRARY_SITE: &str = "咪咕音乐"; // 定义常量 MUSIC_LIBRARY_SITE
/// 综合推荐：聚合三个渠道的热门 / 新歌列表。
pub const ALL_RECOMMEND_TAG: &str = "__all_recommend__"; // 定义常量 ALL_RECOMMEND_TAG
/// 综合新歌：聚合三个渠道的新歌列表。
pub const ALL_NEW_TAG: &str = "__all_new__"; // 定义常量 ALL_NEW_TAG
/// 「新歌速递」伪分类 ID。
pub const NEW_SONGS_TAG: &str = "__new_songs__"; // 定义常量 NEW_SONGS_TAG
/// 米兔音乐分类。
pub const METO_HOT_TAG: &str = "meto_hot"; // 定义常量 METO_HOT_TAG
pub const METO_NEW_TAG: &str = "meto_new"; // 定义常量 METO_NEW_TAG
pub const METO_RAND_TAG: &str = "meto_rand"; // 定义常量 METO_RAND_TAG
/// 歌曲宝分类。
pub const GEQUBAO_HOT_TAG: &str = "gequbao_hot"; // 定义常量 GEQUBAO_HOT_TAG
pub const GEQUBAO_NEW_TAG: &str = "gequbao_new"; // 定义常量 GEQUBAO_NEW_TAG


/// 一个在线音乐来源。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] // 派生常用特征实现
pub enum Provider { // 定义枚举 Provider
    Migu, // 构造或分支 Migu
    Meto, // 构造或分支 Meto
    Gequbao, // 构造或分支 Gequbao
} // 结束代码块

/// 聚合渠道的加载顺序（界面不按来源分栏）。
pub const PROVIDERS: [Provider; 3] = [Provider::Migu, Provider::Meto, Provider::Gequbao]; // 定义常量 PROVIDERS

impl Provider { // 实现方法或特征
    /// 来源显示名（用于内部日志与封面 Referer 选择）。
    pub fn label(self) -> &'static str { // 定义公开函数 label
        match self { // 模式匹配分支
            Provider::Migu => "咪咕音乐", // 匹配分支处理
            Provider::Meto => "米兔音乐", // 匹配分支处理
            Provider::Gequbao => "歌曲宝", // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    /// 当前歌曲下方统一显示的「音乐来源」文案。
    pub fn source_label(self) -> &'static str { // 定义公开函数 source_label
        MUSIC_LIBRARY_SOURCE // 执行语句
    } // 结束代码块

    /// 来源站点首页。
    pub fn site_url(self) -> &'static str { // 定义公开函数 site_url
        match self { // 模式匹配分支
            Provider::Migu => MUSIC_LIBRARY_URL, // 匹配分支处理
            Provider::Meto => "https://www.qqmp3.vip/", // 匹配分支处理
            Provider::Gequbao => "https://www.gequbao.com/", // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    /// 下载封面时携带的 Referer（部分图床有防盗链）。
    pub fn cover_referer(self) -> &'static str { // 定义公开函数 cover_referer
        match self { // 模式匹配分支
            Provider::Migu => "https://music.migu.cn/", // 匹配分支处理
            Provider::Meto => "https://www.qqmp3.vip/", // 匹配分支处理
            Provider::Gequbao => "https://www.gequbao.com/", // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    /// 来源说明。
    pub fn note(self) -> &'static str { // 定义公开函数 note
        match self { // 模式匹配分支
            Provider::Migu => "咪咕官方 H5 乐库 · 只显示可免费完整收听的分类歌曲", // 匹配分支处理
            Provider::Meto => "第三方免费接口 · 免登录 · 提供热门 / 新歌 / 随机列表", // 匹配分支处理
            Provider::Gequbao => "第三方免费接口 · 免登录 · 每日免费播放额度有限", // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    pub fn default_tag(self) -> &'static str { // 定义公开函数 default_tag
        match self { // 模式匹配分支
            Provider::Migu => NEW_SONGS_TAG, // 匹配分支处理
            Provider::Meto => METO_HOT_TAG, // 匹配分支处理
            Provider::Gequbao => GEQUBAO_HOT_TAG, // 匹配分支处理
        } // 结束代码块
    } // 结束代码块
} // 结束代码块


/// 一个分类标签。
#[derive(Clone, Debug, PartialEq, Eq)] // 派生常用特征实现
pub struct Tag { // 定义结构体 Tag
    pub name: String, // 字段/参数 name
    pub id: String, // 字段/参数 id
} // 结束代码块

/// 一组分类（热门 / 风格 / 语种 / 场景 / 主题 / 心情）。
#[derive(Clone, Debug, PartialEq, Eq)] // 派生常用特征实现
pub struct TagGroup { // 定义结构体 TagGroup
    pub name: String, // 字段/参数 name
    pub tags: Vec<Tag>, // 字段/参数 tags
} // 结束代码块

/// 音乐库中的一首歌曲。
#[derive(Clone, Debug, PartialEq, Eq)] // 派生常用特征实现
pub struct Song { // 定义结构体 Song
    /// 歌曲所属来源。
    pub provider: Provider, // 字段/参数 provider
    /// 播放接口使用的 contentId。
    pub id: String, // 字段/参数 id
    pub song_id: String, // 字段/参数 song_id
    pub copyright_id: String, // 字段/参数 copyright_id
    pub title: String, // 字段/参数 title
    pub artist: String, // 字段/参数 artist
    pub album: String, // 字段/参数 album
    /// 时长（秒），0 表示未知。
    pub duration: u64, // 字段/参数 duration
    /// 封面图地址，空字符串表示暂无封面。
    pub cover: String, // 字段/参数 cover
    /// 第三方来源的详情页地址（咪咕为空）。
    pub page: String, // 字段/参数 page
} // 结束代码块

impl Song { // 实现方法或特征
    /// 播放器标题：歌曲名 + 歌手。
    pub fn display_title(&self) -> String { // 定义公开函数 display_title
        if self.artist.is_empty() { // 条件判断
            self.title.clone() // 执行语句
        } else { // 否则分支
            format!("{} · {}", self.title, self.artist) // 格式化字符串
        } // 结束代码块
    } // 结束代码块

    pub fn duration_text(&self) -> String { // 定义公开函数 duration_text
        if self.duration == 0 { // 条件判断
            "--:--".to_string() // 执行语句
        } else { // 否则分支
            format_time(self.duration as f64) // 调用 format_time
        } // 结束代码块
    } // 结束代码块

    pub fn source_text(&self) -> &'static str { // 定义公开函数 source_text
        self.provider.source_label() // 执行语句
    } // 结束代码块

    pub fn same_as(&self, other: &Song) -> bool { // 定义公开函数 same_as
        self.provider == other.provider && self.id == other.id // 执行语句
    } // 结束代码块
} // 结束代码块

/// 歌曲列表的显示方式。
#[derive(Clone, Copy, Debug, PartialEq, Eq)] // 派生常用特征实现
pub enum ViewMode { // 定义枚举 ViewMode
    Cards, // 构造或分支 Cards
    List, // 构造或分支 List
} // 结束代码块

impl Default for ViewMode { // 实现方法或特征
    fn default() -> Self { // 定义函数 default
        Self::Cards // 执行语句
    } // 结束代码块
} // 结束代码块

/// 一个分类的加载结果。
#[derive(Clone, Debug, Default)] // 派生常用特征实现
pub struct CategorySongs { // 定义结构体 CategorySongs
    pub songs: Vec<Song>, // 字段/参数 songs
    /// 过滤前的候选歌曲数。
    pub candidates: usize, // 字段/参数 candidates
    /// 实际检查过的歌单数。
    pub playlists: usize, // 字段/参数 playlists
} // 结束代码块


/// 「全渠道搜歌」面板的只读视图。
#[derive(Clone, Copy, Debug)] // 派生常用特征实现
pub struct SearchView<'a> { // 定义结构体 SearchView
    pub open: bool, // 字段/参数 open
    pub keyword: &'a str, // 字段/参数 keyword
    pub origin_title: &'a str, // 字段/参数 origin_title
    pub results: &'a [Song], // 字段/参数 results
    pub loading: bool, // 字段/参数 loading
    pub error: Option<&'a str>, // 字段/参数 error
} // 结束代码块

/// 音乐库页面的只读视图（零拷贝借用）。
#[derive(Clone, Copy, Debug)] // 派生常用特征实现
pub struct MusicLibraryView<'a> { // 定义结构体 MusicLibraryView
    pub view: ViewMode, // 字段/参数 view
    pub groups: &'a [TagGroup], // 字段/参数 groups
    pub group: usize, // 字段/参数 group
    pub tag: &'a str, // 字段/参数 tag
    pub songs: &'a [Song], // 字段/参数 songs
    pub current: Option<&'a Song>, // 字段/参数 current
    pub loading_categories: bool, // 字段/参数 loading_categories
    pub loading_songs: bool, // 字段/参数 loading_songs
    pub refining: bool, // 字段/参数 refining
    pub error: Option<&'a str>, // 字段/参数 error
    pub info: &'a str, // 字段/参数 info
    pub play_error: Option<&'a str>, // 字段/参数 play_error
    pub search: SearchView<'a>, // 字段/参数 search
} // 结束代码块

impl<'a> MusicLibraryView<'a> { // 实现方法或特征
    pub fn active_tag_name(&self) -> &str { // 定义公开函数 active_tag_name
        self.groups // 执行语句
            .iter() // 调用方法 iter
            .flat_map(|g| g.tags.iter()) // 调用方法 flat_map
            .find(|t| t.id == self.tag) // 调用方法 find
            .map(|t| t.name.as_str()) // 映射转换值
            .unwrap_or("推荐") // 调用方法 unwrap_or
    } // 结束代码块
} // 结束代码块
