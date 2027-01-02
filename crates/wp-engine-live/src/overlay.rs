//! 播放器悬浮控制面板：频道切换、清晰度、窗口模式与退出。
//!
//! 面板由独立 WebView2 窗口承载，显示在 mpv / 官方播放器画面之上；所有
//! 操作只向宿主发送意图，真正的频道导航与清晰度请求仍由会话层校验。

use wp_domain::domain::live::model::{ChannelCatalog, OverlayState}; // 引入模块 wp_domain::domain::live::model::
use serde::Serialize; // 引入模块 serde::Serialize

const OVERLAY_TEMPLATE: &str = r#"<!doctype html>
<html lang="zh-CN">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<style>
:root {
  color-scheme: dark;
  --line: rgba(255,255,255,.12);
  --text: #edf5ff;
  --muted: #94a6b8;
  --accent: #6aa9ff;
  --accent-soft: rgba(74,144,255,.2);
}
* { box-sizing: border-box; }
html, body {
  margin: 0; width: 100%; height: 100%; overflow: hidden;
  background: rgba(9,13,19,.96); color: var(--text);
  font-family: "Microsoft YaHei UI", "Segoe UI", sans-serif;
  user-select: none;
}
body { display: flex; }
.panel {
  width: 100%; height: 100%; display: flex; flex-direction: column;
  border-right: 1px solid var(--line);
  background: linear-gradient(180deg, rgba(18,25,35,.98), rgba(8,12,18,.98));
}
.head {
  flex: 0 0 auto; display: flex; align-items: center; gap: 9px;
  padding: 14px 14px 10px 16px;
}
.brand {
  flex: 0 0 auto; color: var(--accent); font-size: 11px; font-weight: 700;
  letter-spacing: .8px;
}
.current {
  flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis;
  white-space: nowrap; font-size: 15px; font-weight: 600;
}
.close {
  width: 28px; height: 28px; border: 0; border-radius: 14px; cursor: pointer;
  background: transparent; color: var(--muted); font-size: 20px; line-height: 26px;
}
.close:hover { background: rgba(255,255,255,.1); color: #fff; }
.toolbar {
  flex: 0 0 auto; display: flex; gap: 6px; padding: 0 14px 10px;
}
.btn {
  height: 32px; padding: 0 11px; display: inline-flex; align-items: center;
  justify-content: center; gap: 5px; border: 1px solid var(--line);
  border-radius: 8px; background: rgba(255,255,255,.04); color: #d8e5f2;
  font: inherit; font-size: 12px; cursor: pointer; white-space: nowrap;
}
.btn:hover { background: rgba(255,255,255,.1); color: #fff; }
.btn.active { border-color: rgba(106,169,255,.65); background: var(--accent-soft); color: #fff; }
.btn.exit { margin-left: auto; color: #ffb4b4; }
.btn.exit:hover { background: rgba(255,86,86,.2); color: #fff; }
.quality {
  flex: 0 0 auto; padding: 0 14px 10px;
  border-bottom: 1px solid var(--line);
}
.section-label { color: var(--muted); font-size: 11px; letter-spacing: .5px; margin-bottom: 6px; }
.chips { display: flex; flex-wrap: wrap; gap: 5px; }
.chip {
  height: 28px; padding: 0 9px; border: 1px solid var(--line); border-radius: 7px;
  background: rgba(255,255,255,.035); color: #d4e2ef; font: inherit;
  font-size: 11px; cursor: pointer; white-space: nowrap;
}
.chip:hover { background: rgba(255,255,255,.1); color: #fff; }
.chip.active { border-color: rgba(106,169,255,.8); background: var(--accent-soft); color: #fff; font-weight: 600; }
.chip:disabled { cursor: default; opacity: .55; }
.muted { color: var(--muted); font-size: 11px; }
.search {
  flex: 0 0 auto; padding: 10px 14px 8px;
}
.search input {
  width: 100%; height: 32px; padding: 0 10px; border: 1px solid var(--line);
  border-radius: 8px; outline: none; background: rgba(0,0,0,.28); color: var(--text);
  font: inherit; font-size: 12px;
}
.search input:focus { border-color: rgba(106,169,255,.65); }
.channels {
  width: 43%; min-width: 170px; max-width: 270px; overflow-y: auto;
  padding-bottom: 20px; border-right: 1px solid var(--line);
}
.body { flex: 1; min-height: 0; display: flex; }
.guide { flex: 1; min-width: 0; display: flex; flex-direction: column; background: #0d131c; }
.guide-head {
  flex: 0 0 auto; padding: 10px 14px 8px;
  border-bottom: 1px solid var(--line);
}
.guide-title {
  font-size: 13px; font-weight: 600;
  overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
}
.guide-date { margin-top: 3px; color: var(--muted); font-size: 10.5px; }
.guide-list { flex: 1; min-height: 0; overflow-y: auto; padding: 4px 0 18px; }
.program {
  padding: 8px 14px; border-left: 3px solid transparent;
  color: #dfeaf3; font-size: 12px; line-height: 1.4;
}
.program .time {
  color: var(--accent); margin-right: 7px; font-variant-numeric: tabular-nums;
}
.program.current {
  background: rgba(39,102,196,.55); border-left-color: var(--accent);
  color: #fff; font-weight: 600;
}
.program.current .time { color: #fff; }
.state { padding: 18px 14px; color: var(--muted); font-size: 11.5px; line-height: 1.5; }
.group {
  position: sticky; top: 0; z-index: 1; padding: 9px 16px 5px;
  background: #0d131c; color: #7f93a6; font-size: 11px; font-weight: 600;
}
.channel {
  height: 38px; display: flex; align-items: center; gap: 8px;
  padding: 0 16px; border-left: 3px solid transparent; cursor: pointer;
  font-size: 13px; white-space: nowrap; overflow: hidden;
}
.channel:hover { background: rgba(74,144,255,.18); }
.channel.active { background: rgba(39,102,196,.55); border-left-color: var(--accent); font-weight: 600; }
.channel .name { overflow: hidden; text-overflow: ellipsis; }
.foot {
  flex: 0 0 auto; padding: 8px 14px 10px; border-top: 1px solid var(--line);
  color: var(--muted); font-size: 10.5px; line-height: 1.45;
}
.foot strong { color: #cfe2f6; font-weight: 600; }
::-webkit-scrollbar { width: 8px; }
::-webkit-scrollbar-track { background: transparent; }
::-webkit-scrollbar-thumb { background: rgba(255,255,255,.16); border-radius: 4px; }
::-webkit-scrollbar-thumb:hover { background: rgba(255,255,255,.26); }
</style>
</head>
<body>
<div class="panel">
  <div class="head">
    <span class="brand">LIVE</span>
    <span class="current" id="current">直播控制</span>
    <button class="close" id="closeButton" title="收起面板">×</button>
  </div>
  <div class="toolbar">
    <button class="btn" id="windowButton" type="button" title="窗口模式">▭ 窗口</button>
    <button class="btn" id="fullscreenButton" type="button" title="全屏">⛶ 全屏</button>
    <button class="btn exit" id="exitButton" type="button" title="结束本次直播">退出直播</button>
  </div>
  <div class="quality">
    <div class="section-label">清晰度</div>
    <div class="chips" id="qualityOptions"><span class="muted">等待播放…</span></div>
  </div>
  <div class="search">
    <input id="search" type="search" placeholder="搜索频道…" autocomplete="off">
  </div>
  <div class="body">
    <div class="channels" id="channels"></div>
    <div class="guide">
      <div class="guide-head">
        <div class="guide-title" id="guideChannel">节目单</div>
        <div class="guide-date">__DATE_LABEL__</div>
      </div>
      <div class="guide-list" id="guideList">
        <div class="state">选择频道后显示节目单</div>
      </div>
    </div>
  </div>
  <div class="foot" id="foot">移动鼠标或按任意键唤出面板 · <strong>Esc</strong> 结束直播 · 窗口 / 全屏用上方按钮</div>
</div>
<script>
const CHANNELS = __CHANNELS__;
let currentPid = __INITIAL_PID__;
let state = { channel: "", mode: "", fullscreen: false, busy: false, qualities: [], currentQuality: "" };
let renderedPid = "";
let guidePid = "";
let guidePrograms = [];
let guideState = "idle";
let guideMessage = "";
let lastActivity = 0;

function post(message) {
  try { window.ipc.postMessage(JSON.stringify(message)); } catch (_) {}
}

function activity() {
  const now = Date.now();
  if (now - lastActivity < 700) return;
  lastActivity = now;
  post({ type: "activity" });
}

function escapeHtml(value) {
  return String(value == null ? "" : value)
    .replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;").replaceAll("'", "&#39;");
}

function normalized(value) {
  return String(value || "").trim().toLowerCase();
}

function visibleChannels() {
  const query = normalized(document.getElementById("search").value);
  if (!query) return CHANNELS;
  return CHANNELS.filter((channel) =>
    normalized(channel.name).includes(query) ||
    normalized(channel.kind).includes(query)
  );
}

function renderChannels() {
  const pane = document.getElementById("channels");
  const items = visibleChannels();
  if (!items.length) {
    pane.innerHTML = '<div class="muted" style="padding:18px 16px">没有匹配的免费频道</div>';
    return;
  }
  const groups = [];
  for (const channel of items) {
    let group = groups.find((item) => item.kind === channel.kind);
    if (!group) { group = { kind: channel.kind, items: [] }; groups.push(group); }
    group.items.push(channel);
  }
  pane.innerHTML = groups.map((group) => {
    const rows = group.items.map((channel) =>
      `<div class="channel" data-pid="${escapeHtml(channel.pid)}">` +
      `<span class="name">${escapeHtml(channel.name)}</span></div>`
    ).join("");
    return `<div class="group">${escapeHtml(group.kind)}</div>${rows}`;
  }).join("");
  pane.querySelectorAll(".channel").forEach((row) => {
    row.addEventListener("click", () => selectChannel(row.dataset.pid));
  });
  updateCurrent();
}

function currentRow() {
  return Array.from(document.querySelectorAll(".channel"))
    .find((row) => row.dataset.pid === currentPid) || null;
}

function updateCurrent() {
  document.querySelectorAll(".channel").forEach((row) => {
    row.classList.toggle("active", row.dataset.pid === currentPid);
  });
  const channel = CHANNELS.find((item) => item.pid === currentPid);
  document.getElementById("current").textContent = channel ? channel.name : "直播控制";
  document.getElementById("guideChannel").textContent =
    channel ? `${channel.name} · 节目单` : "节目单";
}

function scrollToCurrent() {
  const row = currentRow();
  if (!row) return;
  requestAnimationFrame(() => {
    const pane = document.getElementById("channels");
    const paneRect = pane.getBoundingClientRect();
    const rowRect = row.getBoundingClientRect();
    const target = pane.scrollTop + rowRect.top - paneRect.top -
      (pane.clientHeight - rowRect.height) / 2;
    pane.scrollTo(0, Math.max(0, target));
  });
}

function renderGuide() {
  const list = document.getElementById("guideList");
  if (guideState === "loading") {
    list.innerHTML = '<div class="state">正在加载节目单…</div>';
    return;
  }
  if (guideState === "error") {
    list.innerHTML = '<div class="state">节目单加载失败<br>' +
      escapeHtml(guideMessage) + '</div>';
    return;
  }
  if (guideState === "empty") {
    list.innerHTML = '<div class="state">今天暂无节目单</div>';
    return;
  }
  if (!guidePrograms.length) {
    list.innerHTML = '<div class="state">选择频道后显示节目单</div>';
    return;
  }
  const now = Date.now() / 1000;
  list.innerHTML = guidePrograms.map((program) => {
    const current = now >= program.start && now < program.end;
    return `<div class="program${current ? " current" : ""}"` +
      ` data-start="${program.start}" data-end="${program.end}">` +
      `<span class="time">${escapeHtml(program.startLabel)}–${escapeHtml(program.endLabel)}</span>` +
      `${escapeHtml(program.title)}</div>`;
  }).join("");
  const current = list.querySelector(".program.current");
  if (current) {
    setTimeout(() => current.scrollIntoView({ block: "center" }), 30);
  }
}

function refreshGuideCurrent() {
  const now = Date.now() / 1000;
  let current = null;
  document.getElementById("guideList").querySelectorAll(".program").forEach((node) => {
    const active = now >= Number(node.dataset.start) && now < Number(node.dataset.end);
    node.classList.toggle("current", active);
    if (active) current = node;
  });
  if (current) current.scrollIntoView({ block: "nearest" });
}

function selectChannel(pid) {
  if (!pid) return;
  if (pid === currentPid) {
    activity();
    return;
  }
  currentPid = pid;
  guidePid = pid;
  guidePrograms = [];
  guideState = "loading";
  guideMessage = "";
  updateCurrent();
  renderGuide();
  scrollToCurrent();
  post({ type: "select_channel", pid });
  activity();
}

window.yspSetGuide = function (pid, programs, status, message) {
  if (pid && pid !== currentPid) return;
  guidePid = pid || currentPid;
  guidePrograms = Array.isArray(programs) ? programs : [];
  guideState = status || "ready";
  guideMessage = message || "";
  renderGuide();
};

function renderQuality() {
  const box = document.getElementById("qualityOptions");
  const items = Array.isArray(state.qualities) ? state.qualities : [];
  if (!items.length) {
    box.innerHTML = '<span class="muted">等待播放…</span>';
    return;
  }
  box.innerHTML = items.map((item) => {
    const active = item.definition === state.currentQuality;
    return `<button class="chip${active ? " active" : ""}" type="button"` +
      ` data-definition="${escapeHtml(item.definition)}"` +
      `${state.busy ? " disabled" : ""}>${escapeHtml(item.label)}${active ? " ✓" : ""}</button>`;
  }).join("");
  box.querySelectorAll("button[data-definition]").forEach((button) => {
    button.addEventListener("click", () => {
      if (!state.busy && button.dataset.definition !== state.currentQuality) {
        post({ type: "quality", definition: button.dataset.definition });
      }
    });
  });
}

function renderMode() {
  document.getElementById("windowButton").classList.toggle("active", !state.fullscreen);
  document.getElementById("fullscreenButton").classList.toggle("active", !!state.fullscreen);
  const mode = state.mode === "native" ? "原生 mpv" : state.mode === "official" ? "官方播放器" : "";
  const foot = document.getElementById("foot");
  if (state.busy) {
    foot.innerHTML = "<strong>正在切换…</strong> 请稍候";
  } else {
    foot.innerHTML = (mode ? `<strong>${mode}</strong> · ` : "") +
      "移动鼠标或按任意键唤出面板 · <strong>Esc</strong> 结束直播 · 窗口 / 全屏用上方按钮";
  }
}

window.yspSetState = function (next) {
  const previous = currentPid;
  state = Object.assign({}, state, next || {});
  currentPid = state.channel || "";
  const pidChanged = previous !== currentPid;
  if (pidChanged && guidePid !== currentPid) {
    guidePid = currentPid;
    guidePrograms = [];
    guideState = currentPid ? "loading" : "idle";
    guideMessage = "";
    renderGuide();
  }
  updateCurrent();
  renderQuality();
  renderMode();
  if (pidChanged || !renderedPid) {
    renderedPid = currentPid;
    scrollToCurrent();
  }
};

document.getElementById("closeButton").addEventListener("click", () => post({ type: "close" }));
document.getElementById("windowButton").addEventListener("click", () => post({ type: "windowed" }));
document.getElementById("fullscreenButton").addEventListener("click", () => post({ type: "fullscreen" }));
document.getElementById("exitButton").addEventListener("click", () => post({ type: "exit" }));
document.getElementById("search").addEventListener("input", renderChannels);
document.addEventListener("mousemove", activity, { passive: true });
document.addEventListener("mousedown", activity, { passive: true });
document.addEventListener("wheel", activity, { passive: true });
document.addEventListener("keydown", (event) => {
  activity();
  if (event.key === "Escape" || event.key === "Esc") {
    event.preventDefault();
    post({ type: "escape" });
  }
  if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "q") {
    event.preventDefault();
    post({ type: "exit" });
  }
}, true);

renderChannels();
renderGuide();
renderQuality();
renderMode();
scrollToCurrent();
setInterval(refreshGuideCurrent, 60000);
</script>
</body>
</html>
"#; // 执行语句

#[derive(Debug, Clone, PartialEq, Eq)] // 派生常用特征实现
pub enum OverlayMessage { // 定义枚举 OverlayMessage
    SelectChannel(String), // 调用 SelectChannel
    Quality(String), // 调用 Quality
    Windowed, // 构造或分支 Windowed
    Fullscreen, // 构造或分支 Fullscreen
    Exit, // 构造或分支 Exit
    Escape, // 构造或分支 Escape
    Close, // 构造或分支 Close
    Activity, // 构造或分支 Activity
} // 结束代码块

impl OverlayMessage { // 实现方法或特征
    pub fn parse(raw: &str) -> Option<Self> { // 定义公开函数 parse
        let value: serde_json::Value = serde_json::from_str(raw).ok()?; // 绑定变量 value
        match value.get("type")?.as_str()? { // 模式匹配分支
            "select_channel" => Some(Self::SelectChannel(value.get("pid")?.as_str()?.to_string())), // 匹配分支处理
            "quality" => Some(Self::Quality( // 匹配分支处理
                value.get("definition")?.as_str()?.to_string(), // 执行语句
            )), // 执行语句
            "windowed" => Some(Self::Windowed), // 匹配分支处理
            "fullscreen" => Some(Self::Fullscreen), // 匹配分支处理
            "exit" => Some(Self::Exit), // 匹配分支处理
            "escape" => Some(Self::Escape), // 匹配分支处理
            "close" => Some(Self::Close), // 匹配分支处理
            "activity" => Some(Self::Activity), // 匹配分支处理
            _ => None, // 匹配分支处理
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

#[derive(Serialize)] // 派生常用特征实现
struct MenuChannel { // 定义结构体 MenuChannel
    name: String, // 字段/参数 name
    pid: String, // 字段/参数 pid
    kind: String, // 字段/参数 kind
} // 结束代码块

pub fn build_html(catalog: &ChannelCatalog, initial_pid: Option<&str>) -> Result<String, String> { // 定义公开函数 build_html
    let channels = catalog // 绑定变量 channels
        .channels // 调用方法 channels
        .iter() // 调用方法 iter
        .filter(|channel| !channel.requires_membership()) // 按条件过滤
        .map(|channel| MenuChannel { // 映射转换值
            name: channel.name.clone(), // 字段/参数 name
            pid: channel.pid.clone(), // 字段/参数 pid
            kind: channel.kind.label().to_string(), // 字段/参数 kind
        }) // 结束代码块
        .collect::<Vec<_>>(); // 收集为集合
    let channels = serde_json::to_string(&channels).map_err(|error| error.to_string())?; // 绑定变量 channels
    let initial_pid = // 绑定变量 initial_pid
        serde_json::to_string(initial_pid.unwrap_or("")).map_err(|error| error.to_string())?; // 字段/参数 serde_json
    Ok(OVERLAY_TEMPLATE // 返回成功结果
        .replace("__CHANNELS__", &channels) // 调用方法 replace
        .replace("__INITIAL_PID__", &initial_pid) // 调用方法 replace
        .replace("__DATE_LABEL__", &super::guide::today_label())) // 调用方法 replace
} // 结束代码块

pub fn state_script(state: &OverlayState) -> Result<String, String> { // 定义公开函数 state_script
    let state = serde_json::to_string(state).map_err(|error| error.to_string())?; // 绑定变量 state
    Ok(format!( // 返回成功结果
        "(function(){{try{{window.yspSetState&&window.yspSetState({state});}}catch(_){{}}}})();" // 执行语句
    )) // 执行语句
} // 结束代码块

pub fn guide_script( // 定义公开函数 guide_script
    pid: &str, // 字段/参数 pid
    programs: &[super::guide::EpgProgram], // 字段/参数 programs
    status: &str, // 字段/参数 status
    message: &str, // 字段/参数 message
) -> Result<String, String> { // 执行语句
    let pid = serde_json::to_string(pid).map_err(|error| error.to_string())?; // 绑定变量 pid
    let programs = serde_json::to_string(programs).map_err(|error| error.to_string())?; // 绑定变量 programs
    let status = serde_json::to_string(status).map_err(|error| error.to_string())?; // 绑定变量 status
    let message = serde_json::to_string(message).map_err(|error| error.to_string())?; // 绑定变量 message
    Ok(format!( // 返回成功结果
        "window.yspSetGuide&&window.yspSetGuide({pid},{programs},{status},{message});" // 执行语句
    )) // 执行语句
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*

    #[test] // 单元测试用例标记
    fn parses_overlay_messages() { // 定义函数 parses_overlay_messages
        assert!(matches!( // 断言校验结果
            OverlayMessage::parse(r#"{"type":"select_channel","pid":"600001859"}"#), // 执行语句
            Some(OverlayMessage::SelectChannel(pid)) if pid == "600001859" // 构造有值选项
        )); // 执行语句
        assert!(matches!( // 断言校验结果
            OverlayMessage::parse(r#"{"type":"quality","definition":"fhd"}"#), // 执行语句
            Some(OverlayMessage::Quality(definition)) if definition == "fhd" // 构造有值选项
        )); // 执行语句
        assert!(matches!( // 断言校验结果
            OverlayMessage::parse(r#"{"type":"escape"}"#), // 执行语句
            Some(OverlayMessage::Escape) // 构造有值选项
        )); // 执行语句
        assert!(OverlayMessage::parse(r#"{"type":"unknown"}"#).is_none()); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn html_contains_free_catalog_and_state_hook() { // 定义函数 html_contains_free_catalog_and_state_hook
        let catalog = ChannelCatalog::bundled().unwrap(); // 绑定变量 catalog
        let html = build_html(&catalog, Some("600152137")).unwrap(); // 绑定变量 html
        assert!(html.contains("CCTV1")); // 断言校验结果
        assert!(html.contains("天津卫视")); // 断言校验结果
        assert!(html.contains("大湾区卫视")); // 断言校验结果
        assert!(html.contains("凤凰资讯台")); // 断言校验结果
        assert!(html.contains("600152137")); // 断言校验结果
        assert!(html.contains("window.yspSetState")); // 断言校验结果
        assert!(html.contains("data-definition")); // 断言校验结果
        assert!(html.contains("节目单")); // 断言校验结果
        assert!(html.contains("月")); // 断言校验结果
        assert!(!html.contains("CCTV风云剧场频道")); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn state_script_uses_camel_case_fields() { // 定义函数 state_script_uses_camel_case_fields
        let state = OverlayState { // 绑定变量 state
            current_quality: Some("fhd".into()), // 字段/参数 current_quality
            player_pid: Some(42), // 字段/参数 player_pid
            ..OverlayState::default() // 链式调用
        }; // 结束代码块
        let script = state_script(&state).unwrap(); // 绑定变量 script
        assert!(script.contains("\"currentQuality\":\"fhd\"")); // 断言校验结果
        assert!(script.contains("\"playerPid\":42")); // 断言校验结果
        assert!(!script.contains("current_quality")); // 断言校验结果
        let start = script.rfind("yspSetState(").unwrap() + "yspSetState(".len(); // 绑定变量 start
        let end = script[start..].find(");").unwrap() + start; // 绑定变量 end
        let roundtrip: OverlayState = serde_json::from_str(&script[start..end]).unwrap(); // 绑定变量 roundtrip
        assert_eq!(roundtrip, state); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn guide_script_quotes_user_text() { // 定义函数 guide_script_quotes_user_text
        let programs = vec![super::super::guide::EpgProgram { // 绑定变量 programs
            title: "新闻\"联播".into(), // 字段/参数 title
            start_time: 1, // 字段/参数 start_time
            end_time: 2, // 字段/参数 end_time
            start_label: "19:00".into(), // 字段/参数 start_label
            end_label: "19:30".into(), // 字段/参数 end_label
        }]; // 执行语句
        let script = guide_script("600001859", &programs, "ready", "ok").unwrap(); // 绑定变量 script
        assert!(script.contains(r#"新闻\"联播"#)); // 断言校验结果
        assert!(script.contains("yspSetGuide")); // 断言校验结果
    } // 结束代码块
} // 结束代码块
