//! 智能感知纯状态快照与枚举契约。

use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Presence {
    /// 启动后尚未拿到首帧，绝不触发锁屏。
    #[default]
    Unknown,
    /// 在场（含短时丢帧宽限）。
    Present,
    /// 已判定离开，正在倒计时。
    Countdown,
    /// 已锁定。
    Locked,
    /// 检测到未授权人脸：已锁定，已录入本人出现时仍可解除。
    Stranger,
}

impl Presence {
    pub fn label(self) -> &'static str {
        match self {
            Presence::Unknown => "等待首帧",
            Presence::Present => "在场",
            Presence::Countdown => "正在离开",
            Presence::Locked => "已锁定",
            Presence::Stranger => "陌生人",
        }
    }
}

/// 一次识别结果。
#[derive(Clone, Debug)]
pub struct FaceHit {
    pub name: String,
    /// 余弦相似度，0–1。
    pub similarity: f32,
    /// 是否通过相似度阈值，可作为授权人脸处理。
    pub authorized: bool,
    /// 是否确实命中本地已录入的人脸。人脸库为空时仅用于在场检测，
    /// 即使 `authorized` 为真也不得触发自动解锁。
    pub enrolled: bool,
    /// 是否来自一次真正的身份验证。摄像头逐帧的「检测到人脸」只是在场判定，
    /// `verified = false`，不能覆盖上一次已验证的姓名与相似度。
    pub verified: bool,
    /// 是否确认存在未授权人脸；只有画面中没有已录入本人时才会触发陌生人锁屏。
    /// 单纯的“这次没认出来”（例如离得太远、背光）只算验证失败，不误锁本人。
    pub intruder: bool,
}

/// 喂给状态机的事件。
#[derive(Clone, Debug)]
pub enum SenseEvent {
    /// 检测到一张人脸。
    Face(FaceHit),
    /// 本帧没有检测到人脸。
    NoFace,
    /// 摄像头不可用：暂停感知并取消倒计时，但不执行锁屏。
    CameraLost,
    /// 键鼠 / 触控有输入。
    InputActivity,
    /// 时间推进（由 UI 每帧调用，内部按 wall clock 计算）。
    Tick,
    /// 用户手动「立即锁定」。
    ManualLock,
    /// 连续多次定时身份验证未通过，立即锁定。
    VerificationFailed(u32),
    /// 用户手动「我还在」。
    ManualPresent,
}

/// 状态机输出的副作用，由 UI / 执行器消费。
#[derive(Clone, Debug, PartialEq)]
pub enum SenseEffect {
    /// 进入倒计时，附剩余秒数。
    EnterCountdown(u32),
    /// 取消倒计时（人回来了）。
    CancelCountdown,
    /// 立即执行锁定动作序列。
    Lock,
    /// 识别到已授权本人，解除应用锁屏（或唤醒系统锁屏）。
    Unlock,
    /// 壁纸虚化开关。
    BlurWallpaper(bool),
    /// 记录一条事件。
    Log(String),
}

/// 对外只读状态，供 UI 渲染。
#[derive(Clone, Debug, Default)]
pub struct SenseStatus {
    pub presence: Presence,
    /// 连续在场的时长。
    pub present_for: Duration,
    /// 连续未检测到人脸的时长。
    pub away_for: Duration,
    /// 当前识别到的人脸。
    pub face: Option<FaceHit>,
    /// 倒计时总时长（秒）。
    pub countdown_total: u32,
    /// 距离锁屏还剩多久。
    pub countdown_left: Duration,
    /// 最近一条事件文案。
    pub last_event: String,
    /// 当前是否因陌生人脸锁定；已录入本人出现后可解除。
    pub stranger_latched: bool,
}


/// 录入时要求用户完成的姿态。多角度样本能显著提升侧脸、低头和不同
/// 光照下的命中率，避免 5 张几乎相同的正脸样本。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FacePose {
    #[default]
    Front,
    Left,
    Right,
    Up,
    Down,
}

impl FacePose {
    pub fn label(self) -> &'static str {
        match self {
            FacePose::Front => "正面",
            FacePose::Left => "左侧",
            FacePose::Right => "右侧",
            FacePose::Up => "稍微抬头",
            FacePose::Down => "稍微低头",
        }
    }

    pub fn instruction(self) -> &'static str {
        match self {
            FacePose::Front => "请正对摄像头，眼睛看向镜头",
            FacePose::Left => "请把头转向画面左侧，让鼻尖靠近画面左边",
            FacePose::Right => "请把头转向画面右侧，让鼻尖靠近画面右边",
            FacePose::Up => "请稍微抬头，让下巴离镜头远一点",
            FacePose::Down => "请稍微低头，让额头靠近镜头",
        }
    }

    /// 取景画面中的短动作提示，始终以“请”开头，避免用户只看到
    /// 模糊的角度名称却不知道该往哪边动。
    pub fn action(self) -> &'static str {
        match self {
            FacePose::Front => "请正视镜头",
            FacePose::Left => "请把脸转向画面左侧",
            FacePose::Right => "请把脸转向画面右侧",
            FacePose::Up => "请稍微抬头",
            FacePose::Down => "请稍微低头",
        }
    }
}
