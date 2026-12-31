//! 媒体播放器与在线音乐库纯数据契约。

use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Audio,
    Video,
}

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Kind::Audio => "音乐",
            Kind::Video => "视频",
        }
    }
}

/// 媒体库中的一个文件。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Track {
    pub id: u64,
    pub path: PathBuf,
    pub title: String,
    /// 所在目录，列表里作为副标题显示。
    pub folder: String,
    pub kind: Kind,
    /// 文件大小（字节），用于排序 / 说明。
    pub bytes: u64,
}


/// 扫描结果：每个种类单独返回，页面切换时互不影响。
#[derive(Clone, Debug, Default)]
pub struct Library {
    pub audio: Vec<Track>,
    pub video: Vec<Track>,
    pub scanned_dirs: Vec<PathBuf>,
}

impl Library {
    pub fn tracks(&self, kind: Kind) -> &[Track] {
        match kind {
            Kind::Audio => &self.audio,
            Kind::Video => &self.video,
        }
    }

    pub fn position(&self, kind: Kind, id: u64) -> Option<usize> {
        self.tracks(kind).iter().position(|t| t.id == id)
    }
}


#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
    pub active: bool,
    /// 当前文件自然播放结束；UI 消费一次后会自动切下一首。
    pub ended: bool,
    pub paused: bool,
    pub path: Option<PathBuf>,
    pub title: String,
    /// 当前媒体的来源（本地音乐 / 本地视频 / 咪咕音乐库）。
    pub source: String,
    /// 当前是否是网络音频（音乐库歌曲），此时 `path` 为空。
    pub online: bool,
    pub time: f64,
    pub duration: f64,
    pub volume: f64,
    pub muted: bool,
    pub error: Option<String>,
}

impl State {
    pub fn has_media(&self) -> bool {
        self.path.is_some() || self.online
    }

    pub fn progress(&self) -> f32 {
        if self.duration > 0.0 {
            (self.time / self.duration).clamp(0.0, 1.0) as f32
        } else {
            0.0
        }
    }
}

pub fn format_time(secs: f64) -> String {
    if !secs.is_finite() || secs < 0.0 {
        return "--:--".to_string();
    }
    let total = secs.round() as u64;
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let s = total % 60;
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

/// mpv 进程与 IPC 客户端。

pub fn short_name(path: &Path) -> String {
    path.file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| path.display().to_string())
}

pub fn dirs_label(dirs: &[PathBuf]) -> String {
    match dirs.len() {
        0 => "尚未添加媒体文件夹".to_string(),
        1 => dirs[0].display().to_string(),
        n => format!("{} 个文件夹 · {} …", n, dirs[0].display()),
    }
}


/// 咪咕音乐官方乐库页面（仅作为「在浏览器打开」的说明入口）。
pub const MUSIC_LIBRARY_URL: &str = "https://music.migu.cn/v5/#/musicLibrary";
/// 音乐来源名称（显示在当前歌曲下方）。
pub const MUSIC_LIBRARY_SOURCE: &str = "音乐馆";
/// 音乐来源站点名。
pub const MUSIC_LIBRARY_SITE: &str = "咪咕音乐";
/// 综合推荐：聚合三个渠道的热门 / 新歌列表。
pub const ALL_RECOMMEND_TAG: &str = "__all_recommend__";
/// 综合新歌：聚合三个渠道的新歌列表。
pub const ALL_NEW_TAG: &str = "__all_new__";
/// 「新歌速递」伪分类 ID。
pub const NEW_SONGS_TAG: &str = "__new_songs__";
/// 米兔音乐分类。
pub const METO_HOT_TAG: &str = "meto_hot";
pub const METO_NEW_TAG: &str = "meto_new";
pub const METO_RAND_TAG: &str = "meto_rand";
/// 歌曲宝分类。
pub const GEQUBAO_HOT_TAG: &str = "gequbao_hot";
pub const GEQUBAO_NEW_TAG: &str = "gequbao_new";


/// 一个在线音乐来源。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Provider {
    Migu,
    Meto,
    Gequbao,
}

/// 聚合渠道的加载顺序（界面不按来源分栏）。
pub const PROVIDERS: [Provider; 3] = [Provider::Migu, Provider::Meto, Provider::Gequbao];

