//! 音乐库：聚合可免费、免登录收听的在线音乐来源。
//!
//! 当前接入三个免费渠道：咪咕音乐、米兔音乐（`qqmp3.vip`）、歌曲宝
//! （`gequbao.com`）。所有渠道的歌曲合并成同一个音乐馆列表，界面不按来源
//! 分栏；每首歌都可以用「全渠道搜歌」按歌名 / 歌手跨渠道查找其它可播放版本。
//!
//! 页面不内嵌网页，所有歌曲都由音乐库自己的 mpv 实例播放；与本地「音乐播放器」
//! 的状态、控制、曲目队列完全隔离。

use std::collections::{HashMap, HashSet}; // 引入模块 std::collections::
use std::io::Read; // 引入模块 std::io::Read
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError}; // 引入模块 std::sync::mpsc::
use std::sync::OnceLock; // 引入模块 std::sync::OnceLock
use std::time::Duration; // 引入模块 std::time::Duration

pub use wp_domain::contracts::media::{ // 引入模块 wp_domain::contracts::media::
    ALL_NEW_TAG, ALL_RECOMMEND_TAG, GEQUBAO_HOT_TAG, GEQUBAO_NEW_TAG, METO_HOT_TAG, // 构造或分支 ALL_NEW_TAG
    METO_NEW_TAG, METO_RAND_TAG, MUSIC_LIBRARY_SITE, MUSIC_LIBRARY_SOURCE, MUSIC_LIBRARY_URL, // 构造或分支 METO_NEW_TAG
    NEW_SONGS_TAG, PROVIDERS, CategorySongs, MusicLibraryView, Provider, SearchView, Song, Tag, // 构造或分支 NEW_SONGS_TAG
    TagGroup, ViewMode, // 构造或分支 TagGroup
}; // 结束代码块

const API_BASE: &str = "https://app.c.nf.migu.cn"; // 定义常量 API_BASE
const NEW_SONGS_COLUMN: &str = "75579758"; // 定义常量 NEW_SONGS_COLUMN
const MAX_SONGS: usize = 200; // 定义常量 MAX_SONGS
const PLAYLISTS_PER_TAG: usize = 4; // 定义常量 PLAYLISTS_PER_TAG
const PLAY_COUNT_PER_PLAYLIST: &str = "50"; // 定义常量 PLAY_COUNT_PER_PLAYLIST
const DECRYPT_KEY: &[u8] = b"Jk8qzuePiJ1qE3mDYhLQ3T73DtDoAhLP"; // 定义常量 DECRYPT_KEY

const QQMP3_BASE: &str = "https://www.qqmp3.vip"; // 定义常量 QQMP3_BASE
const GEQUBAO_BASE: &str = "https://www.gequbao.com"; // 定义常量 GEQUBAO_BASE

