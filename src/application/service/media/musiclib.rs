//! 音乐库：聚合可免费、免登录收听的在线音乐来源。
//!
//! 当前接入三个免费渠道：咪咕音乐、米兔音乐（`qqmp3.vip`）、歌曲宝
//! （`gequbao.com`）。所有渠道的歌曲合并成同一个音乐馆列表，界面不按来源
//! 分栏；每首歌都可以用「全渠道搜歌」按歌名 / 歌手跨渠道查找其它可播放版本。
//!
//! 页面不内嵌网页，所有歌曲都由音乐库自己的 mpv 实例播放；与本地「音乐播放器」
//! 的状态、控制、曲目队列完全隔离。

use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::sync::OnceLock;
use std::time::Duration;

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

const API_BASE: &str = "https://app.c.nf.migu.cn";
const NEW_SONGS_COLUMN: &str = "75579758";
const MAX_SONGS: usize = 200;
const PLAYLISTS_PER_TAG: usize = 4;
const PLAY_COUNT_PER_PLAYLIST: &str = "50";
const DECRYPT_KEY: &[u8] = b"Jk8qzuePiJ1qE3mDYhLQ3T73DtDoAhLP";

const QQMP3_BASE: &str = "https://www.qqmp3.vip";
const GEQUBAO_BASE: &str = "https://www.gequbao.com";

