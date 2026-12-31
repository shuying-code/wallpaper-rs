//! Minimal honest stubs compiled ONLY when optional Cargo features
//! (`sense`, `peripherals`, `live`) are disabled (e.g. `--no-default-features`).
//! Default desktop builds do not compile any module from this file.

#[cfg(not(feature = "sense"))]
pub mod sense_stub {
    use std::sync::atomic::AtomicBool;
    use std::sync::mpsc::{self, Receiver};
    use std::sync::Arc;
    use std::time::Instant;
    use wp_domain::config::{LockAction, SenseCfg};
    pub use wp_domain::contracts::sense::{FaceHit, Presence, SenseStatus};
    pub use wp_domain::domain::sense::model::FaceModelKind;
    pub use wp_domain::domain::sense::stats::DailyStats;

    pub mod face {
        use std::path::PathBuf;
        use wp_domain::config::config_dir;
        pub use wp_domain::contracts::sense::FacePose;
        use wp_domain::domain::sense::model::FaceModelKind;

        #[derive(Clone, Debug, Default)]
        pub struct FaceProfile {
            pub name: String,
            pub embeddings: Vec<Vec<f32>>,
            pub model: FaceModelKind,
            pub thumbnail: Option<String>,
            pub created_ms: u64,
            pub updated_ms: u64,
        }

        #[derive(Clone, Debug, Default)]
        pub struct FaceStore {
            pub version: u32,
            pub faces: Vec<FaceProfile>,
        }

        impl FaceStore {
            pub fn gallery_path() -> PathBuf {
                config_dir().join("faces").join("gallery.json")
            }
            pub fn face_dir() -> PathBuf {
                config_dir().join("faces")
            }
            pub fn load() -> Self {
                Self::default()
            }
            pub fn names(&self) -> Vec<String> {
                Vec::new()
            }
            pub fn has_model(&self, _model: FaceModelKind) -> bool {
                false
            }
            pub fn faces_for(&self, _model: FaceModelKind) -> Vec<&FaceProfile> {
                Vec::new()
            }
            pub fn upsert(
                &mut self,
                _name: &str,
                _model: FaceModelKind,
                _embeddings: Vec<Vec<f32>>,
                _thumbnail: Option<&image::RgbImage>,
            ) -> Result<(), String> {
                Ok(())
            }
            pub fn remove_name(&mut self, _name: &str) -> usize {
                0
            }
            pub fn save(&self) -> Result<(), String> {
                Ok(())
            }
        }
    }

    pub mod blur {
        use std::path::PathBuf;
        use std::sync::mpsc::{self, Receiver};
        pub fn apply_async(_src: PathBuf) -> Receiver<Result<PathBuf, String>> {
            let (tx, rx) = mpsc::channel();
            let _ = tx.send(Err("当前构建未启用 sense 特性".to_string()));
            rx
        }
        pub fn restore_async(_src: PathBuf) -> Receiver<Result<(), String>> {
            let (tx, rx) = mpsc::channel();
            let _ = tx.send(Ok(()));
            rx
        }
    }

    pub mod camera {
        use super::face::{FacePose, FaceStore};
        use image::RgbImage;
        use std::sync::{Arc, RwLock};
        use wp_domain::config::SenseCfg;
        use wp_domain::domain::sense::model::FaceModelKind;

        pub const ENROLL_POSES: [FacePose; 5] = [
            FacePose::Front,
            FacePose::Left,
            FacePose::Right,
            FacePose::Up,
            FacePose::Down,
        ];

        #[derive(Clone, Debug, PartialEq)]
        pub struct Detection {
            pub name: String,
            pub similarity: f32,
            pub authorized: bool,
            pub enrolled: bool,
            pub verified: bool,
            pub intruder: bool,
            pub known_faces: usize,
            pub unknown_faces: usize,
            pub scanned: bool,
            pub bbox: (f32, f32, f32, f32),
            pub detection_score: f32,
            pub face_count: usize,
        }

