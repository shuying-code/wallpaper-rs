//! Full-screen placeholder shown while a different channel is being prepared.（中文说明：通道、屏幕）
//! It covers the previous player / official page so raw frames are never shown.（中文说明：帧）

const TRANSITION_TEMPLATE: &str = r#"<!doctype html>
<html lang="zh-CN">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<style>
:root {
  color-scheme: dark;
  --blue: #4aa8ff;
  --text: #f4f8ff;
  --muted: #8d9bad;
}
* { box-sizing: border-box; }
html, body {
  width: 100%; height: 100%; margin: 0; overflow: hidden;
  background: #05090f; color: var(--text);
  font-family: "Microsoft YaHei UI", "Segoe UI", sans-serif;
  user-select: none;
}
.backdrop {
  position: absolute; inset: 0;
  background:
    radial-gradient(circle at 50% 42%, rgba(37, 119, 201, .2), transparent 35%),
    radial-gradient(circle at 12% 100%, rgba(36, 83, 132, .16), transparent 38%),
    linear-gradient(145deg, #050a11, #07111d 52%, #03070c);
}
.backdrop::before {
  content: ""; position: absolute; inset: 0; opacity: .2;
  background-image:
    linear-gradient(rgba(114, 168, 224, .09) 1px, transparent 1px),
    linear-gradient(90deg, rgba(114, 168, 224, .09) 1px, transparent 1px);
  background-size: 48px 48px;
  mask-image: radial-gradient(circle at center, #000, transparent 72%);
}
.stage {
  position: relative; z-index: 1;
  width: 100%; height: 100%;
  display: flex; flex-direction: column; align-items: center; justify-content: center;
  padding: 40px;
}
.brand {
  display: flex; align-items: center; gap: 12px;
  margin-bottom: 42px; font-size: 18px; font-weight: 750; letter-spacing: 3px;
  color: #cfe8ff;
}
.brand-mark {
  width: 12px; height: 12px; border-radius: 50%;
  background: var(--blue); box-shadow: 0 0 18px rgba(74, 168, 255, .9);
}
.loader {
  position: relative; width: 92px; height: 92px; margin-bottom: 30px;
}
.loader::before, .loader::after {
  content: ""; position: absolute; border-radius: 50%;
}
.loader::before {
  inset: 0; border: 2px solid rgba(255,255,255,.08);
  border-top-color: var(--blue); border-right-color: rgba(74,168,255,.45);
  animation: spin 1.15s linear infinite;
}
.loader::after {
  inset: 17px; border: 1px solid rgba(255,255,255,.1);
  background: radial-gradient(circle, rgba(74,168,255,.2), transparent 68%);
  animation: breathe 1.6s ease-in-out infinite;
}
.signal {
  position: absolute; left: 50%; top: 50%; width: 30px; height: 20px;
  transform: translate(-50%, -50%);
  display: flex; align-items: center; justify-content: center; gap: 4px;
}
.signal span {
  width: 4px; border-radius: 3px; background: var(--blue);
  box-shadow: 0 0 10px rgba(74, 168, 255, .55);
  animation: pulse 900ms ease-in-out infinite;
}
.signal span:nth-child(1) { height: 8px; animation-delay: -600ms; }
.signal span:nth-child(2) { height: 18px; animation-delay: -300ms; }
.signal span:nth-child(3) { height: 12px; }
h1 {
  margin: 0 0 13px; font-size: 31px; font-weight: 650; letter-spacing: 1px;
}
.channel {
  min-height: 30px; margin: 0 0 12px;
  font-size: 20px; color: #d7ebff; letter-spacing: .5px;
}
.hint { margin: 0; color: var(--muted); font-size: 14px; letter-spacing: .5px; }
.progress {
  width: min(320px, 48vw); height: 3px; margin-top: 34px;
  overflow: hidden; border-radius: 999px; background: rgba(255,255,255,.07);
}
.progress span {
  display: block; width: 38%; height: 100%; border-radius: inherit;
  background: linear-gradient(90deg, transparent, var(--blue), #b8e1ff, transparent);
  animation: travel 1.5s ease-in-out infinite;
}
body.enter .stage { animation: enter 420ms ease-out both; }
@keyframes spin { to { transform: rotate(360deg); } }
@keyframes breathe {
  0%, 100% { transform: scale(.88); opacity: .55; }
  50% { transform: scale(1.04); opacity: 1; }
}
@keyframes pulse {
  0%, 100% { transform: scaleY(.55); opacity: .55; }
  50% { transform: scaleY(1); opacity: 1; }
}
@keyframes travel {
  from { transform: translateX(-130%); }
  to { transform: translateX(360%); }
}
@keyframes enter {
  from { opacity: 0; transform: translateY(8px) scale(.99); }
  to { opacity: 1; transform: translateY(0) scale(1); }
}
@media (prefers-reduced-motion: reduce) {
  .loader::before, .loader::after, .signal span, .progress span, body.enter .stage {
    animation: none;
  }
}
</style>
</head>
<body class="enter">
<div class="backdrop"></div>
<main class="stage" role="status" aria-live="polite">
  <div class="brand"><span class="brand-mark"></span>WALLPAPER LIVE</div>
  <div class="loader">
    <div class="signal"><span></span><span></span><span></span></div>
  </div>
  <h1>正在切换频道</h1>
  <p class="channel" id="channel">正在连接直播源</p>
  <p class="hint">正在准备画面与声音，请稍候</p>
  <div class="progress"><span></span></div>
</main>
<script>
const channelNode = document.getElementById("channel");
window.yspSetTransition = function(channelName) {
  channelNode.textContent = channelName ? `正在切换至 ${channelName}` : "正在连接直播源";
  document.body.classList.remove("enter");
  void document.body.offsetWidth;
  document.body.classList.add("enter");
};
function post(message) {
  try { window.ipc.postMessage(JSON.stringify(message)); } catch (_) {}
}
document.addEventListener("keydown", function (event) {
  if (event.key === "Escape" || event.key === "Esc") {
    event.preventDefault();
    post({ type: "host_escape" });
  } else if ((event.ctrlKey || event.metaKey) && String(event.key || "").toLowerCase() === "q") {
    event.preventDefault();
    post({ type: "host_exit" });
  }
}, true);
</script>
</body>
</html>
"#; // 执行语句

pub fn build_html() -> &'static str { // 定义公开函数 build_html
    TRANSITION_TEMPLATE // 执行语句
} // 结束代码块

pub fn channel_script(channel_name: &str) -> String { // 定义公开函数 channel_script
    let quoted = // 绑定变量 quoted
        serde_json::to_string(channel_name).unwrap_or_else(|_| "\"正在连接直播源\"".to_string()); // 字段/参数 serde_json
    format!("window.yspSetTransition&&window.yspSetTransition({quoted});") // 格式化字符串
} // 结束代码块

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*

    #[test] // 单元测试用例标记
    fn transition_page_has_loading_content() { // 定义函数 transition_page_has_loading_content
        let html = build_html(); // 绑定变量 html
        assert!(html.contains("正在切换频道")); // 断言校验结果
        assert!(html.contains("正在准备画面与声音")); // 断言校验结果
        assert!(html.contains("yspSetTransition")); // 断言校验结果
        assert!(html.contains("host_escape")); // 断言校验结果
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn transition_script_escapes_channel_name() { // 定义函数 transition_script_escapes_channel_name
        let script = channel_script("CCTV \"1\""); // 绑定变量 script
        assert!(script.contains(r#"CCTV \"1\""#)); // 断言校验结果
    } // 结束代码块
} // 结束代码块