const HEADERS: &[(&str, &str)] = &[
    (
        "User-Agent",
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 \
         (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36",
    ),
    ("Referer", "https://music.migu.cn/v5/"),
    ("Origin", "https://music.migu.cn"),
    ("channel", "014002G"),
    ("subchannel", "014002G"),
    ("platform", "H5"),
    ("appId", "music"),
    ("version", "6.8.8"),
    ("deviceId", "wallpaper-rs"),
    ("ua", "Android_migu"),
    ("IMEI", "h5page"),
    ("IMSI", "h5page"),
    ("birth", "h5page"),
    ("signature", "1"),
    ("h5EncVer", "V1"),
    ("content-type", "application/json;charset=UTF-8"),
];

const THIRD_PARTY_HEADERS: &[(&str, &str)] = &[
    (
        "User-Agent",
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 \
         (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36",
    ),
    ("Accept", "application/json,text/plain,*/*"),
    ("Accept-Language", "zh-CN,zh;q=0.9,en;q=0.8"),
];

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
            crate::application::service::media::format_time(self.duration as f64)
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

/// 音乐库异步事件。
pub enum Event {
    CategoriesLoaded,
    SongsLoaded,
    SearchLoaded { count: usize },
    SearchFailed { error: String },
    PlayReady { song: Song, url: String },
    PlayFailed { song: Song, error: String },
}

/// 「全渠道搜歌」面板状态。
pub struct SearchState {
    pub open: bool,
    /// 当前搜索框内容（同时用于页首搜索框）。
    pub keyword: String,
    /// 触发搜索时的歌曲名（用于面板标题）；为空表示手动关键词搜索。
    pub origin_title: String,
    pub results: Vec<Song>,
    pub loading: bool,
    pub error: Option<String>,
    seq: u64,
    rx: Option<Receiver<(u64, Result<Vec<Song>, String>)>>,
}

impl Default for SearchState {
    fn default() -> Self {
        Self {
            open: false,
            keyword: String::new(),
            origin_title: String::new(),
            results: Vec::new(),
            loading: false,
            error: None,
            seq: 0,
            rx: None,
        }
    }
}

/// 音乐库页面状态。网络请求全部在后台线程完成，UI 线程只消费结果。
pub struct MusicLibrary {
    pub view: ViewMode,
    pub groups: Vec<TagGroup>,
    pub group: usize,
    pub tag: String,
    pub songs: Vec<Song>,
    /// 当前播放队列（点击播放时当前分类的歌曲快照）。
    pub queue: Vec<Song>,
    pub current: Option<Song>,
    pub loading_categories: bool,
    pub loading_songs: bool,
    /// 首屏歌曲已经可见，仍在后台聚合其余渠道或补全歌曲宝详情。
    pub refining: bool,
    /// 分类加载错误（显示在分类区域）。
    pub error: Option<String>,
    /// 最近一次加载说明（候选数 / 免费数）。
    pub info: String,
    /// 播放地址解析错误（显示在正在播放卡片）。
    pub play_error: Option<String>,
    pub pending_play: Option<Song>,
    /// 全渠道搜歌面板。
    pub search: SearchState,
    cache: HashMap<String, CategorySongs>,
    categories_attempted: bool,
    songs_attempted_tag: Option<String>,
    categories_rx: Option<Receiver<Result<Vec<TagGroup>, String>>>,
    songs_rx: Option<Receiver<Result<(String, CategorySongs), String>>>,
    play_rx: Option<Receiver<Result<(Song, String), (Song, String)>>>,
    last_loaded: Option<CategorySongs>,
}

impl Default for MusicLibrary {
    fn default() -> Self {
        Self::new()
    }
}

impl MusicLibrary {
    pub fn new() -> Self {
        Self {
            view: ViewMode::Cards,
            groups: synthetic_groups(),
            group: 0,
            tag: ALL_RECOMMEND_TAG.to_string(),
            songs: Vec::new(),
            queue: Vec::new(),
            current: None,
            loading_categories: false,
            loading_songs: false,
            refining: false,
            error: None,
            info: String::new(),
            play_error: None,
            pending_play: None,
            search: SearchState::default(),
            cache: HashMap::new(),
            categories_attempted: false,
            songs_attempted_tag: None,
            categories_rx: None,
            songs_rx: None,
            play_rx: None,
            last_loaded: None,
        }
    }

    /// 首次进入页面时自动加载分类和默认歌曲。
    pub fn ensure_loaded(&mut self) {
        if !self.categories_attempted && !self.loading_categories && self.categories_rx.is_none() {
            self.start_categories();
        }
        if self.songs.is_empty()
            && !self.loading_songs
            && self.songs_rx.is_none()
            && self.songs_attempted_tag.as_ref() != Some(&self.tag)
        {
            self.start_songs();
        }
    }

    /// 当前分类名（用于列表标题）。
    pub fn active_tag_name(&self) -> String {
        let fixed = match self.tag.as_str() {
            ALL_RECOMMEND_TAG => Some("推荐"),
            ALL_NEW_TAG => Some("新歌"),
            NEW_SONGS_TAG => Some("新歌速递"),
            _ => None,
        };
        if let Some(name) = fixed {
            return name.to_string();
        }
        self.groups
            .iter()
            .flat_map(|g| g.tags.iter())
            .find(|t| t.id == self.tag)
            .map(|t| t.name.clone())
            .unwrap_or_else(|| "分类歌曲".to_string())
    }

    pub fn select_group(&mut self, index: usize) {
        let Some(group) = self.groups.get(index) else {
            return;
        };
        let Some(tag) = group.tags.first() else {
            return;
        };
        if self.group == index && self.tag == tag.id {
            return;
        }
        self.group = index;
        self.tag = tag.id.clone();
        self.start_songs();
    }

    pub fn select_tag(&mut self, tag_id: &str) {
        if self.tag == tag_id && !self.songs.is_empty() {
            return;
        }
        self.tag = tag_id.to_string();
        if let Some(index) = self
            .groups
            .iter()
            .position(|g| g.tags.iter().any(|t| t.id == tag_id))
        {
            self.group = index;
        }
        self.start_songs();
    }

    /// 强制刷新当前分类（忽略缓存）。
    pub fn refresh(&mut self) {
        self.cache.clear();
        self.categories_attempted = false;
        if !self.loading_categories && self.categories_rx.is_none() {
            self.start_categories();
        }
        self.songs_attempted_tag = None;
        self.start_songs();
    }

    pub fn song_at(&self, index: usize) -> Option<Song> {
        self.songs.get(index).cloned()
    }

    /// 请求解析并播放某首歌曲。
    pub fn start_play(&mut self, song: Song) {
        self.queue = if self.songs.iter().any(|item| item.same_as(&song)) {
            self.songs.clone()
        } else {
            vec![song.clone()]
        };
        self.pending_play = Some(song.clone());
        self.play_error = None;
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let result = resolve_play_url(&song)
                .map(|url| (song.clone(), url))
                .map_err(|error| (song.clone(), error));
            let _ = tx.send(result);
        });
        self.play_rx = Some(rx);
    }

    /// 播放「全渠道搜歌」结果中的一首；队列就是当前搜索结果。
    pub fn start_search_play(&mut self, index: usize) -> Option<Song> {
        let song = self.search.results.get(index).cloned()?;
        self.queue = self.search.results.clone();
        self.pending_play = Some(song.clone());
        self.play_error = None;
        let (tx, rx) = mpsc::channel();
        let target = song.clone();
        std::thread::spawn(move || {
            let result = resolve_play_url(&target)
                .map(|url| (target.clone(), url))
                .map_err(|error| (target.clone(), error));
            let _ = tx.send(result);
        });
        self.play_rx = Some(rx);
        Some(song)
    }

    /// 手动关键词搜索（页首搜索框）。
    pub fn search_keyword(&mut self, keyword: &str) {
        self.search.keyword = keyword.trim().to_string();
        self.search.origin_title.clear();
        self.start_search();
    }

    /// 单曲「全渠道搜歌」：用歌名 + 歌手作为搜索词。
    pub fn search_song(&mut self, song: &Song) {
        let keyword = if song.artist.is_empty() {
            song.title.clone()
        } else {
            format!("{} {}", song.title, song.artist)
        };
        self.search.keyword = keyword;
        self.search.origin_title = song.title.clone();
        self.start_search();
    }

    pub fn close_search(&mut self) {
        self.search.open = false;
        self.search.loading = false;
        self.search.error = None;
        self.search.rx = None;
        self.search.seq = self.search.seq.wrapping_add(1);
    }

    fn start_search(&mut self) {
        let keyword = self.search.keyword.trim().to_string();
        if keyword.is_empty() {
            return;
        }
        self.search.open = true;
        self.search.loading = true;
        self.search.error = None;
        self.search.results.clear();
        self.search.seq = self.search.seq.wrapping_add(1);
        let seq = self.search.seq;
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send((seq, search_all_sources(&keyword)));
        });
        self.search.rx = Some(rx);
    }

    /// 播放器真正开始播放后调用，记录当前歌曲并固定队列。
    pub fn mark_playing(&mut self, song: Song) {
        self.current = Some(song);
        self.pending_play = None;
        self.play_error = None;
    }

    /// 停止 / 切回本地播放时清空在线播放状态。
    pub fn clear_playback(&mut self) {
        self.current = None;
        self.pending_play = None;
        self.play_error = None;
        self.play_rx = None;
    }

    /// 上一首 / 下一首的目标。
    pub fn step_target(&self, step: isize, repeat: bool) -> Option<Song> {
        let current = self.current.as_ref()?;
        let index = self.queue.iter().position(|s| s.same_as(current));
        let target =
            crate::application::service::media::next_index(self.queue.len(), index, step, repeat)?;
        self.queue.get(target).cloned()
    }

    /// 每帧轮询后台线程。
    pub fn poll(&mut self) -> Vec<Event> {
        let mut events = Vec::new();

        if let Some(rx) = self.categories_rx.take() {
            match rx.try_recv() {
                Ok(Ok(mut groups)) => {
                    self.loading_categories = false;
                    groups.retain(|g| !g.tags.is_empty());
                    let mut merged = synthetic_groups();
                    merged.extend(groups);
                    self.groups = merged;
                    self.error = None;
                    if self.group >= self.groups.len() {
                        self.group = 0;
                    }
                    events.push(Event::CategoriesLoaded);
                }
                Ok(Err(error)) => {
                    self.loading_categories = false;
                    self.error = Some(error);
                }
                Err(TryRecvError::Empty) => self.categories_rx = Some(rx),
                Err(TryRecvError::Disconnected) => {
                    self.loading_categories = false;
                    self.error = Some("音乐库分类加载线程已退出".to_string());
                }
            }
        }

        if let Some(rx) = self.songs_rx.take() {
            let mut keep = true;
            match rx.try_recv() {
                Ok(Ok((tag, data))) => {
                    if tag == self.tag {
                        self.loading_songs = false;
                        self.songs = data.songs.clone();
                        self.info = category_info(&tag, &data);
                        self.error = None;
                        self.last_loaded = Some(data);
                    }
                }
                Ok(Err(error)) => {
                    keep = false;
                    self.loading_songs = false;
                    self.refining = false;
                    self.error = Some(error);
                }
                Err(TryRecvError::Empty) => {}
                Err(TryRecvError::Disconnected) => {
                    keep = false;
                    self.loading_songs = false;
                    self.refining = false;
                    if self.songs_attempted_tag.as_deref() == Some(self.tag.as_str()) {
                        if let Some(data) = self.last_loaded.take() {
                            self.cache.insert(self.tag.clone(), data);
                        } else if self.songs.is_empty() {
                            self.error = Some("音乐库歌曲加载线程已退出".to_string());
                        }
                        events.push(Event::SongsLoaded);
                    }
                }
            }
            if keep {
                self.songs_rx = Some(rx);
            }
        }

        if let Some(rx) = self.search.rx.take() {
            match rx.try_recv() {
                Ok((seq, Ok(results))) => {
                    if seq == self.search.seq {
                        self.search.results = results;
                        self.search.loading = false;
                        self.search.error = None;
                        events.push(Event::SearchLoaded {
                            count: self.search.results.len(),
                        });
                    }
                }
                Ok((seq, Err(error))) => {
                    if seq == self.search.seq {
                        self.search.loading = false;
                        self.search.error = Some(error.clone());
                        events.push(Event::SearchFailed { error });
                    }
                }
                Err(TryRecvError::Empty) => self.search.rx = Some(rx),
                Err(TryRecvError::Disconnected) => {
                    self.search.loading = false;
                    self.search.error = Some("搜歌线程已退出".to_string());
                }
            }
        }

        if let Some(rx) = self.play_rx.take() {
            match rx.try_recv() {
                Ok(Ok((song, url))) => {
                    self.pending_play = None;
                    events.push(Event::PlayReady { song, url });
                }
                Ok(Err((song, error))) => {
                    self.pending_play = None;
                    self.play_error = Some(error.clone());
                    events.push(Event::PlayFailed { song, error });
                }
                Err(TryRecvError::Empty) => self.play_rx = Some(rx),
                Err(TryRecvError::Disconnected) => {
                    self.pending_play = None;
                    self.play_error = Some("播放地址解析线程已退出".to_string());
                }
            }
        }

        events
    }

    fn start_categories(&mut self) {
        self.categories_attempted = true;
        self.loading_categories = true;
        self.error = None;
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(fetch_categories());
        });
        self.categories_rx = Some(rx);
    }

    fn start_songs(&mut self) {
        self.error = None;
        let tag = self.tag.clone();
        self.songs_attempted_tag = Some(tag.clone());
        if let Some(cached) = self.cache.get(&tag).cloned() {
            self.songs = cached.songs.clone();
            self.info = category_info(&tag, &cached);
            self.loading_songs = false;
            self.refining = false;
            self.songs_rx = None;
            return;
        }
        self.loading_songs = true;
        self.refining = true;
        self.last_loaded = None;
        self.songs.clear();
        let (tx, rx) = mpsc::channel();
        let worker_tag = tag.clone();
        std::thread::spawn(move || match worker_tag.as_str() {
            ALL_RECOMMEND_TAG => stream_all_sources(&worker_tag, TagFlavor::Recommend, &tx),
            ALL_NEW_TAG => stream_all_sources(&worker_tag, TagFlavor::New, &tx),
            _ => {
                let result =
                    fetch_migu_category_songs(&worker_tag).map(|data| (worker_tag.clone(), data));
                let _ = tx.send(result);
            }
        });
        self.songs_rx = Some(rx);
    }
}

/// 综合分类：所有渠道合并后的推荐 / 新歌。
fn synthetic_groups() -> Vec<TagGroup> {
    vec![TagGroup {
        name: "综合".to_string(),
        tags: vec![
            Tag {
                name: "推荐".to_string(),
                id: ALL_RECOMMEND_TAG.to_string(),
            },
            Tag {
                name: "新歌".to_string(),
                id: ALL_NEW_TAG.to_string(),
            },
        ],
    }]
}

fn category_info(tag: &str, data: &CategorySongs) -> String {
    if tag == ALL_RECOMMEND_TAG || tag == ALL_NEW_TAG {
        format!(
            "已聚合所有渠道的 {} 首候选歌曲，保留 {} 首可免费完整收听",
            data.candidates,
            data.songs.len()
        )
    } else {
        format!(
            "已检查 {} 首候选歌曲，保留 {} 首可免费完整收听",
            data.candidates,
            data.songs.len()
        )
    }
}