        #[derive(Clone)]
        pub struct CamUpdate {
            pub width: u32,
            pub height: u32,
            pub rgb: Arc<Vec<u8>>,
            pub compute_backend: String,
            pub detection: Option<Detection>,
            pub verification: Option<Detection>,
            pub verify_attempt: bool,
            pub latency_ms: u32,
            pub fps: f32,
        }

        pub enum CamMsg {
            Frame(Box<CamUpdate>),
            Status(String),
            ModelMissing(String),
            Failed(String),
            EnrollProgress {
                name: String,
                samples: usize,
                needed: usize,
                pose: FacePose,
                hint: String,
            },
            Enrolled {
                name: String,
                embeddings: Vec<(FaceModelKind, Vec<Vec<f32>>)>,
                thumbnail: RgbImage,
            },
            EnrollFailed {
                name: String,
                error: String,
            },
        }

        pub struct CameraWorker {
            pub device: String,
        }

        impl CameraWorker {
            pub fn start(_cfg: &SenseCfg, _gallery: Arc<RwLock<FaceStore>>) -> Result<Self, String> {
                Err("当前构建未启用 sense 特性".to_string())
            }
            pub fn poll(&self) -> Option<CamMsg> {
                None
            }
            pub fn begin_enroll(&self, _name: impl Into<String>) -> bool {
                false
            }
            pub fn cancel_enroll(&self) -> bool {
                false
            }
            pub fn reset_tracking(&self) {}
            pub fn set_thresholds(&self, _sface: f32, _arcface: f32) {}
            pub fn verify_once(&self) {}
            pub fn stop(&self) {}
        }
    }

    #[derive(Clone, Debug)]
    pub enum SenseEvent {
        Face(FaceHit),
        NoFace,
        CameraLost,
        InputActivity,
        Tick,
        ManualLock,
        VerificationFailed(u32),
        ManualPresent,
    }

    #[derive(Clone, Debug, PartialEq)]
    pub enum SenseEffect {
        EnterCountdown(u32),
        CancelCountdown,
        Lock,
        Unlock,
        BlurWallpaper(bool),
        Log(String),
    }

    #[derive(Clone, Debug, Default)]
    pub struct SenseEngine;

    impl SenseEngine {
        pub fn presence(&self) -> Presence {
            Presence::Unknown
        }
        pub fn step(&mut self, _now: Instant, _ev: &SenseEvent, _cfg: &SenseCfg) -> Vec<SenseEffect> {
            Vec::new()
        }
        pub fn status(&self, _now: Instant) -> SenseStatus {
            SenseStatus::default()
        }
    }

    pub fn foreground_fullscreen() -> bool {
        false
    }
    pub fn prefetch_runtime(_cancel: Arc<AtomicBool>) -> Result<String, String> {
        Err("当前构建未启用 sense 特性".to_string())
    }
    pub fn prefetch_runtime_manual(_cancel: Arc<AtomicBool>) -> Result<String, String> {
        Err("当前构建未启用 sense 特性".to_string())
    }
    pub fn runtime_present() -> bool {
        false
    }
    pub fn run_lock_actions(_actions: &[LockAction]) -> Vec<(LockAction, Result<(), String>)> {
        Vec::new()
    }
    pub fn wake_screen() -> Result<(), String> {
        Err("当前构建未启用 sense 特性".to_string())
    }
    #[allow(dead_code)]
    fn _unused_rx() -> Receiver<()> {
        let (_tx, rx) = mpsc::channel();
        rx
    }
}

#[cfg(not(feature = "peripherals"))]
pub mod hw_stub {
    use std::path::PathBuf;
    use wp_domain::config::{AduGuardCfg, ArmouryCfg, KeyBindingCfg};
    pub use wp_domain::contracts::hardware::{
        AduGuardSnapshot, AuraSnapshot, FanSnapshot, SystemSnapshot,
    };

    pub struct ArmouryWorker {
        pub snap_aura: AuraSnapshot,
        pub snap_fans: FanSnapshot,
        pub snap_keyboard: keyboard::KeyboardSnapshot,
        pub snap_mouse: mouse::MouseSnapshot,
        pub snap_system: SystemSnapshot,
    }

