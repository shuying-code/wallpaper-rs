import SwiftUI // 引入依赖 SwiftUI

@main // 注解/属性标记
struct WallpaperStudioApp: App { // 定义结构体 WallpaperStudioApp
    var body: some Scene { // 声明变量 body
        WindowGroup { // 执行语句
            RootView() // 调用 RootView
                .tint(AppTheme.terracotta) // 执行语句
        } // 结束代码块
    } // 结束代码块
} // 结束代码块