fn fetch_categories() -> Result<Vec<TagGroup>, String> {
    let value = api_get_json("/pc/v1.0/template/musiclistplaza-taglist/release", &[])?;
    let data = value
        .get("data")
        .and_then(|v| v.as_array())
        .ok_or_else(|| "音乐库分类数据为空".to_string())?;
    let mut groups = Vec::new();
    for group in data {
        let name = group
            .pointer("/header/title")
            .and_then(|v| v.as_str())
            .unwrap_or("分类")
            .to_string();
        let mut tags = Vec::new();
        if let Some(items) = group.get("content").and_then(|v| v.as_array()) {
            for item in items {
                let Some(texts) = item.get("texts").and_then(|v| v.as_array()) else {
                    continue;
                };
                let Some(tag_name) = texts.first().and_then(|v| v.as_str()) else {
                    continue;
                };
                let Some(tag_id) = texts.get(1).and_then(|v| v.as_str()) else {
                    continue;
                };
                if !tag_id.is_empty() {
                    tags.push(Tag {
                        name: tag_name.to_string(),
                        id: tag_id.to_string(),
                    });
                }
            }
        }
        if !tags.is_empty() {
            groups.push(TagGroup { name, tags });
        }
    }
    if groups.is_empty() {
        return Err("音乐库分类数据为空".to_string());
    }
    Ok(groups)
}

#[derive(Clone, Copy)]
enum TagFlavor {
    Recommend,
    New,
}

type SongsSender = Sender<Result<(String, CategorySongs), String>>;
type BatchSender = Sender<(Provider, Result<CategorySongs, String>)>;

/// 同时请求三个渠道，并把结果增量推送给 UI：每个渠道一完成就先把当前的合并
/// 列表发出去，界面不用等最慢的渠道。歌曲宝详情页较慢，先发列表页曲目、
/// 后台补全封面与时长后再发一次。任一渠道失败不影响其它渠道；全部失败才报错。
fn stream_all_sources(tag: &str, flavor: TagFlavor, tx: &SongsSender) {
    let meto_tag = match flavor {
        TagFlavor::Recommend => METO_HOT_TAG,
        TagFlavor::New => METO_NEW_TAG,
    };
    let gequbao_tag = match flavor {
        TagFlavor::Recommend => GEQUBAO_HOT_TAG,
        TagFlavor::New => GEQUBAO_NEW_TAG,
    };
    let mut batches: Vec<(Provider, CategorySongs)> = Vec::new();
    let mut errors: Vec<String> = Vec::new();
    std::thread::scope(|scope| {
        let (batch_tx, batch_rx) = mpsc::channel();
        {
            let batch_tx = batch_tx.clone();
            scope.spawn(move || {
                send_batch(
                    batch_tx,
                    Provider::Migu,
                    fetch_migu_category_songs(NEW_SONGS_TAG),
                );
            });
        }
        {
            let batch_tx = batch_tx.clone();
            scope.spawn(move || {
                send_batch(batch_tx, Provider::Meto, fetch_meto_songs(meto_tag));
            });
        }
        {
            let batch_tx = batch_tx.clone();
            scope.spawn(move || match fetch_gequbao_songs_raw(gequbao_tag) {
                Ok(raw) => {
                    let _ = batch_tx.send((Provider::Gequbao, Ok(raw.clone())));
                    let mut enriched = raw;
                    hydrate_gequbao_details(&mut enriched.songs);
                    let _ = batch_tx.send((Provider::Gequbao, Ok(enriched)));
                }
                Err(error) => {
                    let _ = batch_tx.send((Provider::Gequbao, Err(error)));
                }
            });
        }
        drop(batch_tx);
        while let Ok((provider, result)) = batch_rx.recv() {
            match result {
                Ok(data) => {
                    batches.retain(|(existing, _)| *existing != provider);
                    batches.push((provider, data));
                    let merged = merge_source_batches(&batches);
                    let _ = tx.send(Ok((tag.to_string(), merged)));
                }
                Err(error) => errors.push(format!("{}：{error}", provider.label())),
            }
        }
    });
    if batches.is_empty() {
        let message = if errors.is_empty() {
            "所有音乐渠道都没有返回歌曲".to_string()
        } else {
            errors.join("；")
        };
        let _ = tx.send(Err(message));
    }
}

fn send_batch(tx: BatchSender, provider: Provider, result: Result<CategorySongs, String>) {
    let _ = tx.send((provider, result));
}

/// 按稳定渠道顺序合并已完成渠道的歌曲：同歌名 + 同歌手的跨渠道版本只保留
/// 先到的，随后按歌名排序；候选数与已检查歌单数累加。
fn merge_source_batches(batches: &[(Provider, CategorySongs)]) -> CategorySongs {
    let candidates = batches.iter().map(|(_, data)| data.candidates).sum();
    let playlists = batches.iter().map(|(_, data)| data.playlists).sum();
    let mut songs = Vec::new();
    let mut seen = HashSet::new();
    for provider in PROVIDERS {
        if let Some((_, data)) = batches.iter().find(|(p, _)| *p == provider) {
            for song in &data.songs {
                if seen.insert(dedupe_key(song)) {
                    songs.push(song.clone());
                }
            }
        }
    }
    songs.sort_by(|a, b| a.title.cmp(&b.title));
    CategorySongs {
        songs,
        candidates,
        playlists,
    }
}

/// 跨渠道去重键：忽略大小写、空白、标点以及括号里的版本说明。
fn dedupe_key(song: &Song) -> String {
    let title = normalize_key(&strip_brackets(&song.title));
    let artist = song
        .artist
        .split(|ch| ch == '/' || ch == '&' || ch == '、' || ch == ',')
        .next()
        .map(normalize_key)
        .unwrap_or_default();
    format!("{title}|{artist}")
}

fn strip_brackets(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut depth = 0u32;
    for ch in text.chars() {
        match ch {
            '(' | '（' | '[' | '【' => depth += 1,
            ')' | '）' | ']' | '】' => depth = depth.saturating_sub(1),
            _ if depth == 0 => out.push(ch),
            _ => {}
        }
    }
    out
}

fn normalize_key(text: &str) -> String {
    text.chars()
        .filter(|ch| ch.is_alphanumeric() || is_cjk(*ch))
        .flat_map(|ch| ch.to_lowercase())
        .collect()
}

fn is_cjk(ch: char) -> bool {
    matches!(
        ch as u32,
        0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF
    )
}

fn fetch_migu_category_songs(tag: &str) -> Result<CategorySongs, String> {
    if tag == NEW_SONGS_TAG {
        let songs = fetch_new_songs()?;
        let candidates = songs.len();
        let songs = filter_free_songs(songs)?;
        return Ok(CategorySongs {
            songs,
            candidates,
            playlists: 1,
        });
    }

    let playlists = fetch_playlist_ids(tag)?;
    let mut songs = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut used = 0usize;
    for playlist_id in playlists.into_iter().take(PLAYLISTS_PER_TAG) {
        used += 1;
        for song in fetch_playlist_songs(&playlist_id)? {
            if seen.insert(song.id.clone()) {
                songs.push(song);
            }
        }
    }
    let candidates = songs.len();
    let songs = filter_free_songs(songs)?;
    Ok(CategorySongs {
        songs,
        candidates,
        playlists: used,
    })
}

fn fetch_new_songs() -> Result<Vec<Song>, String> {
    let value = api_get_json(
        "/pc/column/column-info/v1.0",
        &[("columnId", NEW_SONGS_COLUMN)],
    )?;
    let contents = value
        .pointer("/columnInfo/contents")
        .and_then(|v| v.as_array())
        .ok_or_else(|| "新歌速递数据为空".to_string())?;
    let mut songs = Vec::new();
    for item in contents {
        let Some(object) = item.get("objectInfo") else {
            continue;
        };
        if let Some(song) = song_from_column(object) {
            songs.push(song);
        }
        if songs.len() >= MAX_SONGS {
            break;
        }
    }
    if songs.is_empty() {
        return Err("新歌速递暂时没有歌曲".to_string());
    }
    Ok(songs)
}

fn fetch_playlist_ids(tag: &str) -> Result<Vec<String>, String> {
    let mut ids = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for page in 1..=2 {
        let page_text = page.to_string();
        let value = api_get_json(
            "/pc/v1.0/template/musiclistplaza-listbytag/release",
            &[
                ("tagId", tag),
                ("pageNumber", &page_text),
                ("templateVersion", "2"),
            ],
        )?;
        let Some(items) = value
            .pointer("/data/contentItemList")
            .and_then(|v| v.as_array())
        else {
            continue;
        };
        for item in items {
            let Some(cells) = item.get("itemList").and_then(|v| v.as_array()) else {
                continue;
            };
            for cell in cells {
                let id = cell
                    .pointer("/logEvent/contentId")
                    .and_then(|v| v.as_str())
                    .or_else(|| {
                        cell.get("actionUrl")
                            .and_then(|v| v.as_str())
                            .and_then(playlist_id_from_action)
                    });
                if let Some(id) = id {
                    if !id.is_empty() && seen.insert(id.to_string()) {
                        ids.push(id.to_string());
                    }
                }
            }
        }
        if ids.len() >= PLAYLISTS_PER_TAG * 2 {
            break;
        }
    }
    if ids.is_empty() {
        return Err("这个分类下暂时没有可用歌单".to_string());
    }
    Ok(ids)
}

