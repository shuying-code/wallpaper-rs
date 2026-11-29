Wallpaper Studio - DirectML GPU 运行库（可选）
==============================================

这个包包含 ONNX Runtime 与 Microsoft DirectML.dll，用于 Windows 人脸识别的
NVIDIA / AMD / Intel DirectX 12 GPU 加速。`onnxruntime.dll` 与 `DirectML.dll`
必须放在同一目录，缺一不可。

正常安装不需要手动使用它：

- 程序会优先复用 exe 同目录或用户缓存中的兼容 onnxruntime.dll。Windows 10
  1903+ / Windows 11 通常自带 DirectML；本包仍同时提供 DirectML.dll，保证
  未安装系统 DirectML 的机器也能使用 GPU。
- 缺少 GPU 运行库时，程序会从 GitHub Release 的多个加速渠道按需下载，
  缓存到 %LOCALAPPDATA%\wallpaper-rs\runtimes\onnxruntime-directml\1.22.0-dml1.15.4\
  后自动加载；版本升级时下载新目录，成功后清理旧版本。
- 下载失败或显卡不支持 DirectX 12 时，程序自动使用 CPU，不影响人脸录入和解锁。

离线安装：

1. 退出 Wallpaper Studio。
2. 把本包中的 onnxruntime.dll、onnxruntime_providers_shared.dll（若有）、
   DirectML.dll 以及 VC++ 运行库 DLL 一起放到 wallpaper-rs.exe 同目录。
3. 重新启动程序，在「智能感知 → 识别设置」确认推理后端显示 DirectML GPU。

DirectML 由 Microsoft 提供，使用条款见包内 THIRD-PARTY-NOTICES.md。