    impl ArmouryWorker {
        pub fn start(_cfg: ArmouryCfg) -> Self {
            Self {
                snap_aura: AuraSnapshot::default(),
                snap_fans: FanSnapshot::default(),
                snap_keyboard: keyboard::KeyboardSnapshot::default(),
                snap_mouse: mouse::MouseSnapshot::default(),
                snap_system: SystemSnapshot::default(),
            }
        }
        pub fn poll(&mut self) {}
        pub fn request_refresh(&self) {}
        pub fn update_cfg(&self, _cfg: ArmouryCfg) {}
        pub fn set_active(&self, _on: bool) {}
        pub fn stop(&self) {}
    }

    pub mod adu_guard {
        use super::*;
        pub struct AduGuardWorker;
        impl AduGuardWorker {
            pub fn start(_cfg: AduGuardCfg, _path: PathBuf) -> Self {
                Self
            }
            pub fn snapshot(&self) -> AduGuardSnapshot {
                AduGuardSnapshot::default()
            }
            pub fn update_cfg(&self, _cfg: AduGuardCfg) {}
            pub fn request_check(&self) {}
            pub fn request_kill(&self, _pid: Option<u32>) {}
            pub fn clear_history(&self) {}
            pub fn stop(&self) {}
        }
    }

    pub mod aura {
        use std::sync::mpsc::{self, Receiver};
        use wp_domain::config::ArmouryCfg;
        pub fn apply_async(_cfg: ArmouryCfg) -> Receiver<Result<(), String>> {
            let (tx, rx) = mpsc::channel();
            let _ = tx.send(Err("当前构建未启用 peripherals 特性".to_string()));
            rx
        }
        pub fn cleanup_stale_files() {}
    }

    pub mod keyboard {
        use super::*;
        pub use wp_domain::contracts::hardware::keyboard::*;
        pub fn apply_lighting(_cfg: &ArmouryCfg) -> Result<String, String> {
            Err("当前构建未启用 peripherals 特性".to_string())
        }
        pub fn apply_performance(_cfg: &ArmouryCfg) -> Result<String, String> {
            Err("当前构建未启用 peripherals 特性".to_string())
        }
        pub fn apply_dot_light(_cfg: &ArmouryCfg) -> Result<String, String> {
            Err("当前构建未启用 peripherals 特性".to_string())
        }
        pub fn apply_macros(_cfg: &ArmouryCfg) -> Result<String, String> {
            Err("当前构建未启用 peripherals 特性".to_string())
        }
        pub fn apply_keymap(
            _layer: u8,
            _index: u16,
            _binding: &KeyBindingCfg,
        ) -> Result<String, String> {
            Err("当前构建未启用 peripherals 特性".to_string())
        }
        pub fn apply_factory_reset() -> Result<String, String> {
            Err("当前构建未启用 peripherals 特性".to_string())
        }
    }

    pub mod mouse {
        use super::*;
        pub use wp_domain::contracts::hardware::mouse::*;
        pub fn apply_dpi(_cfg: &ArmouryCfg) -> Result<String, String> {
            Err("当前构建未启用 peripherals 特性".to_string())
        }
        pub fn apply_lighting(_cfg: &ArmouryCfg) -> Result<String, String> {
            Err("当前构建未启用 peripherals 特性".to_string())
        }
        pub fn apply_performance(_cfg: &ArmouryCfg) -> Result<String, String> {
            Err("当前构建未启用 peripherals 特性".to_string())
        }
        pub fn apply_matrix(_cfg: &ArmouryCfg) -> Result<String, String> {
            Err("当前构建未启用 peripherals 特性".to_string())
        }
        pub fn apply_profile(_profile: u8) -> Result<String, String> {
            Err("当前构建未启用 peripherals 特性".to_string())
        }
        pub fn apply_os(_cfg: &ArmouryCfg) -> Result<String, String> {
            Err("当前构建未启用 peripherals 特性".to_string())
        }
        pub fn apply_factory_reset() -> Result<String, String> {
            Err("当前构建未启用 peripherals 特性".to_string())
        }
    }
}