fn playlist_id_from_action(action: &str) -> Option<&str> {
    let query = action.split_once("id=")?.1;
    query.split('&').next()
}

fn fetch_playlist_songs(playlist_id: &str) -> Result<Vec<Song>, String> {
    let value = api_get_json(
        "/MIGUM3.0/resource/playlist/song/v2.0",
        &[
            ("playlistId", playlist_id),
            ("pageNo", "1"),
            ("pageSize", PLAY_COUNT_PER_PLAYLIST),
        ],
    )?;
    let Some(list) = value.pointer("/data/songList").and_then(|v| v.as_array()) else {
        return Ok(Vec::new());
    };
    let mut songs = Vec::new();
    for item in list {
        if let Some(song) = song_from_playlist(item) {
            songs.push(song);
        }
    }
    Ok(songs)
}

// ---------------------------------------------------------------------------
// 米兔音乐（qqmp3.vip）
// ---------------------------------------------------------------------------

fn fetch_meto_songs(tag: &str) -> Result<CategorySongs, String> {
    let url = match tag {
        METO_NEW_TAG => format!("{QQMP3_BASE}/api/songs.php?type=new"),
        METO_RAND_TAG => format!("{QQMP3_BASE}/api/songs.php?type=rand"),
        _ => format!("{QQMP3_BASE}/api/songs.php"),
    };
    let value = get_json_url(&url, THIRD_PARTY_HEADERS, Some(QQMP3_BASE))?;
    let code = value.get("code").and_then(|v| v.as_i64()).unwrap_or(0);
    if code != 200 {
        let message = value
            .get("message")
            .and_then(|v| v.as_str())
            .unwrap_or("未知错误");
        return Err(format!("米兔音乐返回错误：{message}"));
    }
    let data = value
        .get("data")
        .and_then(|v| v.as_array())
        .ok_or_else(|| "米兔音乐歌曲列表为空".to_string())?;
    let mut songs = Vec::new();
    let mut seen = HashSet::new();
    for item in data {
        let Some(song) = song_from_meto(item) else {
            continue;
        };
        if seen.insert(song.id.clone()) {
            songs.push(song);
        }
        if songs.len() >= 120 {
            break;
        }
    }
    if songs.is_empty() {
        return Err("米兔音乐暂时没有可用歌曲".to_string());
    }
    let candidates = songs.len();
    Ok(CategorySongs {
        songs,
        candidates,
        playlists: 1,
    })
}

fn song_from_meto(item: &serde_json::Value) -> Option<Song> {
    let id = item.get("rid")?.as_str()?.trim().to_string();
    let title = item.get("name")?.as_str()?.trim().to_string();
    if id.is_empty() || title.is_empty() {
        return None;
    }
    let artist = item
        .get("artist")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .trim()
        .to_string();
    let cover = item
        .get("pic")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .trim()
        .to_string();
    Some(Song {
        provider: Provider::Meto,
        id,
        song_id: String::new(),
        copyright_id: String::new(),
        title,
        artist,
        album: String::new(),
        duration: 0,
        cover,
        page: String::new(),
    })
}

fn resolve_meto_url(song: &Song) -> Result<String, String> {
    let url = format!(
        "{QQMP3_BASE}/api/kw.php?rid={}&type=json&level=exhigh&lrc=true",
        song.id
    );
    let value = get_json_url(&url, THIRD_PARTY_HEADERS, Some(QQMP3_BASE))?;
    let code = value.get("code").and_then(|v| v.as_i64()).unwrap_or(0);
    if code != 200 {
        let message = value
            .get("msg")
            .and_then(|v| v.as_str())
            .unwrap_or("该歌曲暂时无法免费播放");
        return Err(format!("米兔音乐：{message}"));
    }
    let url = value
        .pointer("/data/url")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .trim();
    if url.is_empty() {
        return Err("米兔音乐没有返回可用的播放地址".to_string());
    }
    Ok(url.to_string())
}

// ---------------------------------------------------------------------------
// 歌曲宝（gequbao.com）
// ---------------------------------------------------------------------------

fn gequbao_agent() -> ureq::Agent {
    static AGENT: OnceLock<ureq::Agent> = OnceLock::new();
    AGENT
        .get_or_init(|| {
            ureq::AgentBuilder::new()
                .timeout_connect(Duration::from_secs(12))
                .timeout(Duration::from_secs(30))
                .user_agent(THIRD_PARTY_HEADERS[0].1)
                .build()
        })
        .clone()
}

/// 歌曲宝需要先访问首页取得会话 Cookie，后续搜索 / 详情 / 播放接口才稳定。
fn gequbao_warm(agent: &ureq::Agent) -> Result<(), String> {
    static WARMED: OnceLock<()> = OnceLock::new();
    if WARMED.get().is_some() {
        return Ok(());
    }
    let result = agent
        .get(GEQUBAO_BASE)
        .set("User-Agent", THIRD_PARTY_HEADERS[0].1)
        .set(
            "Accept",
            "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8",
        )
        .set("Accept-Language", "zh-CN,zh;q=0.9,en;q=0.8")
        .call()
        .map(|_| ())
        .map_err(|error| format!("连接歌曲宝失败：{error}"));
    if result.is_ok() {
        let _ = WARMED.set(());
    }
    result
}

fn gequbao_get(url: &str, referer: &str) -> Result<String, String> {
    let agent = gequbao_agent();
    gequbao_warm(&agent)?;
    let response = agent
        .get(url)
        .set("User-Agent", THIRD_PARTY_HEADERS[0].1)
        .set("Referer", referer)
        .set(
            "Accept",
            "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8",
        )
        .set("Accept-Language", "zh-CN,zh;q=0.9,en;q=0.8")
        .call()
        .map_err(|error| format!("歌曲宝请求失败：{error}"))?;
    response
        .into_string()
        .map_err(|error| format!("读取歌曲宝响应失败：{error}"))
}

#[cfg(test)]
fn fetch_gequbao_songs(tag: &str) -> Result<CategorySongs, String> {
    let mut data = fetch_gequbao_songs_raw(tag)?;
    hydrate_gequbao_details(&mut data.songs);
    Ok(data)
}

/// 只抓歌曲宝列表页、不逐个请求详情页：聚合推荐 / 新歌先用它尽快展示歌曲，
/// 封面与时长随后由详情补全批次跟进。
fn fetch_gequbao_songs_raw(tag: &str) -> Result<CategorySongs, String> {
    let path = if tag == GEQUBAO_NEW_TAG {
        "/"
    } else {
        "/hot-music"
    };
    let html = gequbao_get(&format!("{GEQUBAO_BASE}{path}"), GEQUBAO_BASE)?;
    let mut songs = parse_gequbao_list(&html);
    if songs.is_empty() {
        return Err("歌曲宝暂时没有可用歌曲".to_string());
    }
    songs.truncate(40);
    let candidates = songs.len();
    Ok(CategorySongs {
        songs,
        candidates,
        playlists: 1,
    })
}

/// 从歌曲宝列表页提取 `/music/{id}` 链接；标题属性格式为「歌曲 - 歌手」。
fn parse_gequbao_list(html: &str) -> Vec<Song> {
    let mut songs = Vec::new();
    let mut seen = HashSet::new();
    for chunk in html.split("<a ").skip(1) {
        let Some(end) = chunk.find('>') else {
            continue;
        };
        let tag = &chunk[..end];
        let Some(href) = html_attr(tag, "href") else {
            continue;
        };
        let Some(id) = href.strip_prefix("/music/") else {
            continue;
        };
        if id.is_empty() || !id.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        let Some(title) = html_attr(tag, "title") else {
            continue;
        };
        if title == "下载/播放" || !title.contains(" - ") {
            continue;
        }
        let title = html_unescape(&title);
        let Some((song_title, artist)) = title.rsplit_once(" - ") else {
            continue;
        };
        if !seen.insert(id.to_string()) {
            continue;
        }
        songs.push(Song {
            provider: Provider::Gequbao,
            id: id.to_string(),
            song_id: String::new(),
            copyright_id: String::new(),
            title: song_title.trim().to_string(),
            artist: artist.trim().to_string(),
            album: String::new(),
            duration: 0,
            cover: String::new(),
            page: format!("{GEQUBAO_BASE}/music/{id}"),
        });
        if songs.len() >= 80 {
            break;
        }
    }
    songs
}

