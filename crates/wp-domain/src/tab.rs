//! 顶级分区与二级页面枚举，供 `wp-ui-pages` 与 `wallpaper-app` 共享。

/// 一级菜单。壁纸 / 音乐 / 视频 / 硬件 / 智能感知并列，各自带二级页。
#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub enum Section {
    Wallpaper,
    Music,
    Video,
    Hardware,
    Sense,
}

impl Section {
    /// 一级菜单的显示名（侧栏 / 移动端底部导航 / 顶栏面包屑共用）。
    pub fn label(self) -> &'static str {
        match self {
            Section::Wallpaper => "壁纸",
            Section::Music => "音乐",
            Section::Video => "视频",
            Section::Hardware => "硬件",
            Section::Sense => "智能感知",
        }
    }

    /// 该一级菜单下的二级页，顺序即侧栏顺序。
    pub fn children(self) -> &'static [Tab] {
        match self {
            Section::Wallpaper => &[
                Tab::Web4k,
                Tab::Library,
                Tab::Slideshow,
                Tab::Online,
                Tab::WallpaperSettings,
            ],
            Section::Music => &[Tab::MusicLibrary, Tab::Music, Tab::MusicSettings],
            Section::Video => &[Tab::Video, Tab::Live, Tab::VideoSettings],
            Section::Hardware => &[
                Tab::Dashboard,
                Tab::Devices,
                Tab::Keyboard,
                Tab::Mouse,
                Tab::Lighting,
                Tab::Fan,
                Tab::AduGuard,
                Tab::HardwareSettings,
            ],
            Section::Sense => &[Tab::Sense, Tab::Policy, Tab::SenseSettings],
        }
    }

    /// 从别的分区切进来时先落在哪一页。
    pub fn default_tab(self) -> Tab {
        self.children()[0]
    }

    /// 依次排列，侧栏按这个顺序画。
    pub const ALL: [Section; 5] = [
        Section::Wallpaper,
        Section::Music,
        Section::Video,
        Section::Hardware,
        Section::Sense,
    ];
}

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub enum Tab {
    Sense,
    Policy,
    Dashboard,
    Devices,
    Keyboard,
    Mouse,
    Lighting,
    Fan,
    AduGuard,
    Web4k,
    Library,
    Slideshow,
    Online,
    Music,
    MusicLibrary,
    Video,
    Live,
    WallpaperSettings,
    MusicSettings,
    VideoSettings,
    HardwareSettings,
    SenseSettings,
    Settings,
    About,
}

impl Tab {
    /// 这个子页归属哪个一级菜单。
    pub fn section(self) -> Section {
        match self {
            Tab::Web4k | Tab::Library | Tab::Slideshow | Tab::Online | Tab::WallpaperSettings => {
                Section::Wallpaper
            }
            Tab::Music | Tab::MusicLibrary | Tab::MusicSettings => Section::Music,
            Tab::Video | Tab::Live | Tab::VideoSettings => Section::Video,
            Tab::Dashboard
            | Tab::Devices
            | Tab::Keyboard
            | Tab::Mouse
            | Tab::Lighting
            | Tab::Fan
            | Tab::AduGuard
            | Tab::HardwareSettings => Section::Hardware,
            Tab::Sense | Tab::Policy | Tab::SenseSettings => Section::Sense,
            Tab::Settings | Tab::About => Section::Wallpaper,
        }
    }

    /// 每个一级菜单的「设置」页（该分区的专属配置）。
    pub fn is_section_settings(self) -> bool {
        matches!(
            self,
            Tab::WallpaperSettings
                | Tab::MusicSettings
                | Tab::VideoSettings
                | Tab::HardwareSettings
                | Tab::SenseSettings
        )
    }

    /// 全局工具页（通用设置 / 关于），不属于任何业务分区。
    pub fn is_global(self) -> bool {
        matches!(self, Tab::Settings | Tab::About)
    }

    /// 手机端全屏页标题栏文案。
    pub fn mobile_title(self) -> &'static str {
        match self {
            Tab::Sense => "智能感知",
            Tab::Policy => "锁屏策略",
            Tab::Dashboard => "控制面板",
            Tab::Devices => "设备",
            Tab::Keyboard => "键盘",
            Tab::Mouse => "鼠标",
            Tab::Lighting => "灯效 & Aura Sync",
            Tab::Fan => "散热 Fan Xpert",
            Tab::AduGuard => "ADU 守护",
            Tab::Web4k => "网上壁纸库",
            Tab::Library => "本地壁纸库",
            Tab::Slideshow => "轮播",
            Tab::Online => "每日壁纸",
            Tab::Music => "音乐播放器",
            Tab::MusicLibrary => "音乐库",
            Tab::Video => "视频播放器",
            Tab::Live => "电视直播",
            Tab::WallpaperSettings => "壁纸设置",
            Tab::MusicSettings => "音乐设置",
            Tab::VideoSettings => "视频设置",
            Tab::HardwareSettings => "硬件设置",
            Tab::SenseSettings => "识别设置",
            Tab::Settings => "通用设置",
            Tab::About => "关于",
        }
    }

    /// 是否属于华硕硬件域（决定后台采样是否挂起）。
    pub fn is_hardware(self) -> bool {
        matches!(
            self,
            Tab::Dashboard
                | Tab::Devices
                | Tab::Keyboard
                | Tab::Mouse
                | Tab::Lighting
                | Tab::Fan
                | Tab::AduGuard
                | Tab::HardwareSettings
        )
    }

    /// 二级栏用的完整页面名。
    pub fn short_page(self) -> &'static str {
        match self {
            Tab::Sense => "实时感知",
            Tab::Policy => "锁屏策略",
            Tab::Dashboard => "控制面板",
            Tab::Devices => "设备清单",
            Tab::Keyboard => "键盘",
            Tab::Mouse => "鼠标",
            Tab::Lighting => "灯效 & Aura",
            Tab::Fan => "散热 Fan Xpert",
            Tab::AduGuard => "ADU 守护",
            Tab::Web4k => "在线壁纸库",
            Tab::Library => "本地壁纸库",
            Tab::Slideshow => "轮播播放",
            Tab::Online => "每日壁纸",
            Tab::Music => "音乐播放器",
            Tab::MusicLibrary => "音乐库",
            Tab::Video => "视频播放器",
            Tab::Live => "电视直播",
            Tab::WallpaperSettings => "壁纸设置",
            Tab::MusicSettings => "音乐设置",
            Tab::VideoSettings => "视频设置",
            Tab::HardwareSettings => "硬件设置",
            Tab::SenseSettings => "识别设置",
            Tab::Settings => "通用设置",
            Tab::About => "关于",
        }
    }
}
