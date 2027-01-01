//! 顶级分区与二级页面枚举，供 `wp-ui-pages` 与 `wallpaper-app` 共享。

/// 一级菜单。壁纸 / 音乐 / 视频 / 硬件 / 智能感知并列，各自带二级页。
#[derive(PartialEq, Eq, Clone, Copy, Debug)] // 派生常用特征实现
pub enum Section { // 定义枚举 Section
    Wallpaper, // 构造或分支 Wallpaper
    Music, // 构造或分支 Music
    Video, // 构造或分支 Video
    Hardware, // 构造或分支 Hardware
    Sense, // 构造或分支 Sense
    Remote, // 构造或分支 Remote
} // 结束代码块

impl Section { // 实现方法或特征
    /// 一级菜单的显示名（侧栏 / 移动端底部导航 / 顶栏面包屑共用）。
    pub fn label(self) -> &'static str { // 定义公开函数 label
        match self { // 模式匹配分支
            Section::Wallpaper => "壁纸", // 匹配分支处理
            Section::Music => "音乐", // 匹配分支处理
            Section::Video => "视频", // 匹配分支处理
            Section::Hardware => "硬件", // 匹配分支处理
            Section::Sense => "智能感知", // 匹配分支处理
            Section::Remote => "远程桌面", // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    /// 该一级菜单下的二级页，顺序即侧栏顺序。
    pub fn children(self) -> &'static [Tab] { // 定义公开函数 children
        match self { // 模式匹配分支
            Section::Wallpaper => &[ // 匹配分支处理
                Tab::Web4k, // 执行语句
                Tab::Library, // 执行语句
                Tab::Slideshow, // 执行语句
                Tab::Online, // 执行语句
                Tab::WallpaperSettings, // 执行语句
            ], // 结束代码块
            Section::Music => &[Tab::MusicLibrary, Tab::Music, Tab::MusicSettings], // 匹配分支处理
            Section::Video => &[Tab::Video, Tab::Live, Tab::VideoSettings], // 匹配分支处理
            Section::Hardware => &[ // 匹配分支处理
                Tab::Dashboard, // 执行语句
                Tab::Devices, // 执行语句
                Tab::Keyboard, // 执行语句
                Tab::Mouse, // 执行语句
                Tab::Lighting, // 执行语句
                Tab::Fan, // 执行语句
                Tab::AduGuard, // 执行语句
                Tab::HardwareSettings, // 执行语句
            ], // 结束代码块
            Section::Sense => &[Tab::Sense, Tab::Policy, Tab::SenseSettings], // 匹配分支处理
            Section::Remote => &[Tab::RemoteConnect, Tab::RemoteHost, Tab::RemoteSettings], // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    /// 从别的分区切进来时先落在哪一页。
    pub fn default_tab(self) -> Tab { // 定义公开函数 default_tab
        self.children()[0] // 调用 children
    } // 结束代码块

    /// 依次排列，侧栏按这个顺序画。
    pub const ALL: [Section; 6] = [ // 定义常量 ALL
        Section::Wallpaper, // 执行语句
        Section::Music, // 执行语句
        Section::Video, // 执行语句
        Section::Hardware, // 执行语句
        Section::Sense, // 执行语句
        Section::Remote, // 执行语句
    ]; // 执行语句
} // 结束代码块

#[derive(PartialEq, Eq, Clone, Copy, Debug)] // 派生常用特征实现
pub enum Tab { // 定义枚举 Tab
    Sense, // 构造或分支 Sense
    Policy, // 构造或分支 Policy
    Dashboard, // 构造或分支 Dashboard
    Devices, // 构造或分支 Devices
    Keyboard, // 构造或分支 Keyboard
    Mouse, // 构造或分支 Mouse
    Lighting, // 构造或分支 Lighting
    Fan, // 构造或分支 Fan
    AduGuard, // 构造或分支 AduGuard
    Web4k, // 构造或分支 Web4k
    Library, // 构造或分支 Library
    Slideshow, // 构造或分支 Slideshow
    Online, // 构造或分支 Online
    Music, // 构造或分支 Music
    MusicLibrary, // 构造或分支 MusicLibrary
    Video, // 构造或分支 Video
    Live, // 构造或分支 Live
    WallpaperSettings, // 构造或分支 WallpaperSettings
    MusicSettings, // 构造或分支 MusicSettings
    VideoSettings, // 构造或分支 VideoSettings
    HardwareSettings, // 构造或分支 HardwareSettings
    SenseSettings, // 构造或分支 SenseSettings
    RemoteConnect, // 构造或分支 RemoteConnect
    RemoteHost, // 构造或分支 RemoteHost
    RemoteSettings, // 构造或分支 RemoteSettings
    Settings, // 构造或分支 Settings
    About, // 构造或分支 About
} // 结束代码块

impl Tab { // 实现方法或特征
    /// 这个子页归属哪个一级菜单。
    pub fn section(self) -> Section { // 定义公开函数 section
        match self { // 模式匹配分支
            Tab::Web4k | Tab::Library | Tab::Slideshow | Tab::Online | Tab::WallpaperSettings => { // 匹配分支处理
                Section::Wallpaper // 执行语句
            } // 结束代码块
            Tab::Music | Tab::MusicLibrary | Tab::MusicSettings => Section::Music, // 匹配分支处理
            Tab::Video | Tab::Live | Tab::VideoSettings => Section::Video, // 匹配分支处理
            Tab::Dashboard // 执行语句
            | Tab::Devices // 执行语句
            | Tab::Keyboard // 执行语句
            | Tab::Mouse // 执行语句
            | Tab::Lighting // 执行语句
            | Tab::Fan // 执行语句
            | Tab::AduGuard // 执行语句
            | Tab::HardwareSettings => Section::Hardware, // 匹配分支处理
            Tab::Sense | Tab::Policy | Tab::SenseSettings => Section::Sense, // 匹配分支处理
            Tab::RemoteConnect | Tab::RemoteHost | Tab::RemoteSettings => Section::Remote, // 匹配分支处理
            Tab::Settings | Tab::About => Section::Wallpaper, // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    /// 每个一级菜单的「设置」页（该分区的专属配置）。
    pub fn is_section_settings(self) -> bool { // 定义公开函数 is_section_settings
        matches!( // 执行语句
            self, // 传入或列举 self
            Tab::WallpaperSettings // 执行语句
                | Tab::MusicSettings // 执行语句
                | Tab::VideoSettings // 执行语句
                | Tab::HardwareSettings // 执行语句
                | Tab::SenseSettings // 执行语句
                | Tab::RemoteSettings // 执行语句
        ) // 结束代码块
    } // 结束代码块

    /// 全局工具页（通用设置 / 关于），不属于任何业务分区。
    pub fn is_global(self) -> bool { // 定义公开函数 is_global
        matches!(self, Tab::Settings | Tab::About) // 执行语句
    } // 结束代码块

    /// 手机端全屏页标题栏文案。
    pub fn mobile_title(self) -> &'static str { // 定义公开函数 mobile_title
        match self { // 模式匹配分支
            Tab::Sense => "智能感知", // 匹配分支处理
            Tab::Policy => "锁屏策略", // 匹配分支处理
            Tab::Dashboard => "控制面板", // 匹配分支处理
            Tab::Devices => "设备", // 匹配分支处理
            Tab::Keyboard => "键盘", // 匹配分支处理
            Tab::Mouse => "鼠标", // 匹配分支处理
            Tab::Lighting => "灯效 & Aura Sync", // 匹配分支处理
            Tab::Fan => "散热 Fan Xpert", // 匹配分支处理
            Tab::AduGuard => "ADU 守护", // 匹配分支处理
            Tab::Web4k => "网上壁纸库", // 匹配分支处理
            Tab::Library => "本地壁纸库", // 匹配分支处理
            Tab::Slideshow => "轮播", // 匹配分支处理
            Tab::Online => "每日壁纸", // 匹配分支处理
            Tab::Music => "音乐播放器", // 匹配分支处理
            Tab::MusicLibrary => "音乐库", // 匹配分支处理
            Tab::Video => "视频播放器", // 匹配分支处理
            Tab::Live => "电视直播", // 匹配分支处理
            Tab::WallpaperSettings => "壁纸设置", // 匹配分支处理
            Tab::MusicSettings => "音乐设置", // 匹配分支处理
            Tab::VideoSettings => "视频设置", // 匹配分支处理
            Tab::HardwareSettings => "硬件设置", // 匹配分支处理
            Tab::SenseSettings => "识别设置", // 匹配分支处理
            Tab::RemoteConnect => "远程连接", // 匹配分支处理
            Tab::RemoteHost => "本机共享", // 匹配分支处理
            Tab::RemoteSettings => "远程设置", // 匹配分支处理
            Tab::Settings => "通用设置", // 匹配分支处理
            Tab::About => "关于", // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    /// 是否属于华硕硬件域（决定后台采样是否挂起）。
    pub fn is_hardware(self) -> bool { // 定义公开函数 is_hardware
        matches!( // 执行语句
            self, // 传入或列举 self
            Tab::Dashboard // 执行语句
                | Tab::Devices // 执行语句
                | Tab::Keyboard // 执行语句
                | Tab::Mouse // 执行语句
                | Tab::Lighting // 执行语句
                | Tab::Fan // 执行语句
                | Tab::AduGuard // 执行语句
                | Tab::HardwareSettings // 执行语句
        ) // 结束代码块
    } // 结束代码块

    /// 二级栏用的完整页面名。
    pub fn short_page(self) -> &'static str { // 定义公开函数 short_page
        match self { // 模式匹配分支
            Tab::Sense => "实时感知", // 匹配分支处理
            Tab::Policy => "锁屏策略", // 匹配分支处理
            Tab::Dashboard => "控制面板", // 匹配分支处理
            Tab::Devices => "设备清单", // 匹配分支处理
            Tab::Keyboard => "键盘", // 匹配分支处理
            Tab::Mouse => "鼠标", // 匹配分支处理
            Tab::Lighting => "灯效 & Aura", // 匹配分支处理
            Tab::Fan => "散热 Fan Xpert", // 匹配分支处理
            Tab::AduGuard => "ADU 守护", // 匹配分支处理
            Tab::Web4k => "在线壁纸库", // 匹配分支处理
            Tab::Library => "本地壁纸库", // 匹配分支处理
            Tab::Slideshow => "轮播播放", // 匹配分支处理
            Tab::Online => "每日壁纸", // 匹配分支处理
            Tab::Music => "音乐播放器", // 匹配分支处理
            Tab::MusicLibrary => "音乐库", // 匹配分支处理
            Tab::Video => "视频播放器", // 匹配分支处理
            Tab::Live => "电视直播", // 匹配分支处理
            Tab::WallpaperSettings => "壁纸设置", // 匹配分支处理
            Tab::MusicSettings => "音乐设置", // 匹配分支处理
            Tab::VideoSettings => "视频设置", // 匹配分支处理
            Tab::HardwareSettings => "硬件设置", // 匹配分支处理
            Tab::SenseSettings => "识别设置", // 匹配分支处理
            Tab::RemoteConnect => "远程连接", // 匹配分支处理
            Tab::RemoteHost => "本机共享", // 匹配分支处理
            Tab::RemoteSettings => "远程设置", // 匹配分支处理
            Tab::Settings => "通用设置", // 匹配分支处理
            Tab::About => "关于", // 匹配分支处理
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remote_section_follows_sense() {
        let sense_idx = Section::ALL.iter().position(|s| *s == Section::Sense).unwrap();
        let remote_idx = Section::ALL.iter().position(|s| *s == Section::Remote).unwrap();
        assert_eq!(remote_idx, sense_idx + 1);
        assert_eq!(
            Section::Remote.children(),
            &[Tab::RemoteConnect, Tab::RemoteHost, Tab::RemoteSettings]
        );
        assert_eq!(Tab::RemoteConnect.section(), Section::Remote);
        assert!(Tab::RemoteSettings.is_section_settings());
    }
}