#[cfg(not(feature = "peripherals"))]
pub mod media_stub {
    use std::path::{Path, PathBuf};
    use std::sync::mpsc::{self, Receiver};
    pub use wp_domain::contracts::media::{format_time, Kind, Library, State, Track};

    pub struct Mpv {
        pub state: State,
    }

    impl Mpv {
        pub fn start(_video: bool) -> Result<Self, String> {
            Err("当前构建未启用 peripherals 特性".to_string())
        }
        pub fn play(&mut self, _path: &Path) -> Result<(), String> {
            Err("当前构建未启用 peripherals 特性".to_string())
        }
        pub fn play_url(&mut self, _url: &str, _title: &str, _source: &str) -> Result<(), String> {
            Err("当前构建未启用 peripherals 特性".to_string())
        }
        pub fn set_source(&mut self, _source: &str) {}
        pub fn toggle_pause(&mut self) -> Result<(), String> {
            Ok(())
        }
        pub fn set_paused(&mut self, _paused: bool) -> Result<(), String> {
            Ok(())
        }
        pub fn seek(&mut self, _seconds: f64) -> Result<(), String> {
            Ok(())
        }
        pub fn set_volume(&mut self, _volume: f64) -> Result<(), String> {
            Ok(())
        }
        pub fn toggle_mute(&mut self) -> Result<(), String> {
            Ok(())
        }
        pub fn set_muted(&mut self, _muted: bool) -> Result<(), String> {
            Ok(())
        }
        pub fn stop(&mut self) -> Result<(), String> {
            Ok(())
        }
        pub fn toggle_fullscreen(&mut self) -> Result<(), String> {
            Ok(())
        }
        pub fn set_fullscreen(&mut self, _fullscreen: bool) -> Result<(), String> {
            Ok(())
        }
        pub fn poll(&mut self) {}
        pub fn is_running(&mut self) -> bool {
            false
        }
        pub fn take_ended(&mut self) -> bool {
            false
        }
    }

    #[derive(Clone, Debug, Default)]
    pub struct Selection {
        pub audio: Option<u64>,
        pub video: Option<u64>,
    }

    impl Selection {
        pub fn get(&self, kind: Kind) -> Option<u64> {
            match kind {
                Kind::Audio => self.audio,
                Kind::Video => self.video,
            }
        }
        pub fn set(&mut self, kind: Kind, id: Option<u64>) {
            match kind {
                Kind::Audio => self.audio = id,
                Kind::Video => self.video = id,
            }
        }
    }

    pub fn available() -> bool {
        false
    }
    pub fn next_index(_len: usize, _cur: Option<usize>, _step: isize, _repeat: bool) -> Option<usize> {
        None
    }
    pub fn scan_libraries_async(
        _audio_dirs: Vec<PathBuf>,
        _video_dirs: Vec<PathBuf>,
    ) -> Receiver<Library> {
        let (tx, rx) = mpsc::channel();
        let _ = tx.send(Library::default());
        rx
    }

    pub mod musiclib {
        pub use wp_domain::contracts::media::{
            MusicLibraryView, Provider, SearchView, Song, TagGroup, ViewMode, MUSIC_LIBRARY_SOURCE,
        };

        pub enum Event {
            CategoriesLoaded,
            SongsLoaded,
            SearchLoaded { count: usize },
            SearchFailed { error: String },
            PlayReady { song: Song, url: String },
            PlayFailed { song: Song, error: String },
        }

        #[derive(Default)]
        pub struct SearchState {
            pub open: bool,
            pub keyword: String,
            pub origin_title: String,
            pub results: Vec<Song>,
            pub loading: bool,
            pub error: Option<String>,
        }

