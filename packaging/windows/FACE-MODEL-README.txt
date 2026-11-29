Wallpaper Studio - 人脸识别模型说明
==================================

轻量版只内置 YuNet 人脸检测模型。SFace 人脸特征模型（约 36.9 MB）
不内嵌在 EXE 中，首次使用人脸功能时需要下载，或从离线模型包导入。

在线下载
--------
打开「智能感知 -> 锁屏策略 -> 授权人脸」，点「下载模型」。
程序会并发测速多个国内可用镜像与 GitHub 加速渠道，自动从最快的地址下载；
若当前渠道失败会自动换下一个。下载完成后会校验大小与 SHA-256，并缓存到：

  %APPDATA%\wallpaper-rs\models\face_recognition_sface_2021dec.onnx

离线导入
--------
1. 解压离线模型包，得到 face_recognition_sface_2021dec.onnx。
2. 打开「智能感知 -> 锁屏策略 -> 授权人脸」。
3. 点「导入离线模型」，选择这个 .onnx 文件。

校验值（SHA-256）
-----------------
0ba9fbfa01b5270c96627c4ef784da859931e02f04419c829e83484087c34e79

来源与许可
----------
模型来自 OpenCV Zoo（SFace, Apache-2.0）：
https://github.com/opencv/opencv_zoo

模型只在本机加载；人脸特征与缩略图也只保存在本机，不会上传。