fn hydrate_gequbao_details(songs: &mut Vec<Song>) {
    let total = songs.len();
    if total == 0 {
        return;
    }
    let workers = total.min(6).max(1);
    let chunk_size = (total + workers - 1) / workers;
    let mut handles = Vec::new();
    for chunk in songs.chunks(chunk_size) {
        let batch = chunk.to_vec();
        handles.push(std::thread::spawn(move || {
            batch
                .into_iter()
                .map(|mut song| {
                    if let Ok((cover, duration)) = fetch_gequbao_detail(&song.page) {
                        if song.cover.is_empty() {
                            song.cover = cover;
                        }
                        if song.duration == 0 {
                            song.duration = duration;
                        }
                    }
                    song
                })
                .collect::<Vec<_>>()
        }));
    }
    let mut merged = Vec::with_capacity(total);
    for handle in handles {
        if let Ok(batch) = handle.join() {
            merged.extend(batch);
        }
    }
    if merged.len() == total {
        *songs = merged;
    }
}

/// 歌曲宝歌曲详情页内嵌 `window.appData`（JSON），含封面、时长和播放令牌。
fn fetch_gequbao_detail(url: &str) -> Result<(String, u64), String> {
    let html = gequbao_get(url, GEQUBAO_BASE)?;
    let value = extract_gequbao_app_data(&html)?;
    let cover = value
        .get("mp3_cover")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .trim()
        .to_string();
    let duration = value
        .get("mp3_duration")
        .and_then(|v| v.as_str())
        .and_then(parse_clock)
        .unwrap_or(0);
    Ok((cover, duration))
}

fn extract_gequbao_app_data(html: &str) -> Result<serde_json::Value, String> {
    let marker = "window.appData = JSON.parse('";
    let start = html
        .find(marker)
        .ok_or_else(|| "歌曲宝页面缺少歌曲数据".to_string())?
        + marker.len();
    let end = html[start..]
        .find("');")
        .ok_or_else(|| "歌曲宝页面数据格式异常".to_string())?;
    let raw = &html[start..start + end];
    // 页面把 JSON 放进 JS 单引号字符串里：先按 JS 字符串字面量解码一层
    // （\u0022 → "、\\uXXXX → \uXXXX），再交给 serde_json 解析。
    let quoted = format!("\"{raw}\"");
    let json_text: String = serde_json::from_str(&quoted)
        .map_err(|error| format!("解析歌曲宝页面字符串失败：{error}"))?;
    serde_json::from_str(&json_text).map_err(|error| format!("解析歌曲宝歌曲数据失败：{error}"))
}

fn resolve_gequbao_url(song: &Song) -> Result<String, String> {
    let html = gequbao_get(&song.page, GEQUBAO_BASE)?;
    let value = extract_gequbao_app_data(&html)?;
    let play_id = value
        .get("play_id")
        .and_then(|v| v.as_str())
        .filter(|v| !v.is_empty())
        .ok_or_else(|| "歌曲宝没有返回播放令牌".to_string())?;
    let agent = gequbao_agent();
    gequbao_warm(&agent)?;
    let response = agent
        .post(&format!("{GEQUBAO_BASE}/member/common-play-url"))
        .set("User-Agent", THIRD_PARTY_HEADERS[0].1)
        .set("Referer", &song.page)
        .set("X-Requested-With", "XMLHttpRequest")
        .set("Accept", "application/json, text/javascript, */*; q=0.01")
        .set("Accept-Language", "zh-CN,zh;q=0.9,en;q=0.8")
        .send_form(&[("id", play_id), ("purpose", "play")])
        .map_err(|error| format!("歌曲宝播放请求失败：{error}"))?;
    let text = response
        .into_string()
        .map_err(|error| format!("读取歌曲宝播放响应失败：{error}"))?;
    let value: serde_json::Value =
        serde_json::from_str(&text).map_err(|error| format!("歌曲宝播放响应无法解析：{error}"))?;
    let code = value.get("code").and_then(|v| v.as_i64()).unwrap_or(0);
    if code != 1 {
        let message = value
            .get("msg")
            .and_then(|v| v.as_str())
            .unwrap_or("该歌曲暂时无法免费播放");
        if code == 4 {
            return Err("歌曲宝今日免费播放额度已用完，请换其他来源".to_string());
        }
        return Err(format!("歌曲宝：{message}"));
    }
    let url = value
        .pointer("/data/url")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .trim();
    if url.is_empty() {
        return Err("歌曲宝没有返回可用的播放地址".to_string());
    }
    Ok(url.to_string())
}

// ---------------------------------------------------------------------------
// 全渠道搜歌
// ---------------------------------------------------------------------------

/// 依次请求咪咕 / 米兔 / 歌曲宝，合并结果并去重。单个渠道失败不影响其它渠道。
pub fn search_all_sources(keyword: &str) -> Result<Vec<Song>, String> {
    let keyword = keyword.trim();
    if keyword.is_empty() {
        return Ok(Vec::new());
    }
    let mut lists: Vec<Vec<Song>> = Vec::new();
    let mut errors: Vec<String> = Vec::new();
    std::thread::scope(|scope| {
        let migu = scope.spawn(|| search_migu(keyword));
        let meto = scope.spawn(|| search_meto(keyword));
        let gequbao = scope.spawn(|| search_gequbao(keyword));
        for handle in [migu, meto, gequbao] {
            match handle.join() {
                Ok(Ok(songs)) => lists.push(songs),
                Ok(Err(error)) => errors.push(error),
                Err(_) => errors.push("搜歌线程异常退出".to_string()),
            }
        }
    });
    let mut merged = Vec::new();
    let mut seen = HashSet::new();
    for list in lists {
        for song in list {
            if seen.insert(dedupe_key(&song)) {
                merged.push(song);
            }
        }
    }
    if merged.is_empty() {
        if errors.is_empty() {
            return Ok(Vec::new());
        }
        return Err(errors.join("；"));
    }
    Ok(merged)
}

fn search_migu(keyword: &str) -> Result<Vec<Song>, String> {
    let value = api_get_json(
        "/MIGUM2.0/v1.0/content/search_all.do",
        &[
            ("ua", "Android_migu"),
            ("version", "5.0.1"),
            ("text", keyword),
            ("pageNo", "1"),
            ("pageSize", "30"),
            (
                "searchSwitch",
                r#"{"song":1,"album":0,"singer":0,"tag":0,"playlist":0}"#,
            ),
        ],
    )?;
    let Some(items) = value
        .pointer("/songResultData/result")
        .and_then(|v| v.as_array())
    else {
        return Ok(Vec::new());
    };
    let mut songs = Vec::new();
    for item in items {
        if let Some(song) = song_from_migu_search(item) {
            songs.push(song);
        }
        if songs.len() >= 30 {
            break;
        }
    }
    if songs.is_empty() {
        return Ok(songs);
    }
    filter_free_songs(songs)
}

fn song_from_migu_search(item: &serde_json::Value) -> Option<Song> {
    if item
        .get("resourceType")
        .and_then(|v| v.as_str())
        .is_some_and(|value| value != "2")
    {
        return None;
    }
    let id = item.get("contentId")?.as_str()?.to_string();
    let copyright_id = item
        .get("copyrightId")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string();
    let title = item
        .get("name")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .trim()
        .to_string();
    if id.is_empty() || copyright_id.is_empty() || title.is_empty() {
        return None;
    }
    let artist = item
        .get("singers")
        .and_then(|v| v.as_array())
        .map(|singers| join_artists(singers))
        .unwrap_or_default();
    let album = item
        .pointer("/albums/0/name")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string();
    let cover = item
        .get("imgItems")
        .and_then(|v| v.as_array())
        .and_then(|items| migu_best_image(items))
        .unwrap_or_default();
    Some(Song {
        provider: Provider::Migu,
        id,
        song_id: String::new(),
        copyright_id,
        title,
        artist,
        album,
        duration: 0,
        cover,
        page: String::new(),
    })
}