        #[derive(Default)]
        pub struct MusicLibrary {
            pub view: ViewMode,
            pub groups: Vec<TagGroup>,
            pub group: usize,
            pub tag: String,
            pub songs: Vec<Song>,
            pub current: Option<Song>,
            pub loading_categories: bool,
            pub loading_songs: bool,
            pub refining: bool,
            pub error: Option<String>,
            pub info: String,
            pub play_error: Option<String>,
            pub pending_play: Option<Song>,
            pub search: SearchState,
        }

        impl MusicLibrary {
            pub fn new() -> Self {
                Self::default()
            }
            pub fn as_view(&self) -> MusicLibraryView<'_> {
                MusicLibraryView {
                    view: self.view,
                    groups: &self.groups,
                    group: self.group,
                    tag: &self.tag,
                    songs: &self.songs,
                    current: self.current.as_ref(),
                    loading_categories: false,
                    loading_songs: false,
                    refining: false,
                    error: self.error.as_deref(),
                    info: &self.info,
                    play_error: self.play_error.as_deref(),
                    search: SearchView {
                        open: false,
                        keyword: "",
                        origin_title: "",
                        results: &[],
                        loading: false,
                        error: None,
                    },
                }
            }
            pub fn active_tag_name(&self) -> String {
                self.groups
                    .iter()
                    .flat_map(|g| g.tags.iter())
                    .find(|t| t.id == self.tag)
                    .map(|t| t.name.clone())
                    .unwrap_or_else(|| "推荐".to_string())
            }
            pub fn ensure_loaded(&mut self) {}
            pub fn select_group(&mut self, _index: usize) {}
            pub fn select_tag(&mut self, _tag_id: &str) {}
            pub fn refresh(&mut self) {}
            pub fn song_at(&self, _index: usize) -> Option<Song> {
                None
            }
            pub fn start_play(&mut self, _song: Song) {}
            pub fn start_search_play(&mut self, _index: usize) -> Option<Song> {
                None
            }
            pub fn search_keyword(&mut self, _keyword: &str) {}
            pub fn search_song(&mut self, _song: &Song) {}
            pub fn close_search(&mut self) {}
            pub fn mark_playing(&mut self, _song: Song) {}
            pub fn clear_playback(&mut self) {}
            pub fn step_target(&self, _step: isize, _repeat: bool) -> Option<Song> {
                None
            }
            pub fn poll(&mut self) -> Vec<Event> {
                Vec::new()
            }
            pub fn set_search_keyword(&mut self, _keyword: String) {}
        }
    }
}

#[cfg(not(feature = "live"))]
pub mod live_stub {
    pub use wp_domain::contracts::live::{LivePhase, LiveSnapshot};
    use wp_domain::domain::live::model::Channel;

    #[derive(Default)]
    pub struct LiveController {
        channels: Vec<Channel>,
    }

    impl LiveController {
        pub fn new() -> Self {
            Self::default()
        }
        pub fn channels(&self) -> &[Channel] {
            &self.channels
        }
        pub fn channel(&self, _pid: &str) -> Option<&Channel> {
            None
        }
        pub fn snapshot(&self) -> LiveSnapshot {
            LiveSnapshot::default()
        }
        pub fn play(&mut self, _pid: &str) {}
        pub fn switch_channel(&mut self, _pid: &str) {}
        pub fn set_quality(&mut self, _def: &str) {}
        pub fn stop(&mut self) {}
        pub fn tick(&mut self) {}
        pub fn set_volume(&mut self, _vol: f64) {}
        pub fn toggle_mute(&mut self) {}
        pub fn set_fullscreen(&mut self, _fs: bool) {}
    }
}

