import Foundation // 引入依赖 Foundation

struct DailyWallpaper: Identifiable, Hashable { // 定义结构体 DailyWallpaper
    let id: String // 声明常量 id
    let title: String // 声明常量 title
    let copyright: String // 声明常量 copyright
    let date: String // 声明常量 date
    let thumbnailURL: URL // 声明常量 thumbnailURL
    let fullURL: URL // 声明常量 fullURL

    var detail: WallpaperDetail { // 声明变量 detail
        WallpaperDetail( // 调用 WallpaperDetail
            id: id, // 执行语句
            title: title, // 执行语句
            subtitle: copyright, // 执行语句
            source: "必应每日壁纸", // 执行语句
            thumbnailURL: thumbnailURL, // 执行语句
            fullURL: fullURL, // 执行语句
            pageURL: nil // 执行语句
        ) // 结束代码块
    } // 结束代码块
} // 结束代码块

struct GalleryItem: Identifiable, Hashable { // 定义结构体 GalleryItem
    let id: String // 声明常量 id
    let title: String // 声明常量 title
    let thumbnailURL: URL // 声明常量 thumbnailURL
    let fullURL: URL // 声明常量 fullURL
    let pageURL: URL? // 声明常量 pageURL

    var detail: WallpaperDetail { // 声明变量 detail
        WallpaperDetail( // 调用 WallpaperDetail
            id: id, // 执行语句
            title: title.isEmpty ? "4K 壁纸" : title, // 执行语句
            subtitle: "必应 4K 图库 · 原图直出", // 执行语句
            source: "bing.ioliu.cn", // 执行语句
            thumbnailURL: thumbnailURL, // 执行语句
            fullURL: fullURL, // 执行语句
            pageURL: pageURL // 执行语句
        ) // 结束代码块
    } // 结束代码块
} // 结束代码块

struct WallpaperDetail: Identifiable, Hashable { // 定义结构体 WallpaperDetail
    let id: String // 声明常量 id
    let title: String // 声明常量 title
    let subtitle: String // 声明常量 subtitle
    let source: String // 声明常量 source
    let thumbnailURL: URL // 声明常量 thumbnailURL
    let fullURL: URL // 声明常量 fullURL
    let pageURL: URL? // 声明常量 pageURL
} // 结束代码块

struct GalleryPage { // 定义结构体 GalleryPage
    let items: [GalleryItem] // 声明常量 items
    let page: Int // 声明常量 page
    let hasMore: Bool // 声明常量 hasMore
} // 结束代码块