fn search_meto(keyword: &str) -> Result<Vec<Song>, String> {
    let url = format!(
        "{QQMP3_BASE}/api/songs.php?type=search&keyword={}",
        urlencode(keyword)
    );
    let value = get_json_url(&url, THIRD_PARTY_HEADERS, Some(QQMP3_BASE))?;
    let code = value.get("code").and_then(|v| v.as_i64()).unwrap_or(0);
    if code != 200 {
        let message = value
            .get("message")
            .and_then(|v| v.as_str())
            .unwrap_or("未知错误");
        return Err(format!("米兔搜歌失败：{message}"));
    }
    let Some(items) = value.get("data").and_then(|v| v.as_array()) else {
        return Ok(Vec::new());
    };
    let mut songs = Vec::new();
    let mut seen = HashSet::new();
    for item in items {
        let Some(song) = song_from_meto(item) else {
            continue;
        };
        if !matches_keyword(&song, keyword) {
            continue;
        }
        if seen.insert(song.id.clone()) {
            songs.push(song);
        }
        if songs.len() >= 20 {
            break;
        }
    }
    Ok(songs)
}

fn search_gequbao(keyword: &str) -> Result<Vec<Song>, String> {
    let url = format!(
        "{GEQUBAO_BASE}/search-fallback?keyword={}",
        urlencode(keyword)
    );
    let html = gequbao_get(&url, GEQUBAO_BASE)?;
    let mut songs = parse_gequbao_list(&html);
    songs.retain(|song| matches_keyword(song, keyword));
    songs.truncate(16);
    hydrate_gequbao_details(&mut songs);
    Ok(songs)
}

fn matches_keyword(song: &Song, keyword: &str) -> bool {
    let haystack = normalize_key(&format!("{} {}", song.title, song.artist));
    keyword
        .split_whitespace()
        .filter(|token| !token.trim().is_empty())
        .all(|token| haystack.contains(&normalize_key(token)))
}

fn urlencode(text: &str) -> String {
    let mut out = String::new();
    for byte in text.as_bytes() {
        match *byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*byte as char)
            }
            b' ' => out.push('+'),
            other => out.push_str(&format!("%{other:02X}")),
        }
    }
    out
}

/// 批量调用 can-listen，仅保留 canListen 且非试听（limitLength=false）的歌曲。
fn filter_free_songs(songs: Vec<Song>) -> Result<Vec<Song>, String> {
    if songs.is_empty() {
        return Ok(Vec::new());
    }
    let mut allowed = HashMap::new();
    for chunk in songs.chunks(100) {
        let ids = chunk
            .iter()
            .map(|song| song.id.as_str())
            .collect::<Vec<_>>()
            .join(",");
        let first = &chunk[0].id;
        let value = api_get_json(
            "/MIGUM3.0/strategy/can-listen/v2.3",
            &[("contentIds", &ids), ("curPlayContentId", first)],
        )?;
        let Some(items) = value
            .pointer("/data/canListenRespItemList")
            .and_then(|v| v.as_array())
        else {
            continue;
        };
        for item in items {
            let Some(id) = item.get("contentId").and_then(|v| v.as_str()) else {
                continue;
            };
            let can_listen = item
                .get("canListen")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let limited = item
                .get("limitLength")
                .and_then(|v| v.as_bool())
                .unwrap_or(true);
            allowed.insert(id.to_string(), can_listen && !limited);
        }
    }
    Ok(songs
        .into_iter()
        .filter(|song| allowed.get(&song.id).copied().unwrap_or(false))
        .collect())
}

fn song_from_column(item: &serde_json::Value) -> Option<Song> {
    let id = item.get("contentId")?.as_str()?.to_string();
    let song_id = item
        .get("songId")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string();
    let copyright_id = item
        .get("copyrightId")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string();
    let title = item.get("songName")?.as_str()?.to_string();
    let artist = item
        .get("singer")
        .and_then(|v| v.as_str())
        .map(str::to_string)
        .or_else(|| {
            item.get("artists")
                .and_then(|v| v.as_array())
                .map(|artists| join_artists(artists))
        })
        .unwrap_or_default();
    let album = item
        .get("album")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string();
    let duration = parse_duration(item);
    if id.is_empty() || copyright_id.is_empty() {
        return None;
    }
    Some(Song {
        provider: Provider::Migu,
        id,
        song_id,
        copyright_id,
        title,
        artist,
        album,
        duration,
        cover: migu_cover_from_column(item),
        page: String::new(),
    })
}

fn song_from_playlist(item: &serde_json::Value) -> Option<Song> {
    let id = item.get("contentId")?.as_str()?.to_string();
    let song_id = item
        .get("songId")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string();
    let copyright_id = item
        .get("copyrightId")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string();
    let title = item.get("songName")?.as_str()?.to_string();
    let artist = item
        .get("singerList")
        .and_then(|v| v.as_array())
        .map(|artists| join_artists(artists))
        .unwrap_or_default();
    let album = item
        .get("album")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string();
    let duration = parse_duration(item);
    if id.is_empty() || copyright_id.is_empty() {
        return None;
    }
    Some(Song {
        provider: Provider::Migu,
        id,
        song_id,
        copyright_id,
        title,
        artist,
        album,
        duration,
        cover: migu_cover_from_playlist(item),
        page: String::new(),
    })
}

fn migu_cover_from_column(item: &serde_json::Value) -> String {
    if let Some(items) = item.get("albumImgs").and_then(|v| v.as_array()) {
        if let Some(url) = migu_best_image(items) {
            return url;
        }
    }
    if let Some(singers) = item.get("singerImg").and_then(|v| v.as_object()) {
        for singer in singers.values() {
            if let Some(items) = singer.get("miguImgItems").and_then(|v| v.as_array()) {
                if let Some(url) = migu_best_image(items) {
                    return url;
                }
            }
        }
    }
    item.get("landscapImg")
        .and_then(|v| v.as_str())
        .map(normalize_migu_image)
        .unwrap_or_default()
}

fn migu_cover_from_playlist(item: &serde_json::Value) -> String {
    for key in ["img3", "img2", "img1"] {
        if let Some(url) = item.get(key).and_then(|v| v.as_str()) {
            if !url.trim().is_empty() {
                return normalize_migu_image(url);
            }
        }
    }
    item.get("singerList")
        .and_then(|v| v.as_array())
        .and_then(|list| list.first())
        .and_then(|singer| singer.get("img"))
        .and_then(|v| v.as_str())
        .map(normalize_migu_image)
        .unwrap_or_default()
}

/// `imgSizeType` 01/02/03 对应 200/400/800 像素，取编号最大的。
fn migu_best_image(items: &[serde_json::Value]) -> Option<String> {
    let mut best: Option<(u32, String)> = None;
    for item in items {
        let rank = item
            .get("imgSizeType")
            .and_then(|v| v.as_str())
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(0);
        let url = item
            .get("img")
            .and_then(|v| v.as_str())
            .filter(|v| !v.trim().is_empty())
            .or_else(|| {
                item.get("webpImg")
                    .and_then(|v| v.as_str())
                    .filter(|v| !v.trim().is_empty())
            });
        let Some(url) = url else {
            continue;
        };
        let url = normalize_migu_image(url);
        if best
            .as_ref()
            .map(|(best_rank, _)| rank > *best_rank)
            .unwrap_or(true)
        {
            best = Some((rank, url));
        }
    }
    best.map(|(_, url)| url)
}

fn normalize_migu_image(url: &str) -> String {
    let url = url.trim();
    if let Some(rest) = url.strip_prefix("//") {
        format!("https://{rest}")
    } else if url.starts_with('/') {
        format!("https://d.musicapp.migu.cn{url}")
    } else {
        url.to_string()
    }
}

fn join_artists(items: &[serde_json::Value]) -> String {
    items
        .iter()
        .filter_map(|item| item.get("name").and_then(|v| v.as_str()))
        .filter(|name| !name.is_empty())
        .collect::<Vec<_>>()
        .join(" / ")
}

fn parse_duration(item: &serde_json::Value) -> u64 {
    if let Some(value) = item.get("duration").and_then(|v| v.as_u64()) {
        return value;
    }
    if let Some(value) = item
        .get("duration")
        .and_then(|v| v.as_str())
        .and_then(parse_clock)
    {
        return value;
    }
    item.get("length")
        .and_then(|v| v.as_str())
        .and_then(parse_clock)
        .unwrap_or(0)
}

fn parse_clock(text: &str) -> Option<u64> {
    let mut total = 0u64;
    let mut parts = 0u32;
    for part in text.trim().split(':') {
        let value = part.trim().parse::<u64>().ok()?;
        total = total.saturating_mul(60).saturating_add(value);
        parts += 1;
    }
    if parts >= 2 {
        Some(total)
    } else {
        None
    }
}

/// 解析免费完整播放地址。VIP / 付费曲目没有完整 `url`，只带试听信息。
pub fn resolve_play_url(song: &Song) -> Result<String, String> {
    match song.provider {
        Provider::Migu => resolve_migu_url(song),
        Provider::Meto => resolve_meto_url(song),
        Provider::Gequbao => resolve_gequbao_url(song),
    }
}