#[cfg(not(feature = "peripherals"))]
pub mod report_stub {
    use eframe::egui;
    pub const ISSUES_URL: &str = "https://github.com/shuying-code/wallpaper-rs/issues";
    pub fn install(_enabled: bool, _token: String) {}
    pub fn bind_ui(_ctx: egui::Context) {}
    pub fn set_ui_idle(_idle: bool) {}
    pub fn set_ui_visible(_visible: bool) {}
    pub fn set_main_window(_hwnd: isize) {}
    pub fn heartbeat() {}
    pub fn reset_heartbeat() {}
    pub fn note(_msg: &str) {}
    pub fn thread_state(_thread: &str, _stage: &str, _active: bool) {}
    pub fn app_state(_mode: &str, _running: bool, _playlist_len: usize, _current: &std::path::Path) {}
    pub fn set_enabled(_v: bool) {}
    pub fn set_scene(_s: &str) {}
    pub fn report_error(_source: &str, _msg: &str) {}
    pub fn report_manual() {}
    pub fn report_manual_with_text(_user_text: &str) {}
    pub fn log_path() -> std::path::PathBuf {
        wp_domain::config::config_dir().join("logs").join("report.log")
    }
    pub fn has_token() -> bool {
        false
    }
}

pub mod pages_stub {
    pub use wp_ui_pages::{
        EnrollView, FaceCardView, FaceModelStatusView, HardwareView, PageAction, SenseView,
    };

    #[cfg(feature = "peripherals")]
    pub use wp_ui_pages::{hardware, media};
    #[cfg(feature = "sense")]
    pub use wp_ui_pages::sense;
    #[cfg(feature = "live")]
    pub use wp_ui_pages::live;

    #[cfg(not(feature = "peripherals"))]
    pub mod hardware {
        use super::{HardwareView, PageAction};
        use eframe::egui;
        use wp_domain::config::ArmouryCfg;
        use wp_domain::tab::Tab;

        pub struct HwCtx<'a> {
            pub view: &'a HardwareView,
            pub cfg: &'a mut ArmouryCfg,
            pub actions: &'a mut Vec<PageAction>,
            pub compact: bool,
            pub applying: bool,
            pub apply_msg: Option<(bool, String)>,
            pub keyboard_applying: bool,
            pub keyboard_apply_msg: Option<(bool, String)>,
            pub mouse_applying: bool,
            pub mouse_apply_msg: Option<(bool, String)>,
        }

