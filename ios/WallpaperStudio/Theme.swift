import SwiftUI // 引入依赖 SwiftUI

enum AppTheme { // 定义枚举 AppTheme
    static let background = Color(red: 0.96, green: 0.94, blue: 0.89) // 声明常量 background
    static let surface = Color.white.opacity(0.86) // 声明常量 surface
    static let ink = Color(red: 0.17, green: 0.14, blue: 0.12) // 声明常量 ink
    static let muted = Color(red: 0.43, green: 0.39, blue: 0.34) // 声明常量 muted
    static let terracotta = Color(red: 0.76, green: 0.34, blue: 0.20) // 声明常量 terracotta
    static let teal = Color(red: 0.08, green: 0.34, blue: 0.33) // 声明常量 teal
    static let gold = Color(red: 0.88, green: 0.66, blue: 0.27) // 声明常量 gold
} // 结束代码块

extension View { // 定义扩展 View
    func studioCard() -> some View { // 定义函数 studioCard
        background(AppTheme.surface) // 调用 background
            .clipShape(RoundedRectangle(cornerRadius: 24, style: .continuous)) // 执行语句
            .shadow(color: .black.opacity(0.07), radius: 18, y: 8) // 执行语句
    } // 结束代码块
} // 结束代码块