fn resolve_migu_url(song: &Song) -> Result<String, String> {
    let value = api_get_json(
        "/strategy/pc/listen/v2.0",
        &[
            ("contentId", &song.id),
            ("copyrightId", &song.copyright_id),
            ("resourceType", "2"),
            ("netType", "01"),
            ("toneFlag", "PQ"),
            ("scene", ""),
            ("lowerQualityContentId", &song.id),
        ],
    )?;
    let data = value
        .get("data")
        .ok_or_else(|| "咪咕未返回播放信息".to_string())?;
    if let Some(code) = data.get("cannotCode").and_then(|v| v.as_str()) {
        if !code.is_empty() {
            let reason = data
                .pointer("/dialogInfo/text")
                .and_then(|v| v.as_str())
                .or_else(|| data.get("auditionsTooltips").and_then(|v| v.as_str()))
                .unwrap_or("该歌曲需要会员或付费");
            return Err(format!("{reason}，已跳过该曲目"));
        }
    }
    if data
        .get("auditionsLength")
        .and_then(|v| v.as_u64())
        .unwrap_or(0)
        > 0
    {
        return Err("该歌曲仅支持试听，无法免费完整播放".to_string());
    }
    let url = data
        .get("url")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .trim();
    if url.is_empty() {
        return Err("咪咕没有返回可用的播放地址".to_string());
    }
    Ok(url.to_string())
}

fn get_json_url(
    url: &str,
    headers: &[(&str, &str)],
    referer: Option<&str>,
) -> Result<serde_json::Value, String> {
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(12))
        .timeout(Duration::from_secs(35))
        .build();
    let mut request = agent.get(url);
    for (key, value) in headers {
        request = request.set(key, value);
    }
    if let Some(referer) = referer {
        request = request.set("Referer", referer);
    }
    let response = request.call().map_err(|error| match error {
        ureq::Error::Status(code, response) => {
            format!("接口 HTTP {code}：{}", response.status_text())
        }
        ureq::Error::Transport(error) => format!("连接失败：{error}"),
    })?;
    let text = response
        .into_string()
        .map_err(|error| format!("读取接口响应失败：{error}"))?;
    serde_json::from_str(&text).map_err(|error| format!("接口返回无法解析：{error}"))
}

fn html_attr(tag: &str, name: &str) -> Option<String> {
    let pattern = format!("{name}=\"");
    let start = tag.find(&pattern)? + pattern.len();
    let end = tag[start..].find('"')?;
    Some(tag[start..start + end].to_string())
}

fn html_unescape(text: &str) -> String {
    text.replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&nbsp;", " ")
}

fn api_get_json(path: &str, params: &[(&str, &str)]) -> Result<serde_json::Value, String> {
    let mut url = url::Url::parse(&format!("{API_BASE}{path}"))
        .map_err(|error| format!("拼接咪咕接口地址失败：{error}"))?;
    if !params.is_empty() {
        let mut query = url.query_pairs_mut();
        for (key, value) in params {
            query.append_pair(key, value);
        }
    }
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(12))
        .timeout(Duration::from_secs(35))
        .build();
    let mut request = agent.get(url.as_str());
    for (key, value) in HEADERS {
        request = request.set(key, value);
    }
    let response = request.call().map_err(|error| match error {
        ureq::Error::Status(code, response) => {
            format!("咪咕接口 HTTP {code}：{}", response.status_text())
        }
        ureq::Error::Transport(error) => format!("连接咪咕音乐失败：{error}"),
    })?;
    let mut raw = Vec::new();
    response
        .into_reader()
        .read_to_end(&mut raw)
        .map_err(|error| format!("读取咪咕接口响应失败：{error}"))?;
    let plain = decode_response(&raw);
    let value: serde_json::Value =
        serde_json::from_slice(&plain).map_err(|error| format!("咪咕接口返回无法解析：{error}"))?;
    let code = value
        .get("code")
        .and_then(|v| v.as_str())
        .unwrap_or_default();
    if code != "000000" {
        let info = value
            .get("info")
            .and_then(|v| v.as_str())
            .unwrap_or("未知错误");
        return Err(format!("咪咕接口错误：{info}"));
    }
    Ok(value)
}

fn decode_response(raw: &[u8]) -> Vec<u8> {
    let data = decode_hex(raw).unwrap_or_else(|| raw.to_vec());
    if data.len() < 4 || data[0..3] != [0xAB, 0xCD, 0x01] {
        return data;
    }
    let shift = data[3];
    data[4..]
        .iter()
        .enumerate()
        .map(|(index, byte)| {
            byte.wrapping_add(shift)
                .wrapping_sub(DECRYPT_KEY[index % DECRYPT_KEY.len()])
        })
        .collect()
}