impl Provider {
    /// 来源显示名（用于内部日志与封面 Referer 选择）。
    pub fn label(self) -> &'static str {
        match self {
            Provider::Migu => "咪咕音乐",
            Provider::Meto => "米兔音乐",
            Provider::Gequbao => "歌曲宝",
        }
    }

    /// 当前歌曲下方统一显示的「音乐来源」文案。
    pub fn source_label(self) -> &'static str {
        MUSIC_LIBRARY_SOURCE
    }

    /// 来源站点首页。
    pub fn site_url(self) -> &'static str {
        match self {
            Provider::Migu => MUSIC_LIBRARY_URL,
            Provider::Meto => "https://www.qqmp3.vip/",
            Provider::Gequbao => "https://www.gequbao.com/",
        }
    }

    /// 下载封面时携带的 Referer（部分图床有防盗链）。
    pub fn cover_referer(self) -> &'static str {
        match self {
            Provider::Migu => "https://music.migu.cn/",
            Provider::Meto => "https://www.qqmp3.vip/",
            Provider::Gequbao => "https://www.gequbao.com/",
        }
    }

    /// 来源说明。
    pub fn note(self) -> &'static str {
        match self {
            Provider::Migu => "咪咕官方 H5 乐库 · 只显示可免费完整收听的分类歌曲",
            Provider::Meto => "第三方免费接口 · 免登录 · 提供热门 / 新歌 / 随机列表",
            Provider::Gequbao => "第三方免费接口 · 免登录 · 每日免费播放额度有限",
        }
    }

    pub fn default_tag(self) -> &'static str {
        match self {
            Provider::Migu => NEW_SONGS_TAG,
            Provider::Meto => METO_HOT_TAG,
            Provider::Gequbao => GEQUBAO_HOT_TAG,
        }
    }
}


/// 一个分类标签。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tag {
    pub name: String,
    pub id: String,
}

/// 一组分类（热门 / 风格 / 语种 / 场景 / 主题 / 心情）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TagGroup {
    pub name: String,
    pub tags: Vec<Tag>,
}

/// 音乐库中的一首歌曲。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Song {
    /// 歌曲所属来源。
    pub provider: Provider,
    /// 播放接口使用的 contentId。
    pub id: String,
    pub song_id: String,
    pub copyright_id: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    /// 时长（秒），0 表示未知。
    pub duration: u64,
    /// 封面图地址，空字符串表示暂无封面。
    pub cover: String,
    /// 第三方来源的详情页地址（咪咕为空）。
    pub page: String,
}

impl Song {
    /// 播放器标题：歌曲名 + 歌手。
    pub fn display_title(&self) -> String {
        if self.artist.is_empty() {
            self.title.clone()
        } else {
            format!("{} · {}", self.title, self.artist)
        }
    }

    pub fn duration_text(&self) -> String {
        if self.duration == 0 {
            "--:--".to_string()
        } else {
            format_time(self.duration as f64)
        }
    }

    pub fn source_text(&self) -> &'static str {
        self.provider.source_label()
    }

    pub fn same_as(&self, other: &Song) -> bool {
        self.provider == other.provider && self.id == other.id
    }
}

/// 歌曲列表的显示方式。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewMode {
    Cards,
    List,
}

impl Default for ViewMode {
    fn default() -> Self {
        Self::Cards
    }
}

/// 一个分类的加载结果。
#[derive(Clone, Debug, Default)]
pub struct CategorySongs {
    pub songs: Vec<Song>,
    /// 过滤前的候选歌曲数。
    pub candidates: usize,
    /// 实际检查过的歌单数。
    pub playlists: usize,
}


/// 「全渠道搜歌」面板的只读视图。
#[derive(Clone, Copy, Debug)]
pub struct SearchView<'a> {
    pub open: bool,
    pub keyword: &'a str,
    pub origin_title: &'a str,
    pub results: &'a [Song],
    pub loading: bool,
    pub error: Option<&'a str>,
}

/// 音乐库页面的只读视图（零拷贝借用）。
#[derive(Clone, Copy, Debug)]
pub struct MusicLibraryView<'a> {
    pub view: ViewMode,
    pub groups: &'a [TagGroup],
    pub group: usize,
    pub tag: &'a str,
    pub songs: &'a [Song],
    pub current: Option<&'a Song>,
    pub loading_categories: bool,
    pub loading_songs: bool,
    pub refining: bool,
    pub error: Option<&'a str>,
    pub info: &'a str,
    pub play_error: Option<&'a str>,
    pub search: SearchView<'a>,
}

impl<'a> MusicLibraryView<'a> {
    pub fn active_tag_name(&self) -> &str {
        self.groups
            .iter()
            .flat_map(|g| g.tags.iter())
            .find(|t| t.id == self.tag)
            .map(|t| t.name.as_str())
            .unwrap_or("推荐")
    }
}
