import Combine // 引入依赖 Combine
import Foundation // 引入依赖 Foundation

@MainActor // 注解/属性标记
final class WallpaperStore: ObservableObject { // 定义类 WallpaperStore
    @Published private(set) var daily: [DailyWallpaper] = [] // 注解/属性标记
    @Published private(set) var gallery: [GalleryItem] = [] // 注解/属性标记
    @Published var query = "" // 注解/属性标记
    @Published private(set) var isLoading = false // 注解/属性标记
    @Published private(set) var isLoadingMore = false // 注解/属性标记
    @Published private(set) var hasMore = false // 注解/属性标记
    @Published var errorMessage: String? // 注解/属性标记

    private let dailyService = BingDailyService() // 声明常量 dailyService
    private let galleryService = BingGalleryService() // 声明常量 galleryService
    private var dailyLoaded = false // 声明变量 dailyLoaded
    private var nextPage = 1 // 声明变量 nextPage

    func loadDailyIfNeeded() async { // 定义函数 loadDailyIfNeeded
        guard !dailyLoaded else { return } // 前置条件守卫
        await refreshDaily() // 执行语句
    } // 结束代码块

    func refreshDaily() async { // 定义函数 refreshDaily
        isLoading = true // 赋值 isLoading
        defer { isLoading = false } // 延迟清理逻辑
        do { // 执行循环体
            daily = try await dailyService.fetch(count: 8) // 赋值 daily
            dailyLoaded = true // 赋值 dailyLoaded
        } catch { // 捕获并处理异常
            errorMessage = error.localizedDescription // 赋值 errorMessage
        } // 结束代码块
    } // 结束代码块

    func loadGalleryIfNeeded() async { // 定义函数 loadGalleryIfNeeded
        guard gallery.isEmpty else { return } // 前置条件守卫
        await search() // 执行语句
    } // 结束代码块

    func search() async { // 定义函数 search
        isLoading = true // 赋值 isLoading
        defer { isLoading = false } // 延迟清理逻辑
        do { // 执行循环体
            let page = try await galleryService.list( // 声明常量 page
                page: 1, // 执行语句
                query: query.trimmingCharacters(in: .whitespacesAndNewlines) // 执行语句
            ) // 结束代码块
            gallery = page.items // 赋值 gallery
            nextPage = page.page + 1 // 赋值 nextPage
            hasMore = page.hasMore // 赋值 hasMore
        } catch { // 捕获并处理异常
            errorMessage = error.localizedDescription // 赋值 errorMessage
        } // 结束代码块
    } // 结束代码块

    func loadMore() async { // 定义函数 loadMore
        guard hasMore, !isLoading, !isLoadingMore else { return } // 前置条件守卫
        isLoadingMore = true // 赋值 isLoadingMore
        defer { isLoadingMore = false } // 延迟清理逻辑
        do { // 执行循环体
            let page = try await galleryService.list( // 声明常量 page
                page: nextPage, // 执行语句
                query: query.trimmingCharacters(in: .whitespacesAndNewlines) // 执行语句
            ) // 结束代码块
            let known = Set(gallery.map(\.id)) // 声明常量 known
            gallery.append(contentsOf: page.items.filter { !known.contains($0.id) }) // 执行语句
            nextPage = page.page + 1 // 赋值 nextPage
            hasMore = page.hasMore // 赋值 hasMore
        } catch { // 捕获并处理异常
            errorMessage = error.localizedDescription // 赋值 errorMessage
        } // 结束代码块
    } // 结束代码块
} // 结束代码块