fn decode_hex(data: &[u8]) -> Option<Vec<u8>> {
    if data.len() < 8 || data.len() % 2 != 0 {
        return None;
    }
    let mut out = Vec::with_capacity(data.len() / 2);
    for pair in data.chunks(2) {
        let high = hex_value(pair[0])?;
        let low = hex_value(pair[1])?;
        out.push((high << 4) | low);
    }
    Some(out)
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// 用系统默认浏览器打开官方乐库。
pub fn open_external(url: &str) {
    let _ = crate::infrastructure::util::url_open::open(url);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decrypt_known_shape() {
        let payload = br#"{"code":"000000","info":"ok","data":{}}"#;
        let shift = 17u8;
        let mut encoded = vec![0xAB, 0xCD, 0x01, shift];
        for (index, byte) in payload.iter().enumerate() {
            encoded.push(
                byte.wrapping_sub(shift)
                    .wrapping_add(DECRYPT_KEY[index % DECRYPT_KEY.len()]),
            );
        }
        assert_eq!(decode_response(&encoded), payload);
    }

    #[test]
    fn decodes_ascii_hex_payload() {
        let raw = b"{\"code\":\"000000\"}";
        let hex = raw
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>();
        assert_eq!(decode_response(hex.as_bytes()), raw);
    }

    #[test]
    fn playlist_action_parsing() {
        assert_eq!(
            playlist_id_from_action("mgmusic://song-list-info?id=211267917&logId=x"),
            Some("211267917")
        );
    }

    #[test]
    fn migu_cover_prefers_largest_album_image() {
        let item: serde_json::Value = serde_json::from_str(
            r#"{
                "contentId":"1","songId":"2","copyrightId":"3","songName":"测试",
                "albumImgs":[
                    {"imgSizeType":"01","img":"https://img/01.webp"},
                    {"imgSizeType":"03","img":"https://img/03.webp"},
                    {"imgSizeType":"02","img":"https://img/02.webp"}
                ]
            }"#,
        )
        .unwrap();
        let song = song_from_column(&item).expect("song");
        assert_eq!(song.provider, Provider::Migu);
        assert_eq!(song.cover, "https://img/03.webp");
    }

    #[test]
    fn migu_playlist_cover_uses_img3_and_absolute_url() {
        let item: serde_json::Value = serde_json::from_str(
            r#"{
                "contentId":"1","songId":"2","copyrightId":"3","songName":"测试",
                "img1":"/data/1.webp","img2":"/data/2.webp","img3":"/data/3.webp"
            }"#,
        )
        .unwrap();
        let song = song_from_playlist(&item).expect("song");
        assert_eq!(song.cover, "https://d.musicapp.migu.cn/data/3.webp");
    }

    #[test]
    fn meto_song_parses_cover() {
        let item: serde_json::Value = serde_json::from_str(
            r#"{"rid":"295012","name":"测试歌","artist":"测试歌手","pic":"https://img/x.webp"}"#,
        )
        .unwrap();
        let song = song_from_meto(&item).expect("song");
        assert_eq!(song.provider, Provider::Meto);
        assert_eq!(song.id, "295012");
        assert_eq!(song.cover, "https://img/x.webp");
    }

    #[test]
    fn gequbao_list_parses_links_and_titles() {
        let html = r#"
            <a href="/music/4209" class="x" title="简单爱 - 周杰伦">简单爱</a>
            <a href="/music/4209" title="下载/播放">下载</a>
            <a href="/music/35786" title="成都 - 赵雷">成都</a>
        "#;
        let songs = parse_gequbao_list(html);
        assert_eq!(songs.len(), 2);
        assert_eq!(songs[0].provider, Provider::Gequbao);
        assert_eq!(songs[0].title, "简单爱");
        assert_eq!(songs[0].artist, "周杰伦");
        assert_eq!(songs[0].page, "https://www.gequbao.com/music/4209");
    }

    #[test]
    fn gequbao_app_data_parses_escaped_json() {
        let html = r#"<script>window.appData = JSON.parse('{\u0022mp3_title\u0022:\u0022\\u6d4b\\u8bd5\u0022,\u0022mp3_cover\u0022:\u0022http:\\\/\\\/img\\\/x.jpg\u0022,\u0022mp3_duration\u0022:\u002203:34\u0022,\u0022play_id\u0022:\u0022abc\u0022}');</script>"#;
        let value = extract_gequbao_app_data(html).expect("appData");
        assert_eq!(
            value.get("mp3_title").and_then(|v| v.as_str()),
            Some("测试")
        );
        assert_eq!(
            value.get("mp3_cover").and_then(|v| v.as_str()),
            Some("http://img/x.jpg")
        );
        assert_eq!(
            value
                .get("mp3_duration")
                .and_then(|v| v.as_str())
                .and_then(parse_clock),
            Some(214)
        );
    }

    #[test]
    fn merged_library_starts_with_unified_categories() {
        let mut lib = MusicLibrary::new();
        assert_eq!(lib.tag, ALL_RECOMMEND_TAG);
        assert_eq!(lib.groups.len(), 1);
        assert_eq!(lib.groups[0].name, "综合");
        assert_eq!(lib.groups[0].tags.len(), 2);
        assert_eq!(lib.groups[0].tags[0].id, ALL_RECOMMEND_TAG);
        lib.view = ViewMode::List;
        assert_eq!(lib.view, ViewMode::List);
    }

    #[test]
    fn dedupe_key_ignores_brackets_and_artist_separators() {
        let mut song = Song {
            provider: Provider::Migu,
            id: "1".to_string(),
            song_id: String::new(),
            copyright_id: String::new(),
            title: "简单爱 (Live)".to_string(),
            artist: "周杰伦 / 方文山".to_string(),
            album: String::new(),
            duration: 0,
            cover: String::new(),
            page: String::new(),
        };
        let first = dedupe_key(&song);
        song.provider = Provider::Gequbao;
        song.title = "简单爱（现场版）".to_string();
        song.artist = "周杰伦&某某".to_string();
        assert_eq!(first, dedupe_key(&song));
    }

    #[test]
    fn keyword_matching_requires_all_tokens() {
        let song = Song {
            provider: Provider::Meto,
            id: "1".to_string(),
            song_id: String::new(),
            copyright_id: String::new(),
            title: "简单爱".to_string(),
            artist: "周杰伦".to_string(),
            album: String::new(),
            duration: 0,
            cover: String::new(),
            page: String::new(),
        };
        assert!(matches_keyword(&song, "简单爱"));
        assert!(matches_keyword(&song, "简单爱 周杰伦"));
        assert!(!matches_keyword(&song, "晴天"));
    }

    #[test]
    fn urlencode_encodes_chinese_and_spaces() {
        assert_eq!(
            urlencode("简单爱 周杰伦"),
            "%E7%AE%80%E5%8D%95%E7%88%B1+%E5%91%A8%E6%9D%B0%E4%BC%A6"
        );
    }

    #[test]
    #[ignore = "访问咪咕线上接口，手动运行"]
    fn live_api_smoke() {
        let groups = fetch_categories().expect("分类接口");
        assert!(!groups.is_empty());
        assert!(groups.iter().any(|g| g.name == "热门"));
        let new_songs = fetch_migu_category_songs(NEW_SONGS_TAG).expect("新歌速递");
        assert!(!new_songs.songs.is_empty(), "新歌速递应有免费歌曲");
        let url = resolve_play_url(&new_songs.songs[0]).expect("免费曲目播放地址");
        assert!(url.starts_with("https://"));
        let pop = fetch_migu_category_songs("1000001672").expect("流行分类");
        assert!(!pop.songs.is_empty(), "流行分类应有免费歌曲");
        eprintln!(
            "musiclib live: groups={} new_free={}/{} pop_free={}/{}",
            groups.len(),
            new_songs.songs.len(),
            new_songs.candidates,
            pop.songs.len(),
            pop.candidates
        );
    }

    #[test]
    #[ignore = "访问咪咕线上接口并用真实 mpv 播放，手动运行"]
    fn live_mpv_playback_smoke() {
        if !crate::application::service::media::available() {
            eprintln!("skipping: mpv not available");
            return;
        }
        let data = fetch_migu_category_songs(NEW_SONGS_TAG).expect("新歌速递");
        let song = data.songs.first().expect("至少一首免费歌曲").clone();
        let url = resolve_play_url(&song).expect("播放地址");
        let mut player = crate::application::service::media::Mpv::start(false).expect("start mpv");
        player.set_volume(0.0).unwrap();
        player
            .play_url(&url, &song.display_title(), MUSIC_LIBRARY_SOURCE)
            .unwrap();
        let deadline = std::time::Instant::now() + Duration::from_secs(20);
        let mut tick = 0;
        while std::time::Instant::now() < deadline {
            player.poll();
            if player.state.duration > 0.0 {
                break;
            }
            if tick % 20 == 0 {
                eprintln!(
                    "musiclib mpv wait: active={} online={} title={} error={:?}",
                    player.state.active,
                    player.state.online,
                    player.state.title,
                    player.state.error
                );
            }
            tick += 1;
            std::thread::sleep(Duration::from_millis(100));
        }
        assert!(player.state.duration > 0.0, "mpv 应能解析咪咕音频时长");
        assert!(player.state.online);
        assert_eq!(player.state.source, MUSIC_LIBRARY_SOURCE);
        eprintln!(
            "musiclib mpv: title={} duration={:.1}s",
            player.state.title, player.state.duration
        );
    }

    #[test]
    #[ignore = "访问米兔音乐线上接口，手动运行"]
    fn live_meto_smoke() {
        let data = fetch_meto_songs(METO_HOT_TAG).expect("米兔热门");
        assert!(!data.songs.is_empty());
        assert!(data.songs.iter().any(|song| !song.cover.is_empty()));
        let url = resolve_play_url(&data.songs[0]).expect("米兔播放地址");
        assert!(url.starts_with("https://"));
        eprintln!(
            "meto live: songs={} first={} url={}",
            data.songs.len(),
            data.songs[0].display_title(),
            &url[..url.len().min(80)]
        );
    }

    #[test]
    #[ignore = "访问歌曲宝线上接口，手动运行"]
    fn live_gequbao_smoke() {
        let data = fetch_gequbao_songs(GEQUBAO_HOT_TAG).expect("歌曲宝热门");
        assert!(!data.songs.is_empty());
        assert!(data.songs.iter().any(|song| !song.cover.is_empty()));
        let url = resolve_play_url(&data.songs[0]).expect("歌曲宝播放地址");
        assert!(url.starts_with("https://"));
        eprintln!(
            "gequbao live: songs={} first={} url={}",
            data.songs.len(),
            data.songs[0].display_title(),
            &url[..url.len().min(80)]
        );
    }

    #[test]
    #[ignore = "访问三个线上渠道，手动运行"]
    fn live_merged_and_search_smoke() {
        let (tx, rx) = mpsc::channel();
        let thread_tx = tx.clone();
        let handle = std::thread::spawn(move || {
            stream_all_sources(ALL_RECOMMEND_TAG, TagFlavor::Recommend, &thread_tx);
        });
        drop(tx);
        let started = std::time::Instant::now();
        let mut merged = None;
        let mut error = None;
        while let Ok(result) = rx.recv() {
            match result {
                Ok((_, data)) => {
                    if merged.is_none() {
                        eprintln!(
                            "musiclib merged: first batch after {:?} ({} songs)",
                            started.elapsed(),
                            data.songs.len()
                        );
                    }
                    merged = Some(data);
                }
                Err(message) => error = Some(message),
            }
        }
        handle.join().ok();
        let merged = merged
            .ok_or_else(|| error.unwrap_or_else(|| "所有音乐渠道都没有返回歌曲".to_string()))
            .expect("综合推荐");
        assert!(!merged.songs.is_empty());
        let providers: HashSet<Provider> = merged.songs.iter().map(|song| song.provider).collect();
        assert!(providers.len() >= 2, "综合推荐应合并至少两个渠道");
        let results = search_all_sources("简单爱 周杰伦").expect("全渠道搜歌");
        assert!(!results.is_empty(), "全渠道搜歌应有结果");
        eprintln!(
            "musiclib merged: songs={} candidates={} providers={} search={}",
            merged.songs.len(),
            merged.candidates,
            providers.len(),
            results.len()
        );
    }
}
