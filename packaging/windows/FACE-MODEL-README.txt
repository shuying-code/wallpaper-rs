Wallpaper Studio - 人脸识别模型说明
==================================

轻量版只内置 YuNet 人脸检测模型。SFace 128 维（约 36.9 MB）与
ArcFace 512 维（约 249 MB）两套人脸特征模型不内嵌在 EXE 中。软件打开后
会在后台自动下载缺失的模型与推理运行库，失败每 10 分钟自动重试；也可以
手动下载或从离线模型包导入。一次录入会同时生成 128 / 512 两套特征，两套
模型同时参与识别，不需要切换或重新录入。

在线下载
--------
打开「智能感知 -> 识别设置 -> 双模型识别」，点「下载缺失依赖」；也可以
在「锁屏策略 -> 授权人脸」按模型手动下载。
程序会并发测速多个国内可用镜像与 GitHub 加速渠道，自动从最快的地址下载；
若当前渠道失败会自动换下一个。下载完成后会校验大小与 SHA-256，并缓存到：

  %APPDATA%\wallpaper-rs\models\face_recognition_sface_2021dec.onnx
  %APPDATA%\wallpaper-rs\models\arcfaceresnet100-8.onnx

离线导入
--------
1. 解压离线模型包，得到 face_recognition_sface_2021dec.onnx 或
   arcfaceresnet100-8.onnx。
2. 打开「智能感知 -> 锁屏策略 -> 授权人脸」。
3. 点对应模型的「导入离线模型」，选择这个 .onnx 文件。

校验值（SHA-256）
-----------------
0ba9fbfa01b5270c96627c4ef784da859931e02f04419c829e83484087c34e79
ArcFace 512 维（arcfaceresnet100-8.onnx）：
f3a6bc281e72f88862f5748b53be3d76b3b48f8f1ab1f4a537941bdc4e1b01da

来源与许可
----------
模型来自 OpenCV Zoo（SFace, Apache-2.0）与 ONNX Model Zoo
（ArcFace, Apache-2.0）：
https://github.com/opencv/opencv_zoo
https://github.com/onnx/models

模型只在本机加载；人脸特征与缩略图也只保存在本机，不会上传。