        pub fn mobile_notice(ui: &mut egui::Ui, _tab: Tab) {
            ui.label("当前构建未启用 peripherals 特性。");
        }
        pub mod adu_guard {
            pub fn ui(_ctx: &mut super::HwCtx, ui: &mut eframe::egui::Ui) {
                ui.label("当前构建未启用 peripherals 特性。");
            }
        }
        pub mod dashboard {
            pub fn ui(_ctx: &mut super::HwCtx, ui: &mut eframe::egui::Ui) {
                ui.label("当前构建未启用 peripherals 特性。");
            }
        }
        pub mod devices {
            pub fn ui(_ctx: &mut super::HwCtx, ui: &mut eframe::egui::Ui) {
                ui.label("当前构建未启用 peripherals 特性。");
            }
        }
        pub mod fan {
            pub fn ui(_ctx: &mut super::HwCtx, ui: &mut eframe::egui::Ui) {
                ui.label("当前构建未启用 peripherals 特性。");
            }
        }
        pub mod keyboard {
            pub fn ui(_ctx: &mut super::HwCtx, ui: &mut eframe::egui::Ui) {
                ui.label("当前构建未启用 peripherals 特性。");
            }
        }
        pub mod lighting {
            pub fn ui(_ctx: &mut super::HwCtx, ui: &mut eframe::egui::Ui) {
                ui.label("当前构建未启用 peripherals 特性。");
            }
        }
        pub mod mouse {
            pub fn ui(_ctx: &mut super::HwCtx, ui: &mut eframe::egui::Ui) {
                ui.label("当前构建未启用 peripherals 特性。");
            }
        }
    }

    #[cfg(not(feature = "peripherals"))]
    pub mod media {
        use wp_domain::config::MediaCfg;
        use wp_domain::contracts::media::{Kind, Library, State};

        #[derive(Clone, Debug, PartialEq)]
        pub enum MediaAction {
            PickFolder(Kind),
            RemoveFolder(Kind, usize),
            Rescan(Kind),
            Play(Kind, u64),
            Toggle,
            Next,
            Prev,
            Seek(f64),
            Volume(Kind, f64),
            Mute(Kind),
            Stop,
            Save,
            OpenMedia(Kind, u64),
            Reveal(Kind, u64),
            Fullscreen,
        }

        pub struct MediaCtx<'a> {
            pub kind: Kind,
            pub cfg: &'a mut MediaCfg,
            pub lib: &'a Library,
            pub state: &'a State,
            pub selected: Option<u64>,
            pub playing_id: Option<u64>,
            pub actions: &'a mut Vec<MediaAction>,
            pub compact: bool,
            pub scanning: bool,
            pub mpv_ready: bool,
            pub error: Option<String>,
            pub source: &'a str,
        }

        pub mod music {
            pub fn ui(_ctx: &mut super::MediaCtx, ui: &mut eframe::egui::Ui) {
                ui.label("当前构建未启用 peripherals 特性。");
            }
        }
        pub mod video {
            pub fn ui(_ctx: &mut super::MediaCtx, ui: &mut eframe::egui::Ui) {
                ui.label("当前构建未启用 peripherals 特性。");
            }
        }
        pub mod library {
            use eframe::egui;
            use std::collections::HashMap;
            use wp_domain::contracts::media::{MusicLibraryView, State, ViewMode};

            #[derive(Clone, Debug, PartialEq)]
            pub enum MusicLibraryAction {
                SelectGroup(usize),
                SelectTag(String),
                SetView(ViewMode),
                Refresh,
                SearchInput(String),
                SubmitSearch,
                Play(usize),
                SearchSong(usize),
                PlaySearch(usize),
                CloseSearch,
                Toggle,
                Prev,
                Next,
                Stop,
                Seek(f64),
                Volume(f64),
                Mute,
            }

            pub struct LibraryCtx<'a> {
                pub lib: MusicLibraryView<'a>,
                pub state: &'a State,
                pub covers: &'a HashMap<String, Option<egui::TextureHandle>>,
                pub compact: bool,
                pub mpv_ready: bool,
                pub actions: &'a mut Vec<MusicLibraryAction>,
                pub cover_requests: &'a mut Vec<(String, String)>,
            }

            pub fn ui(_ctx: &mut LibraryCtx, ui: &mut egui::Ui) {
                ui.label("当前构建未启用 peripherals 特性。");
            }
        }
    }

    #[cfg(not(feature = "sense"))]
    pub mod sense {
        use super::{PageAction, SenseView};
        use wp_domain::config::SenseCfg;

        pub struct SenseCtx<'a> {
            pub view: &'a SenseView,
            pub cfg: &'a mut SenseCfg,
            pub actions: &'a mut Vec<PageAction>,
            pub compact: bool,
        }

        pub mod monitor {
            pub fn ui(_ctx: &mut super::SenseCtx, ui: &mut eframe::egui::Ui) {
                ui.label("当前构建未启用 sense 特性。");
            }
        }
        pub mod policy {
            pub fn ui(_ctx: &mut super::SenseCtx, ui: &mut eframe::egui::Ui) {
                ui.label("当前构建未启用 sense 特性。");
            }
        }
    }

    #[cfg(not(feature = "live"))]
    pub mod live {
        use eframe::egui;
        use wp_domain::contracts::live::LiveSnapshot;
        use wp_domain::domain::live::model::Channel;

        #[derive(Clone, Debug, Default)]
        pub struct LiveUiState {
            pub filter: usize,
            pub query: String,
            pub selected_pid: Option<String>,
        }

        #[derive(Clone, Debug, PartialEq, Eq)]
        pub enum LiveAction {
            Play(String),
            Switch(String),
            Quality(String),
            Stop,
            Fullscreen,
            Windowed,
            Volume(u32),
            ToggleMute,
        }

        pub fn ui(
            ui: &mut egui::Ui,
            _snapshot: &LiveSnapshot,
            _channels: &[Channel],
            _state: &mut LiveUiState,
            _actions: &mut Vec<LiveAction>,
            _compact: bool,
        ) {
            ui.label("当前构建未启用 live 特性。");
        }
    }
}