const HEADERS: &[(&str, &str)] = &[ // 定义常量 HEADERS
    ( // 开始代码块
        "User-Agent", // 执行语句
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 \
         (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36", // 执行语句
    ), // 结束代码块
    ("Referer", "https://music.migu.cn/v5/"), // 执行语句
    ("Origin", "https://music.migu.cn"), // 执行语句
    ("channel", "014002G"), // 执行语句
    ("subchannel", "014002G"), // 执行语句
    ("platform", "H5"), // 执行语句
    ("appId", "music"), // 执行语句
    ("version", "6.8.8"), // 执行语句
    ("deviceId", "wallpaper-rs"), // 执行语句
    ("ua", "Android_migu"), // 执行语句
    ("IMEI", "h5page"), // 执行语句
    ("IMSI", "h5page"), // 执行语句
    ("birth", "h5page"), // 执行语句
    ("signature", "1"), // 执行语句
    ("h5EncVer", "V1"), // 执行语句
    ("content-type", "application/json;charset=UTF-8"), // 执行语句
]; // 执行语句

const THIRD_PARTY_HEADERS: &[(&str, &str)] = &[ // 定义常量 THIRD_PARTY_HEADERS
    ( // 开始代码块
        "User-Agent", // 执行语句
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 \
         (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36", // 执行语句
    ), // 结束代码块
    ("Accept", "application/json,text/plain,*/*"), // 执行语句
    ("Accept-Language", "zh-CN,zh;q=0.9,en;q=0.8"), // 执行语句
]; // 执行语句

/// 音乐库异步事件。
pub enum Event { // 定义枚举 Event
    CategoriesLoaded, // 构造或分支 CategoriesLoaded
    SongsLoaded, // 构造或分支 SongsLoaded
    SearchLoaded { count: usize }, // 构造或分支 SearchLoaded
    SearchFailed { error: String }, // 构造或分支 SearchFailed
    PlayReady { song: Song, url: String }, // 构造或分支 PlayReady
    PlayFailed { song: Song, error: String }, // 构造或分支 PlayFailed
} // 结束代码块

/// 「全渠道搜歌」面板状态。
pub struct SearchState { // 定义结构体 SearchState
    pub open: bool, // 字段/参数 open
    /// 当前搜索框内容（同时用于页首搜索框）。
    pub keyword: String, // 字段/参数 keyword
    /// 触发搜索时的歌曲名（用于面板标题）；为空表示手动关键词搜索。
    pub origin_title: String, // 字段/参数 origin_title
    pub results: Vec<Song>, // 字段/参数 results
    pub loading: bool, // 字段/参数 loading
    pub error: Option<String>, // 字段/参数 error
    seq: u64, // 字段/参数 seq
    rx: Option<Receiver<(u64, Result<Vec<Song>, String>)>>, // 字段/参数 rx
} // 结束代码块

impl Default for SearchState { // 实现方法或特征
    fn default() -> Self { // 定义函数 default
        Self { // 构造或分支 Self
            open: false, // 字段/参数 open
            keyword: String::new(), // 字段/参数 keyword
            origin_title: String::new(), // 字段/参数 origin_title
            results: Vec::new(), // 字段/参数 results
            loading: false, // 字段/参数 loading
            error: None, // 字段/参数 error
            seq: 0, // 字段/参数 seq
            rx: None, // 字段/参数 rx
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

/// 音乐库页面状态。网络请求全部在后台线程完成，UI 线程只消费结果。
pub struct MusicLibrary { // 定义结构体 MusicLibrary
    pub view: ViewMode, // 字段/参数 view
    pub groups: Vec<TagGroup>, // 字段/参数 groups
    pub group: usize, // 字段/参数 group
    pub tag: String, // 字段/参数 tag
    pub songs: Vec<Song>, // 字段/参数 songs
    /// 当前播放队列（点击播放时当前分类的歌曲快照）。
    pub queue: Vec<Song>, // 字段/参数 queue
    pub current: Option<Song>, // 字段/参数 current
    pub loading_categories: bool, // 字段/参数 loading_categories
    pub loading_songs: bool, // 字段/参数 loading_songs
    /// 首屏歌曲已经可见，仍在后台聚合其余渠道或补全歌曲宝详情。
    pub refining: bool, // 字段/参数 refining
    /// 分类加载错误（显示在分类区域）。
    pub error: Option<String>, // 字段/参数 error
    /// 最近一次加载说明（候选数 / 免费数）。
    pub info: String, // 字段/参数 info
    /// 播放地址解析错误（显示在正在播放卡片）。
    pub play_error: Option<String>, // 字段/参数 play_error
    pub pending_play: Option<Song>, // 字段/参数 pending_play
    /// 全渠道搜歌面板。
    pub search: SearchState, // 字段/参数 search
    cache: HashMap<String, CategorySongs>, // 字段/参数 cache
    categories_attempted: bool, // 字段/参数 categories_attempted
    songs_attempted_tag: Option<String>, // 字段/参数 songs_attempted_tag
    categories_rx: Option<Receiver<Result<Vec<TagGroup>, String>>>, // 字段/参数 categories_rx
    songs_rx: Option<Receiver<Result<(String, CategorySongs), String>>>, // 字段/参数 songs_rx
    play_rx: Option<Receiver<Result<(Song, String), (Song, String)>>>, // 字段/参数 play_rx
    last_loaded: Option<CategorySongs>, // 字段/参数 last_loaded
} // 结束代码块

impl Default for MusicLibrary { // 实现方法或特征
    fn default() -> Self { // 定义函数 default
        Self::new() // 执行语句
    } // 结束代码块
} // 结束代码块

impl MusicLibrary { // 实现方法或特征
    pub fn as_view(&self) -> MusicLibraryView<'_> { // 定义公开函数 as_view
        MusicLibraryView { // 构造或分支 MusicLibraryView
            view: self.view, // 字段/参数 view
            groups: &self.groups, // 字段/参数 groups
            group: self.group, // 字段/参数 group
            tag: &self.tag, // 字段/参数 tag
            songs: &self.songs, // 字段/参数 songs
            current: self.current.as_ref(), // 字段/参数 current
            loading_categories: self.loading_categories, // 字段/参数 loading_categories
            loading_songs: self.loading_songs, // 字段/参数 loading_songs
            refining: self.refining, // 字段/参数 refining
            error: self.error.as_deref(), // 字段/参数 error
            info: &self.info, // 字段/参数 info
            play_error: self.play_error.as_deref(), // 字段/参数 play_error
            search: SearchView { // 字段/参数 search
                open: self.search.open, // 字段/参数 open
                keyword: &self.search.keyword, // 字段/参数 keyword
                origin_title: &self.search.origin_title, // 字段/参数 origin_title
                results: &self.search.results, // 字段/参数 results
                loading: self.search.loading, // 字段/参数 loading
                error: self.search.error.as_deref(), // 字段/参数 error
            }, // 结束代码块
        } // 结束代码块
    } // 结束代码块

    pub fn new() -> Self { // 定义公开函数 new
        Self { // 构造或分支 Self
            view: ViewMode::Cards, // 字段/参数 view
            groups: synthetic_groups(), // 字段/参数 groups
            group: 0, // 字段/参数 group
            tag: ALL_RECOMMEND_TAG.to_string(), // 字段/参数 tag
            songs: Vec::new(), // 字段/参数 songs
            queue: Vec::new(), // 字段/参数 queue
            current: None, // 字段/参数 current
            loading_categories: false, // 字段/参数 loading_categories
            loading_songs: false, // 字段/参数 loading_songs
            refining: false, // 字段/参数 refining
            error: None, // 字段/参数 error
            info: String::new(), // 字段/参数 info
            play_error: None, // 字段/参数 play_error
            pending_play: None, // 字段/参数 pending_play
            search: SearchState::default(), // 字段/参数 search
            cache: HashMap::new(), // 字段/参数 cache
            categories_attempted: false, // 字段/参数 categories_attempted
            songs_attempted_tag: None, // 字段/参数 songs_attempted_tag
            categories_rx: None, // 字段/参数 categories_rx
            songs_rx: None, // 字段/参数 songs_rx
            play_rx: None, // 字段/参数 play_rx
            last_loaded: None, // 字段/参数 last_loaded
        } // 结束代码块
    } // 结束代码块

    /// 首次进入页面时自动加载分类和默认歌曲。
    pub fn ensure_loaded(&mut self) { // 定义公开函数 ensure_loaded
        if !self.categories_attempted && !self.loading_categories && self.categories_rx.is_none() { // 条件判断
            self.start_categories(); // 调用 start_categories
        } // 结束代码块
        if self.songs.is_empty() // 条件判断
            && !self.loading_songs // 执行语句
            && self.songs_rx.is_none() // 执行语句
            && self.songs_attempted_tag.as_ref() != Some(&self.tag) // 执行语句
        { // 开始代码块
            self.start_songs(); // 调用 start_songs
        } // 结束代码块
    } // 结束代码块

    /// 当前分类名（用于列表标题）。
    pub fn active_tag_name(&self) -> String { // 定义公开函数 active_tag_name
        let fixed = match self.tag.as_str() { // 绑定变量 fixed
            ALL_RECOMMEND_TAG => Some("推荐"), // 匹配分支处理
            ALL_NEW_TAG => Some("新歌"), // 匹配分支处理
            NEW_SONGS_TAG => Some("新歌速递"), // 匹配分支处理
            _ => None, // 匹配分支处理
        }; // 结束代码块
        if let Some(name) = fixed { // 模式匹配条件分支
            return name.to_string(); // 返回结果
        } // 结束代码块
        self.groups // 执行语句
            .iter() // 调用方法 iter
            .flat_map(|g| g.tags.iter()) // 调用方法 flat_map
            .find(|t| t.id == self.tag) // 调用方法 find
            .map(|t| t.name.clone()) // 映射转换值
            .unwrap_or_else(|| "分类歌曲".to_string()) // 调用方法 unwrap_or_else
    } // 结束代码块

    pub fn select_group(&mut self, index: usize) { // 定义公开函数 select_group
        let Some(group) = self.groups.get(index) else { // 绑定变量 Some
            return; // 返回结果
        }; // 结束代码块
        let Some(tag) = group.tags.first() else { // 绑定变量 Some
            return; // 返回结果
        }; // 结束代码块
        if self.group == index && self.tag == tag.id { // 条件判断
            return; // 返回结果
        } // 结束代码块
        self.group = index; // 赋值 self.group
        self.tag = tag.id.clone(); // 赋值 self.tag
        self.start_songs(); // 调用 start_songs
    } // 结束代码块

    pub fn select_tag(&mut self, tag_id: &str) { // 定义公开函数 select_tag
        if self.tag == tag_id && !self.songs.is_empty() { // 条件判断
            return; // 返回结果
        } // 结束代码块
        self.tag = tag_id.to_string(); // 赋值 self.tag
        if let Some(index) = self // 模式匹配条件分支
            .groups // 调用方法 groups
            .iter() // 调用方法 iter
            .position(|g| g.tags.iter().any(|t| t.id == tag_id)) // 调用方法 position
        { // 开始代码块
            self.group = index; // 赋值 self.group
        } // 结束代码块
        self.start_songs(); // 调用 start_songs
    } // 结束代码块

    /// 强制刷新当前分类（忽略缓存）。
    pub fn refresh(&mut self) { // 定义公开函数 refresh
        self.cache.clear(); // 执行语句
        self.categories_attempted = false; // 赋值 self.categories_attem...
        if !self.loading_categories && self.categories_rx.is_none() { // 条件判断
            self.start_categories(); // 调用 start_categories
        } // 结束代码块
        self.songs_attempted_tag = None; // 赋值 self.songs_attempted_tag
        self.start_songs(); // 调用 start_songs
    } // 结束代码块

    pub fn song_at(&self, index: usize) -> Option<Song> { // 定义公开函数 song_at
        self.songs.get(index).cloned() // 执行语句
    } // 结束代码块

    /// 请求解析并播放某首歌曲。
    pub fn start_play(&mut self, song: Song) { // 定义公开函数 start_play
        self.queue = if self.songs.iter().any(|item| item.same_as(&song)) { // 赋值 self.queue
            self.songs.clone() // 执行语句
        } else { // 否则分支
            vec![song.clone()] // 执行语句
        }; // 结束代码块
        self.pending_play = Some(song.clone()); // 赋值 self.pending_play
        self.play_error = None; // 赋值 self.play_error
        let (tx, rx) = mpsc::channel(); // 解构绑定变量
        std::thread::spawn(move || { // 字段/参数 std
            let result = resolve_play_url(&song) // 绑定变量 result
                .map(|url| (song.clone(), url)) // 映射转换值
                .map_err(|error| (song.clone(), error)); // 错误处理与转换
            let _ = tx.send(result); // 绑定变量 _
        }); // 结束代码块
        self.play_rx = Some(rx); // 赋值 self.play_rx
    } // 结束代码块

    /// 播放「全渠道搜歌」结果中的一首；队列就是当前搜索结果。
    pub fn start_search_play(&mut self, index: usize) -> Option<Song> { // 定义公开函数 start_search_play
        let song = self.search.results.get(index).cloned()?; // 绑定变量 song
        self.queue = self.search.results.clone(); // 赋值 self.queue
        self.pending_play = Some(song.clone()); // 赋值 self.pending_play
        self.play_error = None; // 赋值 self.play_error
        let (tx, rx) = mpsc::channel(); // 解构绑定变量
        let target = song.clone(); // 绑定变量 target
        std::thread::spawn(move || { // 字段/参数 std
            let result = resolve_play_url(&target) // 绑定变量 result
                .map(|url| (target.clone(), url)) // 映射转换值
                .map_err(|error| (target.clone(), error)); // 错误处理与转换
            let _ = tx.send(result); // 绑定变量 _
        }); // 结束代码块
        self.play_rx = Some(rx); // 赋值 self.play_rx
        Some(song) // 构造有值选项
    } // 结束代码块

    /// 手动关键词搜索（页首搜索框）。
    pub fn search_keyword(&mut self, keyword: &str) { // 定义公开函数 search_keyword
        self.search.keyword = keyword.trim().to_string(); // 赋值 self.search.keyword
        self.search.origin_title.clear(); // 执行语句
        self.start_search(); // 调用 start_search
    } // 结束代码块

    /// 单曲「全渠道搜歌」：用歌名 + 歌手作为搜索词。
    pub fn search_song(&mut self, song: &Song) { // 定义公开函数 search_song
        let keyword = if song.artist.is_empty() { // 绑定变量 keyword
            song.title.clone() // 执行语句
        } else { // 否则分支
            format!("{} {}", song.title, song.artist) // 格式化字符串
        }; // 结束代码块
        self.search.keyword = keyword; // 赋值 self.search.keyword
        self.search.origin_title = song.title.clone(); // 赋值 self.search.origin_title
        self.start_search(); // 调用 start_search
    } // 结束代码块

    pub fn close_search(&mut self) { // 定义公开函数 close_search
        self.search.open = false; // 赋值 self.search.open
        self.search.loading = false; // 赋值 self.search.loading
        self.search.error = None; // 赋值 self.search.error
        self.search.rx = None; // 赋值 self.search.rx
        self.search.seq = self.search.seq.wrapping_add(1); // 赋值 self.search.seq
    } // 结束代码块

    fn start_search(&mut self) { // 定义函数 start_search
        let keyword = self.search.keyword.trim().to_string(); // 绑定变量 keyword
        if keyword.is_empty() { // 条件判断
            return; // 返回结果
        } // 结束代码块
        self.search.open = true; // 赋值 self.search.open
        self.search.loading = true; // 赋值 self.search.loading
        self.search.error = None; // 赋值 self.search.error
        self.search.results.clear(); // 执行语句
        self.search.seq = self.search.seq.wrapping_add(1); // 赋值 self.search.seq
        let seq = self.search.seq; // 绑定变量 seq
        let (tx, rx) = mpsc::channel(); // 解构绑定变量
        std::thread::spawn(move || { // 字段/参数 std
            let _ = tx.send((seq, search_all_sources(&keyword))); // 绑定变量 _
        }); // 结束代码块
        self.search.rx = Some(rx); // 赋值 self.search.rx
    } // 结束代码块

    /// 播放器真正开始播放后调用，记录当前歌曲并固定队列。
    pub fn mark_playing(&mut self, song: Song) { // 定义公开函数 mark_playing
        self.current = Some(song); // 赋值 self.current
        self.pending_play = None; // 赋值 self.pending_play
        self.play_error = None; // 赋值 self.play_error
    } // 结束代码块

    /// 停止 / 切回本地播放时清空在线播放状态。
    pub fn clear_playback(&mut self) { // 定义公开函数 clear_playback
        self.current = None; // 赋值 self.current
        self.pending_play = None; // 赋值 self.pending_play
        self.play_error = None; // 赋值 self.play_error
        self.play_rx = None; // 赋值 self.play_rx
    } // 结束代码块

    /// 上一首 / 下一首的目标。
    pub fn step_target(&self, step: isize, repeat: bool) -> Option<Song> { // 定义公开函数 step_target
        let current = self.current.as_ref()?; // 绑定变量 current
        let index = self.queue.iter().position(|s| s.same_as(current)); // 绑定变量 index
        let target = // 绑定变量 target
            crate::media::next_index(self.queue.len(), index, step, repeat)?; // 字段/参数 crate
        self.queue.get(target).cloned() // 执行语句
    } // 结束代码块

    /// 每帧轮询后台线程。
    pub fn poll(&mut self) -> Vec<Event> { // 定义公开函数 poll
        let mut events = Vec::new(); // 声明可变变量 events

        if let Some(rx) = self.categories_rx.take() { // 模式匹配条件分支
            match rx.try_recv() { // 模式匹配分支
                Ok(Ok(mut groups)) => { // 返回成功结果
                    self.loading_categories = false; // 赋值 self.loading_categories
                    groups.retain(|g| !g.tags.is_empty()); // 执行语句
                    let mut merged = synthetic_groups(); // 声明可变变量 merged
                    merged.extend(groups); // 执行语句
                    self.groups = merged; // 赋值 self.groups
                    self.error = None; // 赋值 self.error
                    if self.group >= self.groups.len() { // 条件判断
                        self.group = 0; // 赋值 self.group
                    } // 结束代码块
                    events.push(Event::CategoriesLoaded); // 执行语句
                } // 结束代码块
                Ok(Err(error)) => { // 返回成功结果
                    self.loading_categories = false; // 赋值 self.loading_categories
                    self.error = Some(error); // 赋值 self.error
                } // 结束代码块
                Err(TryRecvError::Empty) => self.categories_rx = Some(rx), // 返回错误结果
                Err(TryRecvError::Disconnected) => { // 返回错误结果
                    self.loading_categories = false; // 赋值 self.loading_categories
                    self.error = Some("音乐库分类加载线程已退出".to_string()); // 赋值 self.error
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块

        if let Some(rx) = self.songs_rx.take() { // 模式匹配条件分支
            let mut keep = true; // 声明可变变量 keep
            match rx.try_recv() { // 模式匹配分支
                Ok(Ok((tag, data))) => { // 返回成功结果
                    if tag == self.tag { // 条件判断
                        self.loading_songs = false; // 赋值 self.loading_songs
                        self.songs = data.songs.clone(); // 赋值 self.songs
                        self.info = category_info(&tag, &data); // 赋值 self.info
                        self.error = None; // 赋值 self.error
                        self.last_loaded = Some(data); // 赋值 self.last_loaded
                    } // 结束代码块
                } // 结束代码块
                Ok(Err(error)) => { // 返回成功结果
                    keep = false; // 赋值 keep
                    self.loading_songs = false; // 赋值 self.loading_songs
                    self.refining = false; // 赋值 self.refining
                    self.error = Some(error); // 赋值 self.error
                } // 结束代码块
                Err(TryRecvError::Empty) => {} // 返回错误结果
                Err(TryRecvError::Disconnected) => { // 返回错误结果
                    keep = false; // 赋值 keep
                    self.loading_songs = false; // 赋值 self.loading_songs
                    self.refining = false; // 赋值 self.refining
                    if self.songs_attempted_tag.as_deref() == Some(self.tag.as_str()) { // 条件判断
                        if let Some(data) = self.last_loaded.take() { // 模式匹配条件分支
                            self.cache.insert(self.tag.clone(), data); // 执行语句
                        } else if self.songs.is_empty() { // 否则若满足条件
                            self.error = Some("音乐库歌曲加载线程已退出".to_string()); // 赋值 self.error
                        } // 结束代码块
                        events.push(Event::SongsLoaded); // 执行语句
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块
            if keep { // 条件判断
                self.songs_rx = Some(rx); // 赋值 self.songs_rx
            } // 结束代码块
        } // 结束代码块

        if let Some(rx) = self.search.rx.take() { // 模式匹配条件分支
            match rx.try_recv() { // 模式匹配分支
                Ok((seq, Ok(results))) => { // 返回成功结果
                    if seq == self.search.seq { // 条件判断
                        self.search.results = results; // 赋值 self.search.results
                        self.search.loading = false; // 赋值 self.search.loading
                        self.search.error = None; // 赋值 self.search.error
                        events.push(Event::SearchLoaded { // 执行语句
                            count: self.search.results.len(), // 字段/参数 count
                        }); // 结束代码块
                    } // 结束代码块
                } // 结束代码块
                Ok((seq, Err(error))) => { // 返回成功结果
                    if seq == self.search.seq { // 条件判断
                        self.search.loading = false; // 赋值 self.search.loading
                        self.search.error = Some(error.clone()); // 赋值 self.search.error
                        events.push(Event::SearchFailed { error }); // 执行语句
                    } // 结束代码块
                } // 结束代码块
                Err(TryRecvError::Empty) => self.search.rx = Some(rx), // 返回错误结果
                Err(TryRecvError::Disconnected) => { // 返回错误结果
                    self.search.loading = false; // 赋值 self.search.loading
                    self.search.error = Some("搜歌线程已退出".to_string()); // 赋值 self.search.error
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块

        if let Some(rx) = self.play_rx.take() { // 模式匹配条件分支
            match rx.try_recv() { // 模式匹配分支
                Ok(Ok((song, url))) => { // 返回成功结果
                    self.pending_play = None; // 赋值 self.pending_play
                    events.push(Event::PlayReady { song, url }); // 执行语句
                } // 结束代码块
                Ok(Err((song, error))) => { // 返回成功结果
                    self.pending_play = None; // 赋值 self.pending_play
                    self.play_error = Some(error.clone()); // 赋值 self.play_error
                    events.push(Event::PlayFailed { song, error }); // 执行语句
                } // 结束代码块
                Err(TryRecvError::Empty) => self.play_rx = Some(rx), // 返回错误结果
                Err(TryRecvError::Disconnected) => { // 返回错误结果
                    self.pending_play = None; // 赋值 self.pending_play
                    self.play_error = Some("播放地址解析线程已退出".to_string()); // 赋值 self.play_error
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块

        events // 执行语句
    } // 结束代码块

    fn start_categories(&mut self) { // 定义函数 start_categories
        self.categories_attempted = true; // 赋值 self.categories_attem...
        self.loading_categories = true; // 赋值 self.loading_categories
        self.error = None; // 赋值 self.error
        let (tx, rx) = mpsc::channel(); // 解构绑定变量
        std::thread::spawn(move || { // 字段/参数 std
            let _ = tx.send(fetch_categories()); // 绑定变量 _
        }); // 结束代码块
        self.categories_rx = Some(rx); // 赋值 self.categories_rx
    } // 结束代码块

    fn start_songs(&mut self) { // 定义函数 start_songs
        self.error = None; // 赋值 self.error
        let tag = self.tag.clone(); // 绑定变量 tag
        self.songs_attempted_tag = Some(tag.clone()); // 赋值 self.songs_attempted_tag
        if let Some(cached) = self.cache.get(&tag).cloned() { // 模式匹配条件分支
            self.songs = cached.songs.clone(); // 赋值 self.songs
            self.info = category_info(&tag, &cached); // 赋值 self.info
            self.loading_songs = false; // 赋值 self.loading_songs
            self.refining = false; // 赋值 self.refining
            self.songs_rx = None; // 赋值 self.songs_rx
            return; // 返回结果
        } // 结束代码块
        self.loading_songs = true; // 赋值 self.loading_songs
        self.refining = true; // 赋值 self.refining
        self.last_loaded = None; // 赋值 self.last_loaded
        self.songs.clear(); // 执行语句
        let (tx, rx) = mpsc::channel(); // 解构绑定变量
        let worker_tag = tag.clone(); // 绑定变量 worker_tag
        std::thread::spawn(move || match worker_tag.as_str() { // 字段/参数 std
            ALL_RECOMMEND_TAG => stream_all_sources(&worker_tag, TagFlavor::Recommend, &tx), // 匹配分支处理
            ALL_NEW_TAG => stream_all_sources(&worker_tag, TagFlavor::New, &tx), // 匹配分支处理
            _ => { // 匹配分支处理
                let result = // 绑定变量 result
                    fetch_migu_category_songs(&worker_tag).map(|data| (worker_tag.clone(), data)); // 调用 fetch_migu_category_songs
                let _ = tx.send(result); // 绑定变量 _
            } // 结束代码块
        }); // 结束代码块
        self.songs_rx = Some(rx); // 赋值 self.songs_rx
    } // 结束代码块
} // 结束代码块

/// 综合分类：所有渠道合并后的推荐 / 新歌。
fn synthetic_groups() -> Vec<TagGroup> { // 定义函数 synthetic_groups
    vec![TagGroup { // 执行语句
        name: "综合".to_string(), // 字段/参数 name
        tags: vec![ // 字段/参数 tags
            Tag { // 构造或分支 Tag
                name: "推荐".to_string(), // 字段/参数 name
                id: ALL_RECOMMEND_TAG.to_string(), // 字段/参数 id
            }, // 结束代码块
            Tag { // 构造或分支 Tag
                name: "新歌".to_string(), // 字段/参数 name
                id: ALL_NEW_TAG.to_string(), // 字段/参数 id
            }, // 结束代码块
        ], // 结束代码块
    }] // 执行语句
} // 结束代码块

fn category_info(tag: &str, data: &CategorySongs) -> String { // 定义函数 category_info
    if tag == ALL_RECOMMEND_TAG || tag == ALL_NEW_TAG { // 条件判断
        format!( // 格式化字符串
            "已聚合所有渠道的 {} 首候选歌曲，保留 {} 首可免费完整收听", // 执行语句
            data.candidates, // 执行语句
            data.songs.len() // 执行语句
        ) // 结束代码块
    } else { // 否则分支
        format!( // 格式化字符串
            "已检查 {} 首候选歌曲，保留 {} 首可免费完整收听", // 执行语句
            data.candidates, // 执行语句
            data.songs.len() // 执行语句
        ) // 结束代码块
    } // 结束代码块
} // 结束代码块

fn fetch_categories() -> Result<Vec<TagGroup>, String> { // 定义函数 fetch_categories
    let value = api_get_json("/pc/v1.0/template/musiclistplaza-taglist/release", &[])?; // 绑定变量 value
    let data = value // 绑定变量 data
        .get("data") // 调用方法 get
        .and_then(|v| v.as_array()) // 映射转换值
        .ok_or_else(|| "音乐库分类数据为空".to_string())?; // 错误处理与转换
    let mut groups = Vec::new(); // 声明可变变量 groups
    for group in data { // 遍历循环
        let name = group // 绑定变量 name
            .pointer("/header/title") // 调用方法 pointer
            .and_then(|v| v.as_str()) // 映射转换值
            .unwrap_or("分类") // 调用方法 unwrap_or
            .to_string(); // 类型/字符串转换
        let mut tags = Vec::new(); // 声明可变变量 tags
        if let Some(items) = group.get("content").and_then(|v| v.as_array()) { // 模式匹配条件分支
            for item in items { // 遍历循环
                let Some(texts) = item.get("texts").and_then(|v| v.as_array()) else { // 绑定变量 Some
                    continue; // 跳过本轮继续循环
                }; // 结束代码块
                let Some(tag_name) = texts.first().and_then(|v| v.as_str()) else { // 绑定变量 Some
                    continue; // 跳过本轮继续循环
                }; // 结束代码块
                let Some(tag_id) = texts.get(1).and_then(|v| v.as_str()) else { // 绑定变量 Some
                    continue; // 跳过本轮继续循环
                }; // 结束代码块
                if !tag_id.is_empty() { // 条件判断
                    tags.push(Tag { // 执行语句
                        name: tag_name.to_string(), // 字段/参数 name
                        id: tag_id.to_string(), // 字段/参数 id
                    }); // 结束代码块
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        if !tags.is_empty() { // 条件判断
            groups.push(TagGroup { name, tags }); // 执行语句
        } // 结束代码块
    } // 结束代码块
    if groups.is_empty() { // 条件判断
        return Err("音乐库分类数据为空".to_string()); // 返回结果
    } // 结束代码块
    Ok(groups) // 返回成功结果
} // 结束代码块

#[derive(Clone, Copy)] // 派生常用特征实现
enum TagFlavor { // 定义枚举 TagFlavor
    Recommend, // 构造或分支 Recommend
    New, // 构造或分支 New
} // 结束代码块

type SongsSender = Sender<Result<(String, CategorySongs), String>>; // 定义类型别名 SongsSender
type BatchSender = Sender<(Provider, Result<CategorySongs, String>)>; // 定义类型别名 BatchSender

/// 同时请求三个渠道，并把结果增量推送给 UI：每个渠道一完成就先把当前的合并
/// 列表发出去，界面不用等最慢的渠道。歌曲宝详情页较慢，先发列表页曲目、
/// 后台补全封面与时长后再发一次。任一渠道失败不影响其它渠道；全部失败才报错。
fn stream_all_sources(tag: &str, flavor: TagFlavor, tx: &SongsSender) { // 定义函数 stream_all_sources
    let meto_tag = match flavor { // 绑定变量 meto_tag
        TagFlavor::Recommend => METO_HOT_TAG, // 匹配分支处理
        TagFlavor::New => METO_NEW_TAG, // 匹配分支处理
    }; // 结束代码块
    let gequbao_tag = match flavor { // 绑定变量 gequbao_tag
        TagFlavor::Recommend => GEQUBAO_HOT_TAG, // 匹配分支处理
        TagFlavor::New => GEQUBAO_NEW_TAG, // 匹配分支处理
    }; // 结束代码块
    let mut batches: Vec<(Provider, CategorySongs)> = Vec::new(); // 声明可变变量 batches
    let mut errors: Vec<String> = Vec::new(); // 声明可变变量 errors
    std::thread::scope(|scope| { // 字段/参数 std
        let (batch_tx, batch_rx) = mpsc::channel(); // 解构绑定变量
        { // 开始代码块
            let batch_tx = batch_tx.clone(); // 绑定变量 batch_tx
            scope.spawn(move || { // 执行语句
                send_batch( // 调用 send_batch
                    batch_tx, // 传入或列举 batch_tx
                    Provider::Migu, // 执行语句
                    fetch_migu_category_songs(NEW_SONGS_TAG), // 调用 fetch_migu_category_songs
                ); // 执行语句
            }); // 结束代码块
        } // 结束代码块
        { // 开始代码块
            let batch_tx = batch_tx.clone(); // 绑定变量 batch_tx
            scope.spawn(move || { // 执行语句
                send_batch(batch_tx, Provider::Meto, fetch_meto_songs(meto_tag)); // 调用 send_batch
            }); // 结束代码块
        } // 结束代码块
        { // 开始代码块
            let batch_tx = batch_tx.clone(); // 绑定变量 batch_tx
            scope.spawn(move || match fetch_gequbao_songs_raw(gequbao_tag) { // 执行语句
                Ok(raw) => { // 返回成功结果
                    let _ = batch_tx.send((Provider::Gequbao, Ok(raw.clone()))); // 绑定变量 _
                    let mut enriched = raw; // 声明可变变量 enriched
                    hydrate_gequbao_details(&mut enriched.songs); // 调用 hydrate_gequbao_details
                    let _ = batch_tx.send((Provider::Gequbao, Ok(enriched))); // 绑定变量 _
                } // 结束代码块
                Err(error) => { // 返回错误结果
                    let _ = batch_tx.send((Provider::Gequbao, Err(error))); // 绑定变量 _
                } // 结束代码块
            }); // 结束代码块
        } // 结束代码块
        drop(batch_tx); // 调用 drop
        while let Ok((provider, result)) = batch_rx.recv() { // 模式匹配循环
            match result { // 模式匹配分支
                Ok(data) => { // 返回成功结果
                    batches.retain(|(existing, _)| *existing != provider); // 执行语句
                    batches.push((provider, data)); // 执行语句
                    let merged = merge_source_batches(&batches); // 绑定变量 merged
                    let _ = tx.send(Ok((tag.to_string(), merged))); // 绑定变量 _
                } // 结束代码块
                Err(error) => errors.push(format!("{}：{error}", provider.label())), // 返回错误结果
            } // 结束代码块
        } // 结束代码块
    }); // 结束代码块
    if batches.is_empty() { // 条件判断
        let message = if errors.is_empty() { // 绑定变量 message
            "所有音乐渠道都没有返回歌曲".to_string() // 执行语句
        } else { // 否则分支
            errors.join("；") // 执行语句
        }; // 结束代码块
        let _ = tx.send(Err(message)); // 绑定变量 _
    } // 结束代码块
} // 结束代码块

fn send_batch(tx: BatchSender, provider: Provider, result: Result<CategorySongs, String>) { // 定义函数 send_batch
    let _ = tx.send((provider, result)); // 绑定变量 _
} // 结束代码块

/// 按稳定渠道顺序合并已完成渠道的歌曲：同歌名 + 同歌手的跨渠道版本只保留
/// 先到的，随后按歌名排序；候选数与已检查歌单数累加。
fn merge_source_batches(batches: &[(Provider, CategorySongs)]) -> CategorySongs { // 定义函数 merge_source_batches
    let candidates = batches.iter().map(|(_, data)| data.candidates).sum(); // 绑定变量 candidates
    let playlists = batches.iter().map(|(_, data)| data.playlists).sum(); // 绑定变量 playlists
    let mut songs = Vec::new(); // 声明可变变量 songs
    let mut seen = HashSet::new(); // 声明可变变量 seen
    for provider in PROVIDERS { // 遍历循环
        if let Some((_, data)) = batches.iter().find(|(p, _)| *p == provider) { // 模式匹配条件分支
            for song in &data.songs { // 遍历循环
                if seen.insert(dedupe_key(song)) { // 条件判断
                    songs.push(song.clone()); // 执行语句
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
    songs.sort_by(|a, b| a.title.cmp(&b.title)); // 执行语句
    CategorySongs { // 构造或分支 CategorySongs
        songs, // 传入或列举 songs
        candidates, // 传入或列举 candidates
        playlists, // 传入或列举 playlists
    } // 结束代码块
} // 结束代码块

/// 跨渠道去重键：忽略大小写、空白、标点以及括号里的版本说明。
fn dedupe_key(song: &Song) -> String { // 定义函数 dedupe_key
    let title = normalize_key(&strip_brackets(&song.title)); // 绑定变量 title
    let artist = song // 绑定变量 artist
        .artist // 调用方法 artist
        .split(|ch| ch == '/' || ch == '&' || ch == '、' || ch == ',') // 调用方法 split
        .next() // 调用方法 next
        .map(normalize_key) // 映射转换值
        .unwrap_or_default(); // 调用方法 unwrap_or_default
    format!("{title}|{artist}") // 格式化字符串
} // 结束代码块

fn strip_brackets(text: &str) -> String { // 定义函数 strip_brackets
    let mut out = String::with_capacity(text.len()); // 声明可变变量 out
    let mut depth = 0u32; // 声明可变变量 depth
    for ch in text.chars() { // 遍历循环
        match ch { // 模式匹配分支
            '(' | '（' | '[' | '【' => depth += 1, // 匹配分支处理
            ')' | '）' | ']' | '】' => depth = depth.saturating_sub(1), // 匹配分支处理
            _ if depth == 0 => out.push(ch), // 匹配分支处理
            _ => {} // 匹配分支处理
        } // 结束代码块
    } // 结束代码块
    out // 执行语句
} // 结束代码块

fn normalize_key(text: &str) -> String { // 定义函数 normalize_key
    text.chars() // 执行语句
        .filter(|ch| ch.is_alphanumeric() || is_cjk(*ch)) // 按条件过滤
        .flat_map(|ch| ch.to_lowercase()) // 调用方法 flat_map
        .collect() // 收集为集合
} // 结束代码块

fn is_cjk(ch: char) -> bool { // 定义函数 is_cjk
    matches!( // 执行语句
        ch as u32, // 执行语句
        0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF // 执行语句
    ) // 结束代码块
} // 结束代码块

fn fetch_migu_category_songs(tag: &str) -> Result<CategorySongs, String> { // 定义函数 fetch_migu_category_songs
    if tag == NEW_SONGS_TAG { // 条件判断
        let songs = fetch_new_songs()?; // 绑定变量 songs
        let candidates = songs.len(); // 绑定变量 candidates
        let songs = filter_free_songs(songs)?; // 绑定变量 songs
        return Ok(CategorySongs { // 返回结果
            songs, // 传入或列举 songs
            candidates, // 传入或列举 candidates
            playlists: 1, // 字段/参数 playlists
        }); // 结束代码块
    } // 结束代码块

    let playlists = fetch_playlist_ids(tag)?; // 绑定变量 playlists
    let mut songs = Vec::new(); // 声明可变变量 songs
    let mut seen = std::collections::HashSet::new(); // 声明可变变量 seen
    let mut used = 0usize; // 声明可变变量 used
    for playlist_id in playlists.into_iter().take(PLAYLISTS_PER_TAG) { // 遍历循环
        used += 1; // 执行语句
        for song in fetch_playlist_songs(&playlist_id)? { // 遍历循环
            if seen.insert(song.id.clone()) { // 条件判断
                songs.push(song); // 执行语句
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
    let candidates = songs.len(); // 绑定变量 candidates
    let songs = filter_free_songs(songs)?; // 绑定变量 songs
    Ok(CategorySongs { // 返回成功结果
        songs, // 传入或列举 songs
        candidates, // 传入或列举 candidates
        playlists: used, // 字段/参数 playlists
    }) // 结束代码块
} // 结束代码块

fn fetch_new_songs() -> Result<Vec<Song>, String> { // 定义函数 fetch_new_songs
    let value = api_get_json( // 绑定变量 value
        "/pc/column/column-info/v1.0", // 执行语句
        &[("columnId", NEW_SONGS_COLUMN)], // 执行语句
    )?; // 错误向上传播
    let contents = value // 绑定变量 contents
        .pointer("/columnInfo/contents") // 调用方法 pointer
        .and_then(|v| v.as_array()) // 映射转换值
        .ok_or_else(|| "新歌速递数据为空".to_string())?; // 错误处理与转换
    let mut songs = Vec::new(); // 声明可变变量 songs
    for item in contents { // 遍历循环
        let Some(object) = item.get("objectInfo") else { // 绑定变量 Some
            continue; // 跳过本轮继续循环
        }; // 结束代码块
        if let Some(song) = song_from_column(object) { // 模式匹配条件分支
            songs.push(song); // 执行语句
        } // 结束代码块
        if songs.len() >= MAX_SONGS { // 条件判断
            break; // 跳出循环
        } // 结束代码块
    } // 结束代码块
    if songs.is_empty() { // 条件判断
        return Err("新歌速递暂时没有歌曲".to_string()); // 返回结果
    } // 结束代码块
    Ok(songs) // 返回成功结果
} // 结束代码块

fn fetch_playlist_ids(tag: &str) -> Result<Vec<String>, String> { // 定义函数 fetch_playlist_ids
    let mut ids = Vec::new(); // 声明可变变量 ids
    let mut seen = std::collections::HashSet::new(); // 声明可变变量 seen
    for page in 1..=2 { // 遍历循环
        let page_text = page.to_string(); // 绑定变量 page_text
        let value = api_get_json( // 绑定变量 value
            "/pc/v1.0/template/musiclistplaza-listbytag/release", // 执行语句
            &[ // 执行语句
                ("tagId", tag), // 执行语句
                ("pageNumber", &page_text), // 执行语句
                ("templateVersion", "2"), // 执行语句
            ], // 结束代码块
        )?; // 错误向上传播
        let Some(items) = value // 绑定变量 Some
            .pointer("/data/contentItemList") // 调用方法 pointer
            .and_then(|v| v.as_array()) // 映射转换值
        else { // 否则分支
            continue; // 跳过本轮继续循环
        }; // 结束代码块
        for item in items { // 遍历循环
            let Some(cells) = item.get("itemList").and_then(|v| v.as_array()) else { // 绑定变量 Some
                continue; // 跳过本轮继续循环
            }; // 结束代码块
            for cell in cells { // 遍历循环
                let id = cell // 绑定变量 id
                    .pointer("/logEvent/contentId") // 调用方法 pointer
                    .and_then(|v| v.as_str()) // 映射转换值
                    .or_else(|| { // 调用方法 or_else
                        cell.get("actionUrl") // 执行语句
                            .and_then(|v| v.as_str()) // 映射转换值
                            .and_then(playlist_id_from_action) // 映射转换值
                    }); // 结束代码块
                if let Some(id) = id { // 模式匹配条件分支
                    if !id.is_empty() && seen.insert(id.to_string()) { // 条件判断
                        ids.push(id.to_string()); // 执行语句
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
        if ids.len() >= PLAYLISTS_PER_TAG * 2 { // 条件判断
            break; // 跳出循环
        } // 结束代码块
    } // 结束代码块
    if ids.is_empty() { // 条件判断
        return Err("这个分类下暂时没有可用歌单".to_string()); // 返回结果
    } // 结束代码块
    Ok(ids) // 返回成功结果
} // 结束代码块

fn playlist_id_from_action(action: &str) -> Option<&str> { // 定义函数 playlist_id_from_action
    let query = action.split_once("id=")?.1; // 绑定变量 query
    query.split('&').next() // 执行语句
} // 结束代码块

fn fetch_playlist_songs(playlist_id: &str) -> Result<Vec<Song>, String> { // 定义函数 fetch_playlist_songs
    let value = api_get_json( // 绑定变量 value
        "/MIGUM3.0/resource/playlist/song/v2.0", // 执行语句
        &[ // 执行语句
            ("playlistId", playlist_id), // 执行语句
            ("pageNo", "1"), // 执行语句
            ("pageSize", PLAY_COUNT_PER_PLAYLIST), // 执行语句
        ], // 结束代码块
    )?; // 错误向上传播
    let Some(list) = value.pointer("/data/songList").and_then(|v| v.as_array()) else { // 绑定变量 Some
        return Ok(Vec::new()); // 返回结果
    }; // 结束代码块
    let mut songs = Vec::new(); // 声明可变变量 songs
    for item in list { // 遍历循环
        if let Some(song) = song_from_playlist(item) { // 模式匹配条件分支
            songs.push(song); // 执行语句
        } // 结束代码块
    } // 结束代码块
    Ok(songs) // 返回成功结果
} // 结束代码块

// ---------------------------------------------------------------------------
// 米兔音乐（qqmp3.vip）
// ---------------------------------------------------------------------------

fn fetch_meto_songs(tag: &str) -> Result<CategorySongs, String> { // 定义函数 fetch_meto_songs
    let url = match tag { // 绑定变量 url
        METO_NEW_TAG => format!("{QQMP3_BASE}/api/songs.php?type=new"), // 匹配分支处理
        METO_RAND_TAG => format!("{QQMP3_BASE}/api/songs.php?type=rand"), // 匹配分支处理
        _ => format!("{QQMP3_BASE}/api/songs.php"), // 匹配分支处理
    }; // 结束代码块
    let value = get_json_url(&url, THIRD_PARTY_HEADERS, Some(QQMP3_BASE))?; // 绑定变量 value
    let code = value.get("code").and_then(|v| v.as_i64()).unwrap_or(0); // 绑定变量 code
    if code != 200 { // 条件判断
        let message = value // 绑定变量 message
            .get("message") // 调用方法 get
            .and_then(|v| v.as_str()) // 映射转换值
            .unwrap_or("未知错误"); // 调用方法 unwrap_or
        return Err(format!("米兔音乐返回错误：{message}")); // 返回结果
    } // 结束代码块
    let data = value // 绑定变量 data
        .get("data") // 调用方法 get
        .and_then(|v| v.as_array()) // 映射转换值
        .ok_or_else(|| "米兔音乐歌曲列表为空".to_string())?; // 错误处理与转换
    let mut songs = Vec::new(); // 声明可变变量 songs
    let mut seen = HashSet::new(); // 声明可变变量 seen
    for item in data { // 遍历循环
        let Some(song) = song_from_meto(item) else { // 绑定变量 Some
            continue; // 跳过本轮继续循环
        }; // 结束代码块
        if seen.insert(song.id.clone()) { // 条件判断
            songs.push(song); // 执行语句
        } // 结束代码块
        if songs.len() >= 120 { // 条件判断
            break; // 跳出循环
        } // 结束代码块
    } // 结束代码块
    if songs.is_empty() { // 条件判断
        return Err("米兔音乐暂时没有可用歌曲".to_string()); // 返回结果
    } // 结束代码块
    let candidates = songs.len(); // 绑定变量 candidates
    Ok(CategorySongs { // 返回成功结果
        songs, // 传入或列举 songs
        candidates, // 传入或列举 candidates
        playlists: 1, // 字段/参数 playlists
    }) // 结束代码块
} // 结束代码块

fn song_from_meto(item: &serde_json::Value) -> Option<Song> { // 定义函数 song_from_meto
    let id = item.get("rid")?.as_str()?.trim().to_string(); // 绑定变量 id
    let title = item.get("name")?.as_str()?.trim().to_string(); // 绑定变量 title
    if id.is_empty() || title.is_empty() { // 条件判断
        return None; // 返回结果
    } // 结束代码块
    let artist = item // 绑定变量 artist
        .get("artist") // 调用方法 get
        .and_then(|v| v.as_str()) // 映射转换值
        .unwrap_or_default() // 调用方法 unwrap_or_default
        .trim() // 调用方法 trim
        .to_string(); // 类型/字符串转换
    let cover = item // 绑定变量 cover
        .get("pic") // 调用方法 get
        .and_then(|v| v.as_str()) // 映射转换值
        .unwrap_or_default() // 调用方法 unwrap_or_default
        .trim() // 调用方法 trim
        .to_string(); // 类型/字符串转换
    Some(Song { // 构造有值选项
        provider: Provider::Meto, // 字段/参数 provider
        id, // 传入或列举 id
        song_id: String::new(), // 字段/参数 song_id
        copyright_id: String::new(), // 字段/参数 copyright_id
        title, // 传入或列举 title
        artist, // 传入或列举 artist
        album: String::new(), // 字段/参数 album
        duration: 0, // 字段/参数 duration
        cover, // 传入或列举 cover
        page: String::new(), // 字段/参数 page
    }) // 结束代码块
} // 结束代码块

fn resolve_meto_url(song: &Song) -> Result<String, String> { // 定义函数 resolve_meto_url
    let url = format!( // 绑定变量 url
        "{QQMP3_BASE}/api/kw.php?rid={}&type=json&level=exhigh&lrc=true", // 执行语句
        song.id // 执行语句
    ); // 执行语句
    let value = get_json_url(&url, THIRD_PARTY_HEADERS, Some(QQMP3_BASE))?; // 绑定变量 value
    let code = value.get("code").and_then(|v| v.as_i64()).unwrap_or(0); // 绑定变量 code
    if code != 200 { // 条件判断
        let message = value // 绑定变量 message
            .get("msg") // 调用方法 get
            .and_then(|v| v.as_str()) // 映射转换值
            .unwrap_or("该歌曲暂时无法免费播放"); // 调用方法 unwrap_or
        return Err(format!("米兔音乐：{message}")); // 返回结果
    } // 结束代码块
    let url = value // 绑定变量 url
        .pointer("/data/url") // 调用方法 pointer
        .and_then(|v| v.as_str()) // 映射转换值
        .unwrap_or_default() // 调用方法 unwrap_or_default
        .trim(); // 调用方法 trim
    if url.is_empty() { // 条件判断
        return Err("米兔音乐没有返回可用的播放地址".to_string()); // 返回结果
    } // 结束代码块
    Ok(url.to_string()) // 返回成功结果
} // 结束代码块

// ---------------------------------------------------------------------------
// 歌曲宝（gequbao.com）
// ---------------------------------------------------------------------------

fn gequbao_agent() -> ureq::Agent { // 定义函数 gequbao_agent
    static AGENT: OnceLock<ureq::Agent> = OnceLock::new(); // 定义静态变量 AGENT
    AGENT // 执行语句
        .get_or_init(|| { // 调用方法 get_or_init
            ureq::AgentBuilder::new() // 字段/参数 ureq
                .timeout_connect(Duration::from_secs(12)) // 调用方法 timeout_connect
                .timeout(Duration::from_secs(30)) // 调用方法 timeout
                .user_agent(THIRD_PARTY_HEADERS[0].1) // 调用方法 user_agent
                .build() // 调用方法 build
        }) // 结束代码块
        .clone() // 克隆数据
} // 结束代码块

/// 歌曲宝需要先访问首页取得会话 Cookie，后续搜索 / 详情 / 播放接口才稳定。
fn gequbao_warm(agent: &ureq::Agent) -> Result<(), String> { // 定义函数 gequbao_warm
    static WARMED: OnceLock<()> = OnceLock::new(); // 定义静态变量 WARMED
    if WARMED.get().is_some() { // 条件判断
        return Ok(()); // 返回结果
    } // 结束代码块
    let result = agent // 绑定变量 result
        .get(GEQUBAO_BASE) // 调用方法 get
        .set("User-Agent", THIRD_PARTY_HEADERS[0].1) // 调用方法 set
        .set( // 调用方法 set
            "Accept", // 执行语句
            "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8", // 执行语句
        ) // 结束代码块
        .set("Accept-Language", "zh-CN,zh;q=0.9,en;q=0.8") // 调用方法 set
        .call() // 调用方法 call
        .map(|_| ()) // 映射转换值
        .map_err(|error| format!("连接歌曲宝失败：{error}")); // 错误处理与转换
    if result.is_ok() { // 条件判断
        let _ = WARMED.set(()); // 绑定变量 _
    } // 结束代码块
    result // 执行语句
} // 结束代码块

fn gequbao_get(url: &str, referer: &str) -> Result<String, String> { // 定义函数 gequbao_get
    let agent = gequbao_agent(); // 绑定变量 agent
    gequbao_warm(&agent)?; // 调用 gequbao_warm
    let response = agent // 绑定变量 response
        .get(url) // 调用方法 get
        .set("User-Agent", THIRD_PARTY_HEADERS[0].1) // 调用方法 set
        .set("Referer", referer) // 调用方法 set
        .set( // 调用方法 set
            "Accept", // 执行语句
            "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8", // 执行语句
        ) // 结束代码块
        .set("Accept-Language", "zh-CN,zh;q=0.9,en;q=0.8") // 调用方法 set
        .call() // 调用方法 call
        .map_err(|error| format!("歌曲宝请求失败：{error}"))?; // 错误处理与转换
    response // 执行语句
        .into_string() // 调用方法 into_string
        .map_err(|error| format!("读取歌曲宝响应失败：{error}")) // 错误处理与转换
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
fn fetch_gequbao_songs(tag: &str) -> Result<CategorySongs, String> { // 定义函数 fetch_gequbao_songs
    let mut data = fetch_gequbao_songs_raw(tag)?; // 声明可变变量 data
    hydrate_gequbao_details(&mut data.songs); // 调用 hydrate_gequbao_details
    Ok(data) // 返回成功结果
} // 结束代码块

/// 只抓歌曲宝列表页、不逐个请求详情页：聚合推荐 / 新歌先用它尽快展示歌曲，
/// 封面与时长随后由详情补全批次跟进。
fn fetch_gequbao_songs_raw(tag: &str) -> Result<CategorySongs, String> { // 定义函数 fetch_gequbao_songs_raw
    let path = if tag == GEQUBAO_NEW_TAG { // 绑定变量 path
        "/" // 执行语句
    } else { // 否则分支
        "/hot-music" // 执行语句
    }; // 结束代码块
    let html = gequbao_get(&format!("{GEQUBAO_BASE}{path}"), GEQUBAO_BASE)?; // 绑定变量 html
    let mut songs = parse_gequbao_list(&html); // 声明可变变量 songs
    if songs.is_empty() { // 条件判断
        return Err("歌曲宝暂时没有可用歌曲".to_string()); // 返回结果
    } // 结束代码块
    songs.truncate(40); // 执行语句
    let candidates = songs.len(); // 绑定变量 candidates
    Ok(CategorySongs { // 返回成功结果
        songs, // 传入或列举 songs
        candidates, // 传入或列举 candidates
        playlists: 1, // 字段/参数 playlists
    }) // 结束代码块
} // 结束代码块

/// 从歌曲宝列表页提取 `/music/{id}` 链接；标题属性格式为「歌曲 - 歌手」。
fn parse_gequbao_list(html: &str) -> Vec<Song> { // 定义函数 parse_gequbao_list
    let mut songs = Vec::new(); // 声明可变变量 songs
    let mut seen = HashSet::new(); // 声明可变变量 seen
    for chunk in html.split("<a ").skip(1) { // 遍历循环
        let Some(end) = chunk.find('>') else { // 绑定变量 Some
            continue; // 跳过本轮继续循环
        }; // 结束代码块
        let tag = &chunk[..end]; // 绑定变量 tag
        let Some(href) = html_attr(tag, "href") else { // 绑定变量 Some
            continue; // 跳过本轮继续循环
        }; // 结束代码块
        let Some(id) = href.strip_prefix("/music/") else { // 绑定变量 Some
            continue; // 跳过本轮继续循环
        }; // 结束代码块
        if id.is_empty() || !id.chars().all(|c| c.is_ascii_digit()) { // 条件判断
            continue; // 跳过本轮继续循环
        } // 结束代码块
        let Some(title) = html_attr(tag, "title") else { // 绑定变量 Some
            continue; // 跳过本轮继续循环
        }; // 结束代码块
        if title == "下载/播放" || !title.contains(" - ") { // 条件判断
            continue; // 跳过本轮继续循环
        } // 结束代码块
        let title = html_unescape(&title); // 绑定变量 title
        let Some((song_title, artist)) = title.rsplit_once(" - ") else { // 绑定变量 Some
            continue; // 跳过本轮继续循环
        }; // 结束代码块
        if !seen.insert(id.to_string()) { // 条件判断
            continue; // 跳过本轮继续循环
        } // 结束代码块
        songs.push(Song { // 执行语句
            provider: Provider::Gequbao, // 字段/参数 provider
            id: id.to_string(), // 字段/参数 id
            song_id: String::new(), // 字段/参数 song_id
            copyright_id: String::new(), // 字段/参数 copyright_id
            title: song_title.trim().to_string(), // 字段/参数 title
            artist: artist.trim().to_string(), // 字段/参数 artist
            album: String::new(), // 字段/参数 album
            duration: 0, // 字段/参数 duration
            cover: String::new(), // 字段/参数 cover
            page: format!("{GEQUBAO_BASE}/music/{id}"), // 字段/参数 page
        }); // 结束代码块
        if songs.len() >= 80 { // 条件判断
            break; // 跳出循环
        } // 结束代码块
    } // 结束代码块
    songs // 执行语句
} // 结束代码块

fn hydrate_gequbao_details(songs: &mut Vec<Song>) { // 定义函数 hydrate_gequbao_details
    let total = songs.len(); // 绑定变量 total
    if total == 0 { // 条件判断
        return; // 返回结果
    } // 结束代码块
    let workers = total.min(6).max(1); // 绑定变量 workers
    let chunk_size = (total + workers - 1) / workers; // 绑定变量 chunk_size
    let mut handles = Vec::new(); // 声明可变变量 handles
    for chunk in songs.chunks(chunk_size) { // 遍历循环
        let batch = chunk.to_vec(); // 绑定变量 batch
        handles.push(std::thread::spawn(move || { // 执行语句
            batch // 执行语句
                .into_iter() // 调用方法 into_iter
                .map(|mut song| { // 映射转换值
                    if let Ok((cover, duration)) = fetch_gequbao_detail(&song.page) { // 模式匹配条件分支
                        if song.cover.is_empty() { // 条件判断
                            song.cover = cover; // 赋值 song.cover
                        } // 结束代码块
                        if song.duration == 0 { // 条件判断
                            song.duration = duration; // 赋值 song.duration
                        } // 结束代码块
                    } // 结束代码块
                    song // 执行语句
                }) // 结束代码块
                .collect::<Vec<_>>() // 收集为集合
        })); // 执行语句
    } // 结束代码块
    let mut merged = Vec::with_capacity(total); // 声明可变变量 merged
    for handle in handles { // 遍历循环
        if let Ok(batch) = handle.join() { // 模式匹配条件分支
            merged.extend(batch); // 执行语句
        } // 结束代码块
    } // 结束代码块
    if merged.len() == total { // 条件判断
        *songs = merged; // 赋值 *songs
    } // 结束代码块
} // 结束代码块

/// 歌曲宝歌曲详情页内嵌 `window.appData`（JSON），含封面、时长和播放令牌。
fn fetch_gequbao_detail(url: &str) -> Result<(String, u64), String> { // 定义函数 fetch_gequbao_detail
    let html = gequbao_get(url, GEQUBAO_BASE)?; // 绑定变量 html
    let value = extract_gequbao_app_data(&html)?; // 绑定变量 value
    let cover = value // 绑定变量 cover
        .get("mp3_cover") // 调用方法 get
        .and_then(|v| v.as_str()) // 映射转换值
        .unwrap_or_default() // 调用方法 unwrap_or_default
        .trim() // 调用方法 trim
        .to_string(); // 类型/字符串转换
    let duration = value // 绑定变量 duration
        .get("mp3_duration") // 调用方法 get
        .and_then(|v| v.as_str()) // 映射转换值
        .and_then(parse_clock) // 映射转换值
        .unwrap_or(0); // 调用方法 unwrap_or
    Ok((cover, duration)) // 返回成功结果
} // 结束代码块

fn extract_gequbao_app_data(html: &str) -> Result<serde_json::Value, String> { // 定义函数 extract_gequbao_app_data
    let marker = "window.appData = JSON.parse('"; // 绑定变量 marker
    let start = html // 绑定变量 start
        .find(marker) // 调用方法 find
        .ok_or_else(|| "歌曲宝页面缺少歌曲数据".to_string())? // 错误处理与转换
        + marker.len(); // 执行语句
    let end = html[start..] // 绑定变量 end
        .find("');") // 调用方法 find
        .ok_or_else(|| "歌曲宝页面数据格式异常".to_string())?; // 错误处理与转换
    let raw = &html[start..start + end]; // 绑定变量 raw
    // 页面把 JSON 放进 JS 单引号字符串里：先按 JS 字符串字面量解码一层
    // （\u0022 → "、\\uXXXX → \uXXXX），再交给 serde_json 解析。
    let quoted = format!("\"{raw}\""); // 绑定变量 quoted
    let json_text: String = serde_json::from_str(&quoted) // 绑定变量 json_text
        .map_err(|error| format!("解析歌曲宝页面字符串失败：{error}"))?; // 错误处理与转换
    serde_json::from_str(&json_text).map_err(|error| format!("解析歌曲宝歌曲数据失败：{error}")) // 字段/参数 serde_json
} // 结束代码块

fn resolve_gequbao_url(song: &Song) -> Result<String, String> { // 定义函数 resolve_gequbao_url
    let html = gequbao_get(&song.page, GEQUBAO_BASE)?; // 绑定变量 html
    let value = extract_gequbao_app_data(&html)?; // 绑定变量 value
    let play_id = value // 绑定变量 play_id
        .get("play_id") // 调用方法 get
        .and_then(|v| v.as_str()) // 映射转换值
        .filter(|v| !v.is_empty()) // 按条件过滤
        .ok_or_else(|| "歌曲宝没有返回播放令牌".to_string())?; // 错误处理与转换
    let agent = gequbao_agent(); // 绑定变量 agent
    gequbao_warm(&agent)?; // 调用 gequbao_warm
    let response = agent // 绑定变量 response
        .post(&format!("{GEQUBAO_BASE}/member/common-play-url")) // 调用方法 post
        .set("User-Agent", THIRD_PARTY_HEADERS[0].1) // 调用方法 set
        .set("Referer", &song.page) // 调用方法 set
        .set("X-Requested-With", "XMLHttpRequest") // 调用方法 set
        .set("Accept", "application/json, text/javascript, */*; q=0.01") // 调用方法 set
        .set("Accept-Language", "zh-CN,zh;q=0.9,en;q=0.8") // 调用方法 set
        .send_form(&[("id", play_id), ("purpose", "play")]) // 调用方法 send_form
        .map_err(|error| format!("歌曲宝播放请求失败：{error}"))?; // 错误处理与转换
    let text = response // 绑定变量 text
        .into_string() // 调用方法 into_string
        .map_err(|error| format!("读取歌曲宝播放响应失败：{error}"))?; // 错误处理与转换
    let value: serde_json::Value = // 绑定变量 value
        serde_json::from_str(&text).map_err(|error| format!("歌曲宝播放响应无法解析：{error}"))?; // 字段/参数 serde_json
    let code = value.get("code").and_then(|v| v.as_i64()).unwrap_or(0); // 绑定变量 code
    if code != 1 { // 条件判断
        let message = value // 绑定变量 message
            .get("msg") // 调用方法 get
            .and_then(|v| v.as_str()) // 映射转换值
            .unwrap_or("该歌曲暂时无法免费播放"); // 调用方法 unwrap_or
        if code == 4 { // 条件判断
            return Err("歌曲宝今日免费播放额度已用完，请换其他来源".to_string()); // 返回结果
        } // 结束代码块
        return Err(format!("歌曲宝：{message}")); // 返回结果
    } // 结束代码块
    let url = value // 绑定变量 url
        .pointer("/data/url") // 调用方法 pointer
        .and_then(|v| v.as_str()) // 映射转换值
        .unwrap_or_default() // 调用方法 unwrap_or_default
        .trim(); // 调用方法 trim
    if url.is_empty() { // 条件判断
        return Err("歌曲宝没有返回可用的播放地址".to_string()); // 返回结果
    } // 结束代码块
    Ok(url.to_string()) // 返回成功结果
} // 结束代码块

// ---------------------------------------------------------------------------
// 全渠道搜歌
// ---------------------------------------------------------------------------

/// 依次请求咪咕 / 米兔 / 歌曲宝，合并结果并去重。单个渠道失败不影响其它渠道。
pub fn search_all_sources(keyword: &str) -> Result<Vec<Song>, String> { // 定义公开函数 search_all_sources
    let keyword = keyword.trim(); // 绑定变量 keyword
    if keyword.is_empty() { // 条件判断
        return Ok(Vec::new()); // 返回结果
    } // 结束代码块
    let mut lists: Vec<Vec<Song>> = Vec::new(); // 声明可变变量 lists
    let mut errors: Vec<String> = Vec::new(); // 声明可变变量 errors
    std::thread::scope(|scope| { // 字段/参数 std
        let migu = scope.spawn(|| search_migu(keyword)); // 绑定变量 migu
        let meto = scope.spawn(|| search_meto(keyword)); // 绑定变量 meto
        let gequbao = scope.spawn(|| search_gequbao(keyword)); // 绑定变量 gequbao
        for handle in [migu, meto, gequbao] { // 遍历循环
            match handle.join() { // 模式匹配分支
                Ok(Ok(songs)) => lists.push(songs), // 返回成功结果
                Ok(Err(error)) => errors.push(error), // 返回成功结果
                Err(_) => errors.push("搜歌线程异常退出".to_string()), // 返回错误结果
            } // 结束代码块
        } // 结束代码块
    }); // 结束代码块
    let mut merged = Vec::new(); // 声明可变变量 merged
    let mut seen = HashSet::new(); // 声明可变变量 seen
    for list in lists { // 遍历循环
        for song in list { // 遍历循环
            if seen.insert(dedupe_key(&song)) { // 条件判断
                merged.push(song); // 执行语句
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
    if merged.is_empty() { // 条件判断
        if errors.is_empty() { // 条件判断
            return Ok(Vec::new()); // 返回结果
        } // 结束代码块
        return Err(errors.join("；")); // 返回结果
    } // 结束代码块
    Ok(merged) // 返回成功结果
} // 结束代码块

fn search_migu(keyword: &str) -> Result<Vec<Song>, String> { // 定义函数 search_migu
    let value = api_get_json( // 绑定变量 value
        "/MIGUM2.0/v1.0/content/search_all.do", // 执行语句
        &[ // 执行语句
            ("ua", "Android_migu"), // 执行语句
            ("version", "5.0.1"), // 执行语句
            ("text", keyword), // 执行语句
            ("pageNo", "1"), // 执行语句
            ("pageSize", "30"), // 执行语句
            ( // 开始代码块
                "searchSwitch", // 执行语句
                r#"{"song":1,"album":0,"singer":0,"tag":0,"playlist":0}"#, // 执行语句
            ), // 结束代码块
        ], // 结束代码块
    )?; // 错误向上传播
    let Some(items) = value // 绑定变量 Some
        .pointer("/songResultData/result") // 调用方法 pointer
        .and_then(|v| v.as_array()) // 映射转换值
    else { // 否则分支
        return Ok(Vec::new()); // 返回结果
    }; // 结束代码块
    let mut songs = Vec::new(); // 声明可变变量 songs
    for item in items { // 遍历循环
        if let Some(song) = song_from_migu_search(item) { // 模式匹配条件分支
            songs.push(song); // 执行语句
        } // 结束代码块
        if songs.len() >= 30 { // 条件判断
            break; // 跳出循环
        } // 结束代码块
    } // 结束代码块
    if songs.is_empty() { // 条件判断
        return Ok(songs); // 返回结果
    } // 结束代码块
    filter_free_songs(songs) // 调用 filter_free_songs
} // 结束代码块

fn song_from_migu_search(item: &serde_json::Value) -> Option<Song> { // 定义函数 song_from_migu_search
    if item // 条件判断
        .get("resourceType") // 调用方法 get
        .and_then(|v| v.as_str()) // 映射转换值
        .is_some_and(|value| value != "2") // 调用方法 is_some_and
    { // 开始代码块
        return None; // 返回结果
    } // 结束代码块
    let id = item.get("contentId")?.as_str()?.to_string(); // 绑定变量 id
    let copyright_id = item // 绑定变量 copyright_id
        .get("copyrightId") // 调用方法 get
        .and_then(|v| v.as_str()) // 映射转换值
        .unwrap_or_default() // 调用方法 unwrap_or_default
        .to_string(); // 类型/字符串转换
    let title = item // 绑定变量 title
        .get("name") // 调用方法 get
        .and_then(|v| v.as_str()) // 映射转换值
        .unwrap_or_default() // 调用方法 unwrap_or_default
        .trim() // 调用方法 trim
        .to_string(); // 类型/字符串转换
    if id.is_empty() || copyright_id.is_empty() || title.is_empty() { // 条件判断
        return None; // 返回结果
    } // 结束代码块
    let artist = item // 绑定变量 artist
        .get("singers") // 调用方法 get
        .and_then(|v| v.as_array()) // 映射转换值
        .map(|singers| join_artists(singers)) // 映射转换值
        .unwrap_or_default(); // 调用方法 unwrap_or_default
    let album = item // 绑定变量 album
        .pointer("/albums/0/name") // 调用方法 pointer
        .and_then(|v| v.as_str()) // 映射转换值
        .unwrap_or_default() // 调用方法 unwrap_or_default
        .to_string(); // 类型/字符串转换
    let cover = item // 绑定变量 cover
        .get("imgItems") // 调用方法 get
        .and_then(|v| v.as_array()) // 映射转换值
        .and_then(|items| migu_best_image(items)) // 映射转换值
        .unwrap_or_default(); // 调用方法 unwrap_or_default
    Some(Song { // 构造有值选项
        provider: Provider::Migu, // 字段/参数 provider
        id, // 传入或列举 id
        song_id: String::new(), // 字段/参数 song_id
        copyright_id, // 传入或列举 copyright_id
        title, // 传入或列举 title
        artist, // 传入或列举 artist
        album, // 传入或列举 album
        duration: 0, // 字段/参数 duration
        cover, // 传入或列举 cover
        page: String::new(), // 字段/参数 page
    }) // 结束代码块
} // 结束代码块

fn search_meto(keyword: &str) -> Result<Vec<Song>, String> { // 定义函数 search_meto
    let url = format!( // 绑定变量 url
        "{QQMP3_BASE}/api/songs.php?type=search&keyword={}", // 执行语句
        urlencode(keyword) // 调用 urlencode
    ); // 执行语句
    let value = get_json_url(&url, THIRD_PARTY_HEADERS, Some(QQMP3_BASE))?; // 绑定变量 value
    let code = value.get("code").and_then(|v| v.as_i64()).unwrap_or(0); // 绑定变量 code
    if code != 200 { // 条件判断
        let message = value // 绑定变量 message
            .get("message") // 调用方法 get
            .and_then(|v| v.as_str()) // 映射转换值
            .unwrap_or("未知错误"); // 调用方法 unwrap_or
        return Err(format!("米兔搜歌失败：{message}")); // 返回结果
    } // 结束代码块
    let Some(items) = value.get("data").and_then(|v| v.as_array()) else { // 绑定变量 Some
        return Ok(Vec::new()); // 返回结果
    }; // 结束代码块
    let mut songs = Vec::new(); // 声明可变变量 songs
    let mut seen = HashSet::new(); // 声明可变变量 seen
    for item in items { // 遍历循环
        let Some(song) = song_from_meto(item) else { // 绑定变量 Some
            continue; // 跳过本轮继续循环
        }; // 结束代码块
        if !matches_keyword(&song, keyword) { // 条件判断
            continue; // 跳过本轮继续循环
        } // 结束代码块
        if seen.insert(song.id.clone()) { // 条件判断
            songs.push(song); // 执行语句
        } // 结束代码块
        if songs.len() >= 20 { // 条件判断
            break; // 跳出循环
        } // 结束代码块
    } // 结束代码块
    Ok(songs) // 返回成功结果
} // 结束代码块

fn search_gequbao(keyword: &str) -> Result<Vec<Song>, String> { // 定义函数 search_gequbao
    let url = format!( // 绑定变量 url
        "{GEQUBAO_BASE}/search-fallback?keyword={}", // 执行语句
        urlencode(keyword) // 调用 urlencode
    ); // 执行语句
    let html = gequbao_get(&url, GEQUBAO_BASE)?; // 绑定变量 html
    let mut songs = parse_gequbao_list(&html); // 声明可变变量 songs
    songs.retain(|song| matches_keyword(song, keyword)); // 执行语句
    songs.truncate(16); // 执行语句
    hydrate_gequbao_details(&mut songs); // 调用 hydrate_gequbao_details
    Ok(songs) // 返回成功结果
} // 结束代码块

fn matches_keyword(song: &Song, keyword: &str) -> bool { // 定义函数 matches_keyword
    let haystack = normalize_key(&format!("{} {}", song.title, song.artist)); // 绑定变量 haystack
    keyword // 执行语句
        .split_whitespace() // 调用方法 split_whitespace
        .filter(|token| !token.trim().is_empty()) // 按条件过滤
        .all(|token| haystack.contains(&normalize_key(token))) // 调用方法 all
} // 结束代码块

fn urlencode(text: &str) -> String { // 定义函数 urlencode
    let mut out = String::new(); // 声明可变变量 out
    for byte in text.as_bytes() { // 遍历循环
        match *byte { // 模式匹配分支
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => { // 匹配分支处理
                out.push(*byte as char) // 执行语句
            } // 结束代码块
            b' ' => out.push('+'), // 匹配分支处理
            other => out.push_str(&format!("%{other:02X}")), // 匹配分支处理
        } // 结束代码块
    } // 结束代码块
    out // 执行语句
} // 结束代码块

/// 批量调用 can-listen，仅保留 canListen 且非试听（limitLength=false）的歌曲。
fn filter_free_songs(songs: Vec<Song>) -> Result<Vec<Song>, String> { // 定义函数 filter_free_songs
    if songs.is_empty() { // 条件判断
        return Ok(Vec::new()); // 返回结果
    } // 结束代码块
    let mut allowed = HashMap::new(); // 声明可变变量 allowed
    for chunk in songs.chunks(100) { // 遍历循环
        let ids = chunk // 绑定变量 ids
            .iter() // 调用方法 iter
            .map(|song| song.id.as_str()) // 映射转换值
            .collect::<Vec<_>>() // 收集为集合
            .join(","); // 调用方法 join
        let first = &chunk[0].id; // 绑定变量 first
        let value = api_get_json( // 绑定变量 value
            "/MIGUM3.0/strategy/can-listen/v2.3", // 执行语句
            &[("contentIds", &ids), ("curPlayContentId", first)], // 执行语句
        )?; // 错误向上传播
        let Some(items) = value // 绑定变量 Some
            .pointer("/data/canListenRespItemList") // 调用方法 pointer
            .and_then(|v| v.as_array()) // 映射转换值
        else { // 否则分支
            continue; // 跳过本轮继续循环
        }; // 结束代码块
        for item in items { // 遍历循环
            let Some(id) = item.get("contentId").and_then(|v| v.as_str()) else { // 绑定变量 Some
                continue; // 跳过本轮继续循环
            }; // 结束代码块
            let can_listen = item // 绑定变量 can_listen
                .get("canListen") // 调用方法 get
                .and_then(|v| v.as_bool()) // 映射转换值
                .unwrap_or(false); // 调用方法 unwrap_or
            let limited = item // 绑定变量 limited
                .get("limitLength") // 调用方法 get
                .and_then(|v| v.as_bool()) // 映射转换值
                .unwrap_or(true); // 调用方法 unwrap_or
            allowed.insert(id.to_string(), can_listen && !limited); // 执行语句
        } // 结束代码块
    } // 结束代码块
    Ok(songs // 返回成功结果
        .into_iter() // 调用方法 into_iter
        .filter(|song| allowed.get(&song.id).copied().unwrap_or(false)) // 按条件过滤
        .collect()) // 收集为集合
} // 结束代码块

fn song_from_column(item: &serde_json::Value) -> Option<Song> { // 定义函数 song_from_column
    let id = item.get("contentId")?.as_str()?.to_string(); // 绑定变量 id
    let song_id = item // 绑定变量 song_id
        .get("songId") // 调用方法 get
        .and_then(|v| v.as_str()) // 映射转换值
        .unwrap_or_default() // 调用方法 unwrap_or_default
        .to_string(); // 类型/字符串转换
    let copyright_id = item // 绑定变量 copyright_id
        .get("copyrightId") // 调用方法 get
        .and_then(|v| v.as_str()) // 映射转换值
        .unwrap_or_default() // 调用方法 unwrap_or_default
        .to_string(); // 类型/字符串转换
    let title = item.get("songName")?.as_str()?.to_string(); // 绑定变量 title
    let artist = item // 绑定变量 artist
        .get("singer") // 调用方法 get
        .and_then(|v| v.as_str()) // 映射转换值
        .map(str::to_string) // 映射转换值
        .or_else(|| { // 调用方法 or_else
            item.get("artists") // 执行语句
                .and_then(|v| v.as_array()) // 映射转换值
                .map(|artists| join_artists(artists)) // 映射转换值
        }) // 结束代码块
        .unwrap_or_default(); // 调用方法 unwrap_or_default
    let album = item // 绑定变量 album
        .get("album") // 调用方法 get
        .and_then(|v| v.as_str()) // 映射转换值
        .unwrap_or_default() // 调用方法 unwrap_or_default
        .to_string(); // 类型/字符串转换
    let duration = parse_duration(item); // 绑定变量 duration
    if id.is_empty() || copyright_id.is_empty() { // 条件判断
        return None; // 返回结果
    } // 结束代码块
    Some(Song { // 构造有值选项
        provider: Provider::Migu, // 字段/参数 provider
        id, // 传入或列举 id
        song_id, // 传入或列举 song_id
        copyright_id, // 传入或列举 copyright_id
        title, // 传入或列举 title
        artist, // 传入或列举 artist
        album, // 传入或列举 album
        duration, // 传入或列举 duration
        cover: migu_cover_from_column(item), // 字段/参数 cover
        page: String::new(), // 字段/参数 page
    }) // 结束代码块
} // 结束代码块

fn song_from_playlist(item: &serde_json::Value) -> Option<Song> { // 定义函数 song_from_playlist
    let id = item.get("contentId")?.as_str()?.to_string(); // 绑定变量 id
    let song_id = item // 绑定变量 song_id
        .get("songId") // 调用方法 get
        .and_then(|v| v.as_str()) // 映射转换值
        .unwrap_or_default() // 调用方法 unwrap_or_default
        .to_string(); // 类型/字符串转换
    let copyright_id = item // 绑定变量 copyright_id
        .get("copyrightId") // 调用方法 get
        .and_then(|v| v.as_str()) // 映射转换值
        .unwrap_or_default() // 调用方法 unwrap_or_default
        .to_string(); // 类型/字符串转换
    let title = item.get("songName")?.as_str()?.to_string(); // 绑定变量 title
    let artist = item // 绑定变量 artist
        .get("singerList") // 调用方法 get
        .and_then(|v| v.as_array()) // 映射转换值
        .map(|artists| join_artists(artists)) // 映射转换值
        .unwrap_or_default(); // 调用方法 unwrap_or_default
    let album = item // 绑定变量 album
        .get("album") // 调用方法 get
        .and_then(|v| v.as_str()) // 映射转换值
        .unwrap_or_default() // 调用方法 unwrap_or_default
        .to_string(); // 类型/字符串转换
    let duration = parse_duration(item); // 绑定变量 duration
    if id.is_empty() || copyright_id.is_empty() { // 条件判断
        return None; // 返回结果
    } // 结束代码块
    Some(Song { // 构造有值选项
        provider: Provider::Migu, // 字段/参数 provider
        id, // 传入或列举 id
        song_id, // 传入或列举 song_id
        copyright_id, // 传入或列举 copyright_id
        title, // 传入或列举 title
        artist, // 传入或列举 artist
        album, // 传入或列举 album
        duration, // 传入或列举 duration
        cover: migu_cover_from_playlist(item), // 字段/参数 cover
        page: String::new(), // 字段/参数 page
    }) // 结束代码块
} // 结束代码块

fn migu_cover_from_column(item: &serde_json::Value) -> String { // 定义函数 migu_cover_from_column
    if let Some(items) = item.get("albumImgs").and_then(|v| v.as_array()) { // 模式匹配条件分支
        if let Some(url) = migu_best_image(items) { // 模式匹配条件分支
            return url; // 返回结果
        } // 结束代码块
    } // 结束代码块
    if let Some(singers) = item.get("singerImg").and_then(|v| v.as_object()) { // 模式匹配条件分支
        for singer in singers.values() { // 遍历循环
            if let Some(items) = singer.get("miguImgItems").and_then(|v| v.as_array()) { // 模式匹配条件分支
                if let Some(url) = migu_best_image(items) { // 模式匹配条件分支
                    return url; // 返回结果
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
    item.get("landscapImg") // 执行语句
        .and_then(|v| v.as_str()) // 映射转换值
        .map(normalize_migu_image) // 映射转换值
        .unwrap_or_default() // 调用方法 unwrap_or_default
} // 结束代码块

fn migu_cover_from_playlist(item: &serde_json::Value) -> String { // 定义函数 migu_cover_from_playlist
    for key in ["img3", "img2", "img1"] { // 遍历循环
        if let Some(url) = item.get(key).and_then(|v| v.as_str()) { // 模式匹配条件分支
            if !url.trim().is_empty() { // 条件判断
                return normalize_migu_image(url); // 返回结果
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
    item.get("singerList") // 执行语句
        .and_then(|v| v.as_array()) // 映射转换值
        .and_then(|list| list.first()) // 映射转换值
        .and_then(|singer| singer.get("img")) // 映射转换值
        .and_then(|v| v.as_str()) // 映射转换值
        .map(normalize_migu_image) // 映射转换值
        .unwrap_or_default() // 调用方法 unwrap_or_default
} // 结束代码块

/// `imgSizeType` 01/02/03 对应 200/400/800 像素，取编号最大的。
fn migu_best_image(items: &[serde_json::Value]) -> Option<String> { // 定义函数 migu_best_image
    let mut best: Option<(u32, String)> = None; // 声明可变变量 best
    for item in items { // 遍历循环
        let rank = item // 绑定变量 rank
            .get("imgSizeType") // 调用方法 get
            .and_then(|v| v.as_str()) // 映射转换值
            .and_then(|v| v.parse::<u32>().ok()) // 映射转换值
            .unwrap_or(0); // 调用方法 unwrap_or
        let url = item // 绑定变量 url
            .get("img") // 调用方法 get
            .and_then(|v| v.as_str()) // 映射转换值
            .filter(|v| !v.trim().is_empty()) // 按条件过滤
            .or_else(|| { // 调用方法 or_else
                item.get("webpImg") // 执行语句
                    .and_then(|v| v.as_str()) // 映射转换值
                    .filter(|v| !v.trim().is_empty()) // 按条件过滤
            }); // 结束代码块
        let Some(url) = url else { // 绑定变量 Some
            continue; // 跳过本轮继续循环
        }; // 结束代码块
        let url = normalize_migu_image(url); // 绑定变量 url
        if best // 条件判断
            .as_ref() // 调用方法 as_ref
            .map(|(best_rank, _)| rank > *best_rank) // 映射转换值
            .unwrap_or(true) // 调用方法 unwrap_or
        { // 开始代码块
            best = Some((rank, url)); // 赋值 best
        } // 结束代码块
    } // 结束代码块
    best.map(|(_, url)| url) // 执行语句
} // 结束代码块

fn normalize_migu_image(url: &str) -> String { // 定义函数 normalize_migu_image
    let url = url.trim(); // 绑定变量 url
    if let Some(rest) = url.strip_prefix("//") { // 模式匹配条件分支
        format!("https://{rest}") // 格式化字符串
    } else if url.starts_with('/') { // 否则若满足条件
        format!("https://d.musicapp.migu.cn{url}") // 格式化字符串
    } else { // 否则分支
        url.to_string() // 执行语句
    } // 结束代码块
} // 结束代码块

fn join_artists(items: &[serde_json::Value]) -> String { // 定义函数 join_artists
    items // 执行语句
        .iter() // 调用方法 iter
        .filter_map(|item| item.get("name").and_then(|v| v.as_str())) // 调用方法 filter_map
        .filter(|name| !name.is_empty()) // 按条件过滤
        .collect::<Vec<_>>() // 收集为集合
        .join(" / ") // 调用方法 join
} // 结束代码块

fn parse_duration(item: &serde_json::Value) -> u64 { // 定义函数 parse_duration
    if let Some(value) = item.get("duration").and_then(|v| v.as_u64()) { // 模式匹配条件分支
        return value; // 返回结果
    } // 结束代码块
    if let Some(value) = item // 模式匹配条件分支
        .get("duration") // 调用方法 get
        .and_then(|v| v.as_str()) // 映射转换值
        .and_then(parse_clock) // 映射转换值
    { // 开始代码块
        return value; // 返回结果
    } // 结束代码块
    item.get("length") // 执行语句
        .and_then(|v| v.as_str()) // 映射转换值
        .and_then(parse_clock) // 映射转换值
        .unwrap_or(0) // 调用方法 unwrap_or
} // 结束代码块

fn parse_clock(text: &str) -> Option<u64> { // 定义函数 parse_clock
    let mut total = 0u64; // 声明可变变量 total
    let mut parts = 0u32; // 声明可变变量 parts
    for part in text.trim().split(':') { // 遍历循环
        let value = part.trim().parse::<u64>().ok()?; // 绑定变量 value
        total = total.saturating_mul(60).saturating_add(value); // 赋值 total
        parts += 1; // 执行语句
    } // 结束代码块
    if parts >= 2 { // 条件判断
        Some(total) // 构造有值选项
    } else { // 否则分支
        None // 空选项值
    } // 结束代码块
} // 结束代码块

/// 解析免费完整播放地址。VIP / 付费曲目没有完整 `url`，只带试听信息。
pub fn resolve_play_url(song: &Song) -> Result<String, String> { // 定义公开函数 resolve_play_url
    match song.provider { // 模式匹配分支
        Provider::Migu => resolve_migu_url(song), // 匹配分支处理
        Provider::Meto => resolve_meto_url(song), // 匹配分支处理
        Provider::Gequbao => resolve_gequbao_url(song), // 匹配分支处理
    } // 结束代码块
} // 结束代码块

fn resolve_migu_url(song: &Song) -> Result<String, String> { // 定义函数 resolve_migu_url
    let value = api_get_json( // 绑定变量 value
        "/strategy/pc/listen/v2.0", // 执行语句
        &[ // 执行语句
            ("contentId", &song.id), // 执行语句
            ("copyrightId", &song.copyright_id), // 执行语句
            ("resourceType", "2"), // 执行语句
            ("netType", "01"), // 执行语句
            ("toneFlag", "PQ"), // 执行语句
            ("scene", ""), // 执行语句
            ("lowerQualityContentId", &song.id), // 执行语句
        ], // 结束代码块
    )?; // 错误向上传播
    let data = value // 绑定变量 data
        .get("data") // 调用方法 get
        .ok_or_else(|| "咪咕未返回播放信息".to_string())?; // 错误处理与转换
    if let Some(code) = data.get("cannotCode").and_then(|v| v.as_str()) { // 模式匹配条件分支
        if !code.is_empty() { // 条件判断
            let reason = data // 绑定变量 reason
                .pointer("/dialogInfo/text") // 调用方法 pointer
                .and_then(|v| v.as_str()) // 映射转换值
                .or_else(|| data.get("auditionsTooltips").and_then(|v| v.as_str())) // 调用方法 or_else
                .unwrap_or("该歌曲需要会员或付费"); // 调用方法 unwrap_or
            return Err(format!("{reason}，已跳过该曲目")); // 返回结果
        } // 结束代码块
    } // 结束代码块
    if data // 条件判断
        .get("auditionsLength") // 调用方法 get
        .and_then(|v| v.as_u64()) // 映射转换值
        .unwrap_or(0) // 调用方法 unwrap_or
        > 0 // 执行语句
    { // 开始代码块
        return Err("该歌曲仅支持试听，无法免费完整播放".to_string()); // 返回结果
    } // 结束代码块
    let url = data // 绑定变量 url
        .get("url") // 调用方法 get
        .and_then(|v| v.as_str()) // 映射转换值
        .unwrap_or_default() // 调用方法 unwrap_or_default
        .trim(); // 调用方法 trim
    if url.is_empty() { // 条件判断
        return Err("咪咕没有返回可用的播放地址".to_string()); // 返回结果
    } // 结束代码块
    Ok(url.to_string()) // 返回成功结果
} // 结束代码块

fn get_json_url( // 定义函数 get_json_url
    url: &str, // 字段/参数 url
    headers: &[(&str, &str)], // 字段/参数 headers
    referer: Option<&str>, // 字段/参数 referer
) -> Result<serde_json::Value, String> { // 执行语句
    let agent = ureq::AgentBuilder::new() // 绑定变量 agent
        .timeout_connect(Duration::from_secs(12)) // 调用方法 timeout_connect
        .timeout(Duration::from_secs(35)) // 调用方法 timeout
        .build(); // 调用方法 build
    let mut request = agent.get(url); // 声明可变变量 request
    for (key, value) in headers { // 遍历循环
        request = request.set(key, value); // 赋值 request
    } // 结束代码块
    if let Some(referer) = referer { // 模式匹配条件分支
        request = request.set("Referer", referer); // 赋值 request
    } // 结束代码块
    let response = request.call().map_err(|error| match error { // 绑定变量 response
        ureq::Error::Status(code, response) => { // 匹配分支处理
            format!("接口 HTTP {code}：{}", response.status_text()) // 格式化字符串
        } // 结束代码块
        ureq::Error::Transport(error) => format!("连接失败：{error}"), // 匹配分支处理
    })?; // 错误向上传播
    let text = response // 绑定变量 text
        .into_string() // 调用方法 into_string
        .map_err(|error| format!("读取接口响应失败：{error}"))?; // 错误处理与转换
    serde_json::from_str(&text).map_err(|error| format!("接口返回无法解析：{error}")) // 字段/参数 serde_json
} // 结束代码块

fn html_attr(tag: &str, name: &str) -> Option<String> { // 定义函数 html_attr
    let pattern = format!("{name}=\""); // 绑定变量 pattern
    let start = tag.find(&pattern)? + pattern.len(); // 绑定变量 start
    let end = tag[start..].find('"')?; // 绑定变量 end
    Some(tag[start..start + end].to_string()) // 构造有值选项
} // 结束代码块

fn html_unescape(text: &str) -> String { // 定义函数 html_unescape
    text.replace("&amp;", "&") // 执行语句
        .replace("&quot;", "\"") // 调用方法 replace
        .replace("&#39;", "'") // 调用方法 replace
        .replace("&lt;", "<") // 调用方法 replace
        .replace("&gt;", ">") // 调用方法 replace
        .replace("&nbsp;", " ") // 调用方法 replace
} // 结束代码块

fn api_get_json(path: &str, params: &[(&str, &str)]) -> Result<serde_json::Value, String> { // 定义函数 api_get_json
    let mut url = url::Url::parse(&format!("{API_BASE}{path}")) // 声明可变变量 url
        .map_err(|error| format!("拼接咪咕接口地址失败：{error}"))?; // 错误处理与转换
    if !params.is_empty() { // 条件判断
        let mut query = url.query_pairs_mut(); // 声明可变变量 query
        for (key, value) in params { // 遍历循环
            query.append_pair(key, value); // 执行语句
        } // 结束代码块
    } // 结束代码块
    let agent = ureq::AgentBuilder::new() // 绑定变量 agent
        .timeout_connect(Duration::from_secs(12)) // 调用方法 timeout_connect
        .timeout(Duration::from_secs(35)) // 调用方法 timeout
        .build(); // 调用方法 build
    let mut request = agent.get(url.as_str()); // 声明可变变量 request
    for (key, value) in HEADERS { // 遍历循环
        request = request.set(key, value); // 赋值 request
    } // 结束代码块
    let response = request.call().map_err(|error| match error { // 绑定变量 response
        ureq::Error::Status(code, response) => { // 匹配分支处理
            format!("咪咕接口 HTTP {code}：{}", response.status_text()) // 格式化字符串
        } // 结束代码块
        ureq::Error::Transport(error) => format!("连接咪咕音乐失败：{error}"), // 匹配分支处理
    })?; // 错误向上传播
    let mut raw = Vec::new(); // 声明可变变量 raw
    response // 执行语句
        .into_reader() // 调用方法 into_reader
        .read_to_end(&mut raw) // 调用方法 read_to_end
        .map_err(|error| format!("读取咪咕接口响应失败：{error}"))?; // 错误处理与转换
    let plain = decode_response(&raw); // 绑定变量 plain
    let value: serde_json::Value = // 绑定变量 value
        serde_json::from_slice(&plain).map_err(|error| format!("咪咕接口返回无法解析：{error}"))?; // 字段/参数 serde_json
    let code = value // 绑定变量 code
        .get("code") // 调用方法 get
        .and_then(|v| v.as_str()) // 映射转换值
        .unwrap_or_default(); // 调用方法 unwrap_or_default
    if code != "000000" { // 条件判断
        let info = value // 绑定变量 info
            .get("info") // 调用方法 get
            .and_then(|v| v.as_str()) // 映射转换值
            .unwrap_or("未知错误"); // 调用方法 unwrap_or
        return Err(format!("咪咕接口错误：{info}")); // 返回结果
    } // 结束代码块
    Ok(value) // 返回成功结果
} // 结束代码块

fn decode_response(raw: &[u8]) -> Vec<u8> { // 定义函数 decode_response
    let data = decode_hex(raw).unwrap_or_else(|| raw.to_vec()); // 绑定变量 data
    if data.len() < 4 || data[0..3] != [0xAB, 0xCD, 0x01] { // 条件判断
        return data; // 返回结果
    } // 结束代码块
    let shift = data[3]; // 绑定变量 shift
    data[4..] // 执行语句
        .iter() // 调用方法 iter
        .enumerate() // 调用方法 enumerate
        .map(|(index, byte)| { // 映射转换值
            byte.wrapping_add(shift) // 执行语句
                .wrapping_sub(DECRYPT_KEY[index % DECRYPT_KEY.len()]) // 调用方法 wrapping_sub
        }) // 结束代码块
        .collect() // 收集为集合
} // 结束代码块

fn decode_hex(data: &[u8]) -> Option<Vec<u8>> { // 定义函数 decode_hex
    if data.len() < 8 || data.len() % 2 != 0 { // 条件判断
        return None; // 返回结果
    } // 结束代码块
    let mut out = Vec::with_capacity(data.len() / 2); // 声明可变变量 out
    for pair in data.chunks(2) { // 遍历循环
        let high = hex_value(pair[0])?; // 绑定变量 high
        let low = hex_value(pair[1])?; // 绑定变量 low
        out.push((high << 4) | low); // 执行语句
    } // 结束代码块
    Some(out) // 构造有值选项
} // 结束代码块

fn hex_value(byte: u8) -> Option<u8> { // 定义函数 hex_value
    match byte { // 模式匹配分支
        b'0'..=b'9' => Some(byte - b'0'), // 匹配分支处理
        b'a'..=b'f' => Some(byte - b'a' + 10), // 匹配分支处理
        b'A'..=b'F' => Some(byte - b'A' + 10), // 匹配分支处理
        _ => None, // 匹配分支处理
    } // 结束代码块
} // 结束代码块

/// 用系统默认浏览器打开官方乐库。
pub fn open_external(url: &str) { // 定义公开函数 open_external
    let _ = wp_infra_platform::url_open::open(url); // 绑定变量 _
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*

    #[test] // 单元测试用例标记
    fn decrypt_known_shape() { // 定义函数 decrypt_known_shape
        let payload = br#"{"code":"000000","info":"ok","data":{}}"#; // 绑定变量 payload
        let shift = 17u8; // 绑定变量 shift
        let mut encoded = vec![0xAB, 0xCD, 0x01, shift]; // 声明可变变量 encoded
        for (index, byte) in payload.iter().enumerate() { // 遍历循环
            encoded.push( // 执行语句
                byte.wrapping_sub(shift) // 执行语句
                    .wrapping_add(DECRYPT_KEY[index % DECRYPT_KEY.len()]), // 调用方法 wrapping_add
            ); // 执行语句
        } // 结束代码块
        assert_eq!(decode_response(&encoded), payload); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn decodes_ascii_hex_payload() { // 定义函数 decodes_ascii_hex_payload
        let raw = b"{\"code\":\"000000\"}"; // 绑定变量 raw
        let hex = raw // 绑定变量 hex
            .iter() // 调用方法 iter
            .map(|byte| format!("{byte:02x}")) // 映射转换值
            .collect::<String>(); // 收集为集合
        assert_eq!(decode_response(hex.as_bytes()), raw); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn playlist_action_parsing() { // 定义函数 playlist_action_parsing
        assert_eq!( // 断言校验结果
            playlist_id_from_action("mgmusic://song-list-info?id=211267917&logId=x"), // 调用 playlist_id_from_action
            Some("211267917") // 构造有值选项
        ); // 执行语句
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn migu_cover_prefers_largest_album_image() { // 定义函数 migu_cover_prefers_largest_album_image
        let item: serde_json::Value = serde_json::from_str( // 绑定变量 item
            r#"{
                "contentId":"1","songId":"2","copyrightId":"3","songName":"测试",
                "albumImgs":[
                    {"imgSizeType":"01","img":"https://img/01.webp"},
                    {"imgSizeType":"03","img":"https://img/03.webp"},
                    {"imgSizeType":"02","img":"https://img/02.webp"}
                ]
            }"#, // 执行语句
        ) // 结束代码块
        .unwrap(); // 提取结果值
        let song = song_from_column(&item).expect("song"); // 绑定变量 song
        assert_eq!(song.provider, Provider::Migu); // 断言校验结果
        assert_eq!(song.cover, "https://img/03.webp"); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn migu_playlist_cover_uses_img3_and_absolute_url() { // 定义函数 migu_playlist_cover_uses_img3_and_absolute_url
        let item: serde_json::Value = serde_json::from_str( // 绑定变量 item
            r#"{
                "contentId":"1","songId":"2","copyrightId":"3","songName":"测试",
                "img1":"/data/1.webp","img2":"/data/2.webp","img3":"/data/3.webp"
            }"#, // 执行语句
        ) // 结束代码块
        .unwrap(); // 提取结果值
        let song = song_from_playlist(&item).expect("song"); // 绑定变量 song
        assert_eq!(song.cover, "https://d.musicapp.migu.cn/data/3.webp"); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn meto_song_parses_cover() { // 定义函数 meto_song_parses_cover
        let item: serde_json::Value = serde_json::from_str( // 绑定变量 item
            r#"{"rid":"295012","name":"测试歌","artist":"测试歌手","pic":"https://img/x.webp"}"#, // 执行语句
        ) // 结束代码块
        .unwrap(); // 提取结果值
        let song = song_from_meto(&item).expect("song"); // 绑定变量 song
        assert_eq!(song.provider, Provider::Meto); // 断言校验结果
        assert_eq!(song.id, "295012"); // 断言校验结果
        assert_eq!(song.cover, "https://img/x.webp"); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn gequbao_list_parses_links_and_titles() { // 定义函数 gequbao_list_parses_links_and_titles
        let html = r#"
            <a href="/music/4209" class="x" title="简单爱 - 周杰伦">简单爱</a>
            <a href="/music/4209" title="下载/播放">下载</a>
            <a href="/music/35786" title="成都 - 赵雷">成都</a>
        "#; // 执行语句
        let songs = parse_gequbao_list(html); // 绑定变量 songs
        assert_eq!(songs.len(), 2); // 断言校验结果
        assert_eq!(songs[0].provider, Provider::Gequbao); // 断言校验结果
        assert_eq!(songs[0].title, "简单爱"); // 断言校验结果
        assert_eq!(songs[0].artist, "周杰伦"); // 断言校验结果
        assert_eq!(songs[0].page, "https://www.gequbao.com/music/4209"); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn gequbao_app_data_parses_escaped_json() { // 定义函数 gequbao_app_data_parses_escaped_json
        let html = r#"<script>window.appData = JSON.parse('{\u0022mp3_title\u0022:\u0022\\u6d4b\\u8bd5\u0022,\u0022mp3_cover\u0022:\u0022http:\\\/\\\/img\\\/x.jpg\u0022,\u0022mp3_duration\u0022:\u002203:34\u0022,\u0022play_id\u0022:\u0022abc\u0022}');</script>"#; // 绑定变量 html
        let value = extract_gequbao_app_data(html).expect("appData"); // 绑定变量 value
        assert_eq!( // 断言校验结果
            value.get("mp3_title").and_then(|v| v.as_str()), // 执行语句
            Some("测试") // 构造有值选项
        ); // 执行语句
        assert_eq!( // 断言校验结果
            value.get("mp3_cover").and_then(|v| v.as_str()), // 执行语句
            Some("http://img/x.jpg") // 构造有值选项
        ); // 执行语句
        assert_eq!( // 断言校验结果
            value // 执行语句
                .get("mp3_duration") // 调用方法 get
                .and_then(|v| v.as_str()) // 映射转换值
                .and_then(parse_clock), // 映射转换值
            Some(214) // 构造有值选项
        ); // 执行语句
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn merged_library_starts_with_unified_categories() { // 定义函数 merged_library_starts_with_unified_categories
        let mut lib = MusicLibrary::new(); // 声明可变变量 lib
        assert_eq!(lib.tag, ALL_RECOMMEND_TAG); // 断言校验结果
        assert_eq!(lib.groups.len(), 1); // 断言校验结果
        assert_eq!(lib.groups[0].name, "综合"); // 断言校验结果
        assert_eq!(lib.groups[0].tags.len(), 2); // 断言校验结果
        assert_eq!(lib.groups[0].tags[0].id, ALL_RECOMMEND_TAG); // 断言校验结果
        lib.view = ViewMode::List; // 赋值 lib.view
        assert_eq!(lib.view, ViewMode::List); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn dedupe_key_ignores_brackets_and_artist_separators() { // 定义函数 dedupe_key_ignores_brackets_and_artist_separators
        let mut song = Song { // 声明可变变量 song
            provider: Provider::Migu, // 字段/参数 provider
            id: "1".to_string(), // 字段/参数 id
            song_id: String::new(), // 字段/参数 song_id
            copyright_id: String::new(), // 字段/参数 copyright_id
            title: "简单爱 (Live)".to_string(), // 字段/参数 title
            artist: "周杰伦 / 方文山".to_string(), // 字段/参数 artist
            album: String::new(), // 字段/参数 album
            duration: 0, // 字段/参数 duration
            cover: String::new(), // 字段/参数 cover
            page: String::new(), // 字段/参数 page
        }; // 结束代码块
        let first = dedupe_key(&song); // 绑定变量 first
        song.provider = Provider::Gequbao; // 赋值 song.provider
        song.title = "简单爱（现场版）".to_string(); // 赋值 song.title
        song.artist = "周杰伦&某某".to_string(); // 赋值 song.artist
        assert_eq!(first, dedupe_key(&song)); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn keyword_matching_requires_all_tokens() { // 定义函数 keyword_matching_requires_all_tokens
        let song = Song { // 绑定变量 song
            provider: Provider::Meto, // 字段/参数 provider
            id: "1".to_string(), // 字段/参数 id
            song_id: String::new(), // 字段/参数 song_id
            copyright_id: String::new(), // 字段/参数 copyright_id
            title: "简单爱".to_string(), // 字段/参数 title
            artist: "周杰伦".to_string(), // 字段/参数 artist
            album: String::new(), // 字段/参数 album
            duration: 0, // 字段/参数 duration
            cover: String::new(), // 字段/参数 cover
            page: String::new(), // 字段/参数 page
        }; // 结束代码块
        assert!(matches_keyword(&song, "简单爱")); // 断言校验结果
        assert!(matches_keyword(&song, "简单爱 周杰伦")); // 断言校验结果
        assert!(!matches_keyword(&song, "晴天")); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn urlencode_encodes_chinese_and_spaces() { // 定义函数 urlencode_encodes_chinese_and_spaces
        assert_eq!( // 断言校验结果
            urlencode("简单爱 周杰伦"), // 调用 urlencode
            "%E7%AE%80%E5%8D%95%E7%88%B1+%E5%91%A8%E6%9D%B0%E4%BC%A6" // 执行语句
        ); // 执行语句
    } // 结束代码块

    #[test] // 单元测试用例标记
    #[ignore = "访问咪咕线上接口，手动运行"] // 默认忽略此测试
    fn live_api_smoke() { // 定义函数 live_api_smoke
        let groups = fetch_categories().expect("分类接口"); // 绑定变量 groups
        assert!(!groups.is_empty()); // 断言校验结果
        assert!(groups.iter().any(|g| g.name == "热门")); // 断言校验结果
        let new_songs = fetch_migu_category_songs(NEW_SONGS_TAG).expect("新歌速递"); // 绑定变量 new_songs
        assert!(!new_songs.songs.is_empty(), "新歌速递应有免费歌曲"); // 断言校验结果
        let url = resolve_play_url(&new_songs.songs[0]).expect("免费曲目播放地址"); // 绑定变量 url
        assert!(url.starts_with("https://")); // 断言校验结果
        let pop = fetch_migu_category_songs("1000001672").expect("流行分类"); // 绑定变量 pop
        assert!(!pop.songs.is_empty(), "流行分类应有免费歌曲"); // 断言校验结果
        eprintln!( // 输出控制台信息
            "musiclib live: groups={} new_free={}/{} pop_free={}/{}", // 执行语句
            groups.len(), // 执行语句
            new_songs.songs.len(), // 执行语句
            new_songs.candidates, // 执行语句
            pop.songs.len(), // 执行语句
            pop.candidates // 执行语句
        ); // 执行语句
    } // 结束代码块

    #[test] // 单元测试用例标记
    #[ignore = "访问咪咕线上接口并用真实 mpv 播放，手动运行"] // 默认忽略此测试
    fn live_mpv_playback_smoke() { // 定义函数 live_mpv_playback_smoke
        if !crate::media::available() { // 条件判断
            eprintln!("skipping: mpv not available"); // 输出控制台信息
            return; // 返回结果
        } // 结束代码块
        let data = fetch_migu_category_songs(NEW_SONGS_TAG).expect("新歌速递"); // 绑定变量 data
        let song = data.songs.first().expect("至少一首免费歌曲").clone(); // 绑定变量 song
        let url = resolve_play_url(&song).expect("播放地址"); // 绑定变量 url
        let mut player = crate::media::Mpv::start(false).expect("start mpv"); // 声明可变变量 player
        player.set_volume(0.0).unwrap(); // 执行语句
        player // 执行语句
            .play_url(&url, &song.display_title(), MUSIC_LIBRARY_SOURCE) // 调用方法 play_url
            .unwrap(); // 提取结果值
        let deadline = std::time::Instant::now() + Duration::from_secs(20); // 绑定变量 deadline
        let mut tick = 0; // 声明可变变量 tick
        while std::time::Instant::now() < deadline { // 条件循环
            player.poll(); // 执行语句
            if player.state.duration > 0.0 { // 条件判断
                break; // 跳出循环
            } // 结束代码块
            if tick % 20 == 0 { // 条件判断
                eprintln!( // 输出控制台信息
                    "musiclib mpv wait: active={} online={} title={} error={:?}", // 执行语句
                    player.state.active, // 执行语句
                    player.state.online, // 执行语句
                    player.state.title, // 执行语句
                    player.state.error // 执行语句
                ); // 执行语句
            } // 结束代码块
            tick += 1; // 执行语句
            std::thread::sleep(Duration::from_millis(100)); // 字段/参数 std
        } // 结束代码块
        assert!(player.state.duration > 0.0, "mpv 应能解析咪咕音频时长"); // 断言校验结果
        assert!(player.state.online); // 断言校验结果
        assert_eq!(player.state.source, MUSIC_LIBRARY_SOURCE); // 断言校验结果
        eprintln!( // 输出控制台信息
            "musiclib mpv: title={} duration={:.1}s", // 执行语句
            player.state.title, player.state.duration // 执行语句
        ); // 执行语句
    } // 结束代码块

    #[test] // 单元测试用例标记
    #[ignore = "访问米兔音乐线上接口，手动运行"] // 默认忽略此测试
    fn live_meto_smoke() { // 定义函数 live_meto_smoke
        let data = fetch_meto_songs(METO_HOT_TAG).expect("米兔热门"); // 绑定变量 data
        assert!(!data.songs.is_empty()); // 断言校验结果
        assert!(data.songs.iter().any(|song| !song.cover.is_empty())); // 断言校验结果
        let url = resolve_play_url(&data.songs[0]).expect("米兔播放地址"); // 绑定变量 url
        assert!(url.starts_with("https://")); // 断言校验结果
        eprintln!( // 输出控制台信息
            "meto live: songs={} first={} url={}", // 执行语句
            data.songs.len(), // 执行语句
            data.songs[0].display_title(), // 执行语句
            &url[..url.len().min(80)] // 执行语句
        ); // 执行语句
    } // 结束代码块

    #[test] // 单元测试用例标记
    #[ignore = "访问歌曲宝线上接口，手动运行"] // 默认忽略此测试
    fn live_gequbao_smoke() { // 定义函数 live_gequbao_smoke
        let data = fetch_gequbao_songs(GEQUBAO_HOT_TAG).expect("歌曲宝热门"); // 绑定变量 data
        assert!(!data.songs.is_empty()); // 断言校验结果
        assert!(data.songs.iter().any(|song| !song.cover.is_empty())); // 断言校验结果
        let url = resolve_play_url(&data.songs[0]).expect("歌曲宝播放地址"); // 绑定变量 url
        assert!(url.starts_with("https://")); // 断言校验结果
        eprintln!( // 输出控制台信息
            "gequbao live: songs={} first={} url={}", // 执行语句
            data.songs.len(), // 执行语句
            data.songs[0].display_title(), // 执行语句
            &url[..url.len().min(80)] // 执行语句
        ); // 执行语句
    } // 结束代码块

    #[test] // 单元测试用例标记
    #[ignore = "访问三个线上渠道，手动运行"] // 默认忽略此测试
    fn live_merged_and_search_smoke() { // 定义函数 live_merged_and_search_smoke
        let (tx, rx) = mpsc::channel(); // 解构绑定变量
        let thread_tx = tx.clone(); // 绑定变量 thread_tx
        let handle = std::thread::spawn(move || { // 绑定变量 handle
            stream_all_sources(ALL_RECOMMEND_TAG, TagFlavor::Recommend, &thread_tx); // 调用 stream_all_sources
        }); // 结束代码块
        drop(tx); // 调用 drop
        let started = std::time::Instant::now(); // 绑定变量 started
        let mut merged = None; // 声明可变变量 merged
        let mut error = None; // 声明可变变量 error
        while let Ok(result) = rx.recv() { // 模式匹配循环
            match result { // 模式匹配分支
                Ok((_, data)) => { // 返回成功结果
                    if merged.is_none() { // 条件判断
                        eprintln!( // 输出控制台信息
                            "musiclib merged: first batch after {:?} ({} songs)", // 执行语句
                            started.elapsed(), // 执行语句
                            data.songs.len() // 执行语句
                        ); // 执行语句
                    } // 结束代码块
                    merged = Some(data); // 赋值 merged
                } // 结束代码块
                Err(message) => error = Some(message), // 返回错误结果
            } // 结束代码块
        } // 结束代码块
        handle.join().ok(); // 执行语句
        let merged = merged // 绑定变量 merged
            .ok_or_else(|| error.unwrap_or_else(|| "所有音乐渠道都没有返回歌曲".to_string())) // 错误处理与转换
            .expect("综合推荐"); // 提取结果值
        assert!(!merged.songs.is_empty()); // 断言校验结果
        let providers: HashSet<Provider> = merged.songs.iter().map(|song| song.provider).collect(); // 绑定变量 providers
        assert!(providers.len() >= 2, "综合推荐应合并至少两个渠道"); // 断言校验结果
        let results = search_all_sources("简单爱 周杰伦").expect("全渠道搜歌"); // 绑定变量 results
        assert!(!results.is_empty(), "全渠道搜歌应有结果"); // 断言校验结果
        eprintln!( // 输出控制台信息
            "musiclib merged: songs={} candidates={} providers={} search={}", // 执行语句
            merged.songs.len(), // 执行语句
            merged.candidates, // 执行语句
            providers.len(), // 执行语句
            results.len() // 执行语句
        ); // 执行语句
    } // 结束代码块
} // 结束代码块
