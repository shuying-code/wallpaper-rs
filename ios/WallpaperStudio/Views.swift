import Foundation // 引入依赖 Foundation
import SwiftUI // 引入依赖 SwiftUI

struct RootView: View { // 定义结构体 RootView
    @StateObject private var store = WallpaperStore() // 注解/属性标记

    var body: some View { // 声明变量 body
        TabView { // 执行语句
            DailyView() // 调用 DailyView
                .environmentObject(store) // 执行语句
                .tabItem { // 执行语句
                    Label("每日", systemImage: "sun.max.fill") // 调用 Label
                } // 结束代码块

            GalleryView() // 调用 GalleryView
                .environmentObject(store) // 执行语句
                .tabItem { // 执行语句
                    Label("图库", systemImage: "square.grid.2x2.fill") // 调用 Label
                } // 结束代码块

            AboutView() // 调用 AboutView
                .tabItem { // 执行语句
                    Label("关于", systemImage: "info.circle.fill") // 调用 Label
                } // 结束代码块
        } // 结束代码块
        .tint(AppTheme.terracotta) // 执行语句
    } // 结束代码块
} // 结束代码块

struct DailyView: View { // 定义结构体 DailyView
    @EnvironmentObject private var store: WallpaperStore // 注解/属性标记
    @State private var selected: WallpaperDetail? // 注解/属性标记

    var body: some View { // 声明变量 body
        NavigationStack { // 执行语句
            ScrollView { // 执行语句
                VStack(alignment: .leading, spacing: 18) { // 调用 VStack
                    PageHeader( // 调用 PageHeader
                        eyebrow: "MICROSOFT BING", // 执行语句
                        title: "每日壁纸", // 执行语句
                        subtitle: "每天一张 4K 风景，保存后在照片里手动设为墙纸。" // 执行语句
                    ) // 结束代码块

                    if store.isLoading && store.daily.isEmpty { // 条件判断
                        LoadingCard(text: "正在获取必应每日壁纸…") // 调用 LoadingCard
                    } // 结束代码块

                    if !store.isLoading && store.daily.isEmpty { // 条件判断
                        RetryCard( // 调用 RetryCard
                            title: "暂时没有加载到每日壁纸", // 执行语句
                            detail: "检查网络后重试，也可以下拉刷新。", // 执行语句
                            actionTitle: "重新加载" // 执行语句
                        ) { // 执行语句
                            Task { await store.refreshDaily() } // 执行语句
                        } // 结束代码块
                    } // 结束代码块

                    ForEach(store.daily) { item in // 调用 ForEach
                        Button { // 执行语句
                            selected = item.detail // 赋值 selected
                        } label: { // 执行语句
                            WallpaperCard( // 调用 WallpaperCard
                                title: item.title, // 执行语句
                                subtitle: item.copyright, // 执行语句
                                badge: item.date, // 执行语句
                                imageURL: item.thumbnailURL // 执行语句
                            ) // 结束代码块
                        } // 结束代码块
                        .buttonStyle(.plain) // 执行语句
                    } // 结束代码块
                } // 结束代码块
                .padding(.horizontal, 18) // 执行语句
                .padding(.top, 12) // 执行语句
                .padding(.bottom, 28) // 执行语句
            } // 结束代码块
            .background(AppTheme.background.ignoresSafeArea()) // 执行语句
            .navigationBarTitleDisplayMode(.inline) // 执行语句
            .refreshable { // 执行语句
                await store.refreshDaily() // 执行语句
            } // 结束代码块
            .task { // 执行语句
                await store.loadDailyIfNeeded() // 执行语句
            } // 结束代码块
            .sheet(item: $selected) { detail in // 执行语句
                WallpaperDetailView(detail: detail) // 调用 WallpaperDetailView
            } // 结束代码块
            .alert( // 执行语句
                "加载失败", // 执行语句
                isPresented: Binding( // 执行语句
                    get: { store.errorMessage != nil }, // 执行语句
                    set: { if !$0 { store.errorMessage = nil } } // 赋值 set: { if !$0 { store...
                ) // 结束代码块
            ) { // 执行语句
                Button("好", role: .cancel) { // 调用 Button
                    store.errorMessage = nil // 赋值 store.errorMessage
                } // 结束代码块
            } message: { // 执行语句
                Text(store.errorMessage ?? "") // 调用 Text
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

struct GalleryView: View { // 定义结构体 GalleryView
    @EnvironmentObject private var store: WallpaperStore // 注解/属性标记
    @State private var selected: WallpaperDetail? // 注解/属性标记
    @FocusState private var searchFocused: Bool // 注解/属性标记

    private var rows: [[GalleryItem]] { // 声明变量 rows
        stride(from: 0, to: store.gallery.count, by: 2).map { index in // 调用 stride
            Array(store.gallery[index..<min(index + 2, store.gallery.count)]) // 调用 Array
        } // 结束代码块
    } // 结束代码块

    var body: some View { // 声明变量 body
        NavigationStack { // 执行语句
            ScrollView { // 执行语句
                VStack(alignment: .leading, spacing: 18) { // 调用 VStack
                    PageHeader( // 调用 PageHeader
                        eyebrow: "4K WALLPAPER LIBRARY", // 执行语句
                        title: "网上图库", // 执行语句
                        subtitle: "搜索必应图库，预览原图并保存到 iPhone 相册。" // 执行语句
                    ) // 结束代码块

                    HStack(spacing: 10) { // 调用 HStack
                        Image(systemName: "magnifyingglass") // 调用 Image
                            .foregroundStyle(AppTheme.muted) // 执行语句
                        TextField("搜索森林、城市、猫…", text: $store.query) // 调用 TextField
                            .textInputAutocapitalization(.never) // 执行语句
                            .autocorrectionDisabled() // 执行语句
                            .focused($searchFocused) // 执行语句
                            .submitLabel(.search) // 执行语句
                            .onSubmit { // 执行语句
                                searchFocused = false // 赋值 searchFocused
                                Task { await store.search() } // 执行语句
                            } // 结束代码块
                        Button("搜索") { // 调用 Button
                            searchFocused = false // 赋值 searchFocused
                            Task { await store.search() } // 执行语句
                        } // 结束代码块
                        .font(.subheadline.weight(.semibold)) // 执行语句
                        .foregroundStyle(AppTheme.terracotta) // 执行语句
                    } // 结束代码块
                    .padding(.horizontal, 14) // 执行语句
                    .padding(.vertical, 12) // 执行语句
                    .background(Color.white.opacity(0.9)) // 执行语句
                    .clipShape(RoundedRectangle(cornerRadius: 16, style: .continuous)) // 执行语句

                    if store.isLoading && store.gallery.isEmpty { // 条件判断
                        LoadingCard(text: "正在连接 4K 图库…") // 调用 LoadingCard
                    } // 结束代码块

                    if !store.isLoading && store.gallery.isEmpty { // 条件判断
                        RetryCard( // 调用 RetryCard
                            title: store.query.isEmpty ? "暂时没有加载到图库" : "没有找到匹配的壁纸", // 执行语句
                            detail: "检查网络或换个关键词后重试。", // 执行语句
                            actionTitle: "重新搜索" // 执行语句
                        ) { // 执行语句
                            Task { await store.search() } // 执行语句
                        } // 结束代码块
                    } // 结束代码块

                    LazyVStack(spacing: 14) { // 调用 LazyVStack
                        ForEach(rows.indices, id: \.self) { index in // 调用 ForEach
                            HStack(alignment: .top, spacing: 12) { // 调用 HStack
                                ForEach(rows[index]) { item in // 调用 ForEach
                                    Button { // 执行语句
                                        selected = item.detail // 赋值 selected
                                    } label: { // 执行语句
                                        GalleryCard(item: item) // 调用 GalleryCard
                                    } // 结束代码块
                                    .buttonStyle(.plain) // 执行语句
                                    .frame(maxWidth: .infinity) // 执行语句
                                } // 结束代码块

                                if rows[index].count == 1 { // 条件判断
                                    Color.clear // 执行语句
                                        .frame(maxWidth: .infinity) // 执行语句
                                } // 结束代码块
                            } // 结束代码块
                        } // 结束代码块
                    } // 结束代码块

                    if store.hasMore { // 条件判断
                        Button { // 执行语句
                            Task { await store.loadMore() } // 执行语句
                        } label: { // 执行语句
                            HStack(spacing: 8) { // 调用 HStack
                                if store.isLoadingMore { // 条件判断
                                    ProgressView() // 调用 ProgressView
                                } // 结束代码块
                                Text(store.isLoadingMore ? "加载中…" : "加载更多") // 调用 Text
                                    .font(.subheadline.weight(.semibold)) // 执行语句
                            } // 结束代码块
                            .frame(maxWidth: .infinity) // 执行语句
                            .padding(.vertical, 14) // 执行语句
                            .background(AppTheme.teal) // 执行语句
                            .foregroundStyle(.white) // 执行语句
                            .clipShape(RoundedRectangle(cornerRadius: 16, style: .continuous)) // 执行语句
                        } // 结束代码块
                        .disabled(store.isLoadingMore) // 执行语句
                    } // 结束代码块
                } // 结束代码块
                .padding(.horizontal, 18) // 执行语句
                .padding(.top, 12) // 执行语句
                .padding(.bottom, 28) // 执行语句
            } // 结束代码块
            .background(AppTheme.background.ignoresSafeArea()) // 执行语句
            .scrollDismissesKeyboard(.interactively) // 执行语句
            .navigationBarTitleDisplayMode(.inline) // 执行语句
            .task { // 执行语句
                await store.loadGalleryIfNeeded() // 执行语句
            } // 结束代码块
            .sheet(item: $selected) { detail in // 执行语句
                WallpaperDetailView(detail: detail) // 调用 WallpaperDetailView
            } // 结束代码块
            .alert( // 执行语句
                "加载失败", // 执行语句
                isPresented: Binding( // 执行语句
                    get: { store.errorMessage != nil }, // 执行语句
                    set: { if !$0 { store.errorMessage = nil } } // 赋值 set: { if !$0 { store...
                ) // 结束代码块
            ) { // 执行语句
                Button("好", role: .cancel) { // 调用 Button
                    store.errorMessage = nil // 赋值 store.errorMessage
                } // 结束代码块
            } message: { // 执行语句
                Text(store.errorMessage ?? "") // 调用 Text
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

struct PageHeader: View { // 定义结构体 PageHeader
    let eyebrow: String // 声明常量 eyebrow
    let title: String // 声明常量 title
    let subtitle: String // 声明常量 subtitle

    var body: some View { // 声明变量 body
        VStack(alignment: .leading, spacing: 8) { // 调用 VStack
            Text(eyebrow) // 调用 Text
                .font(.caption.weight(.bold)) // 执行语句
                .tracking(1.4) // 执行语句
                .foregroundStyle(AppTheme.terracotta) // 执行语句
            Text(title) // 调用 Text
                .font(.system(size: 36, weight: .heavy, design: .rounded)) // 执行语句
                .foregroundStyle(AppTheme.ink) // 执行语句
            Text(subtitle) // 调用 Text
                .font(.subheadline) // 执行语句
                .foregroundStyle(AppTheme.muted) // 执行语句
                .fixedSize(horizontal: false, vertical: true) // 执行语句
        } // 结束代码块
        .frame(maxWidth: .infinity, alignment: .leading) // 执行语句
    } // 结束代码块
} // 结束代码块

struct WallpaperCard: View { // 定义结构体 WallpaperCard
    let title: String // 声明常量 title
    let subtitle: String // 声明常量 subtitle
    let badge: String // 声明常量 badge
    let imageURL: URL // 声明常量 imageURL

    var body: some View { // 声明变量 body
        VStack(alignment: .leading, spacing: 0) { // 调用 VStack
            AsyncImage(url: imageURL) { phase in // 调用 AsyncImage
                switch phase { // 分支匹配
                case .success(let image): // 分支选项
                    image // 执行语句
                        .resizable() // 执行语句
                        .scaledToFill() // 执行语句
                case .failure: // 分支选项
                    placeholder(systemImage: "photo.badge.exclamationmark") // 调用 placeholder
                case .empty: // 分支选项
                    placeholder(systemImage: "photo") // 调用 placeholder
                        .overlay(ProgressView().tint(.white)) // 执行语句
                @unknown default: // 注解/属性标记
                    placeholder(systemImage: "photo") // 调用 placeholder
                } // 结束代码块
            } // 结束代码块
            .frame(height: 190) // 执行语句
            .frame(maxWidth: .infinity) // 执行语句
            .clipped() // 执行语句

            VStack(alignment: .leading, spacing: 7) { // 调用 VStack
                HStack { // 执行语句
                    Text("每日精选") // 调用 Text
                        .font(.caption.weight(.bold)) // 执行语句
                        .foregroundStyle(AppTheme.terracotta) // 执行语句
                    Spacer() // 调用 Spacer
                    if !badge.isEmpty { // 条件判断
                        Text(badge) // 调用 Text
                            .font(.caption2.weight(.semibold)) // 执行语句
                            .foregroundStyle(AppTheme.muted) // 执行语句
                    } // 结束代码块
                } // 结束代码块
                Text(title) // 调用 Text
                    .font(.headline) // 执行语句
                    .foregroundStyle(AppTheme.ink) // 执行语句
                    .lineLimit(2) // 执行语句
                Text(subtitle) // 调用 Text
                    .font(.caption) // 执行语句
                    .foregroundStyle(AppTheme.muted) // 执行语句
                    .lineLimit(2) // 执行语句
            } // 结束代码块
            .padding(16) // 执行语句
        } // 结束代码块
        .studioCard() // 执行语句
    } // 结束代码块

    private func placeholder(systemImage: String) -> some View { // 定义函数 placeholder
        ZStack { // 执行语句
            AppTheme.teal.opacity(0.82) // 执行语句
            Image(systemName: systemImage) // 调用 Image
                .font(.largeTitle) // 执行语句
                .foregroundStyle(.white.opacity(0.7)) // 执行语句
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

struct GalleryCard: View { // 定义结构体 GalleryCard
    let item: GalleryItem // 声明常量 item

    var body: some View { // 声明变量 body
        VStack(alignment: .leading, spacing: 0) { // 调用 VStack
            Color.clear // 执行语句
                .frame(height: 150) // 执行语句
                .overlay { // 执行语句
                    AsyncImage(url: item.thumbnailURL) { phase in // 调用 AsyncImage
                        switch phase { // 分支匹配
                        case .success(let image): // 分支选项
                            image // 执行语句
                                .resizable() // 执行语句
                                .scaledToFill() // 执行语句
                        case .failure: // 分支选项
                            placeholder // 执行语句
                        case .empty: // 分支选项
                            placeholder // 执行语句
                                .overlay(ProgressView().tint(.white)) // 执行语句
                        @unknown default: // 注解/属性标记
                            placeholder // 执行语句
                        } // 结束代码块
                    } // 结束代码块
                } // 结束代码块
                .clipped() // 执行语句

            Text(item.title.isEmpty ? "4K 壁纸" : item.title) // 调用 Text
                .font(.subheadline.weight(.semibold)) // 执行语句
                .foregroundStyle(AppTheme.ink) // 执行语句
                .lineLimit(2) // 执行语句
                .multilineTextAlignment(.leading) // 执行语句
                .frame(maxWidth: .infinity, alignment: .leading) // 执行语句
                .fixedSize(horizontal: false, vertical: true) // 执行语句
                .padding(12) // 执行语句
        } // 结束代码块
        .frame(maxWidth: .infinity, alignment: .leading) // 执行语句
        .studioCard() // 执行语句
    } // 结束代码块

    private var placeholder: some View { // 声明变量 placeholder
        ZStack { // 执行语句
            AppTheme.gold.opacity(0.35) // 执行语句
            Image(systemName: "photo") // 调用 Image
                .font(.title) // 执行语句
                .foregroundStyle(AppTheme.ink.opacity(0.45)) // 执行语句
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

struct LoadingCard: View { // 定义结构体 LoadingCard
    let text: String // 声明常量 text

    var body: some View { // 声明变量 body
        HStack(spacing: 12) { // 调用 HStack
            ProgressView() // 调用 ProgressView
                .tint(AppTheme.terracotta) // 执行语句
            Text(text) // 调用 Text
                .font(.subheadline) // 执行语句
                .foregroundStyle(AppTheme.muted) // 执行语句
        } // 结束代码块
        .frame(maxWidth: .infinity, alignment: .leading) // 执行语句
        .padding(18) // 执行语句
        .studioCard() // 执行语句
    } // 结束代码块
} // 结束代码块

struct RetryCard: View { // 定义结构体 RetryCard
    let title: String // 声明常量 title
    let detail: String // 声明常量 detail
    let actionTitle: String // 声明常量 actionTitle
    let action: () -> Void // 声明常量 action

    var body: some View { // 声明变量 body
        VStack(alignment: .leading, spacing: 10) { // 调用 VStack
            Text(title) // 调用 Text
                .font(.headline) // 执行语句
                .foregroundStyle(AppTheme.ink) // 执行语句
            Text(detail) // 调用 Text
                .font(.subheadline) // 执行语句
                .foregroundStyle(AppTheme.muted) // 执行语句
                .fixedSize(horizontal: false, vertical: true) // 执行语句
            Button(action: action) { // 调用 Button
                Text(actionTitle) // 调用 Text
                    .font(.subheadline.weight(.semibold)) // 执行语句
                    .padding(.horizontal, 16) // 执行语句
                    .padding(.vertical, 9) // 执行语句
                    .background(AppTheme.terracotta) // 执行语句
                    .foregroundStyle(.white) // 执行语句
                    .clipShape(Capsule()) // 执行语句
            } // 结束代码块
            .buttonStyle(.plain) // 执行语句
        } // 结束代码块
        .frame(maxWidth: .infinity, alignment: .leading) // 执行语句
        .padding(18) // 执行语句
        .studioCard() // 执行语句
    } // 结束代码块
} // 结束代码块

struct WallpaperDetailView: View { // 定义结构体 WallpaperDetailView
    let detail: WallpaperDetail // 声明常量 detail

    @Environment(\.dismiss) private var dismiss // 注解/属性标记
    @State private var isSaving = false // 注解/属性标记
    @State private var resultMessage: String? // 注解/属性标记
    @State private var showResult = false // 注解/属性标记

    var body: some View { // 声明变量 body
        NavigationStack { // 执行语句
            ScrollView { // 执行语句
                VStack(alignment: .leading, spacing: 18) { // 调用 VStack
                    AsyncImage(url: detail.fullURL) { phase in // 调用 AsyncImage
                        switch phase { // 分支匹配
                        case .success(let image): // 分支选项
                            image // 执行语句
                                .resizable() // 执行语句
                                .scaledToFit() // 执行语句
                        case .failure: // 分支选项
                            detailPlaceholder // 执行语句
                        case .empty: // 分支选项
                            detailPlaceholder // 执行语句
                                .overlay(ProgressView().tint(.white)) // 执行语句
                        @unknown default: // 注解/属性标记
                            detailPlaceholder // 执行语句
                        } // 结束代码块
                    } // 结束代码块
                    .frame(maxWidth: .infinity) // 执行语句
                    .background(.black) // 执行语句
                    .clipShape(RoundedRectangle(cornerRadius: 22, style: .continuous)) // 执行语句

                    VStack(alignment: .leading, spacing: 8) { // 调用 VStack
                        Text(detail.title) // 调用 Text
                            .font(.title2.weight(.bold)) // 执行语句
                            .foregroundStyle(AppTheme.ink) // 执行语句
                        Text(detail.subtitle) // 调用 Text
                            .font(.subheadline) // 执行语句
                            .foregroundStyle(AppTheme.muted) // 执行语句
                        Text(detail.source) // 调用 Text
                            .font(.caption.weight(.semibold)) // 执行语句
                            .foregroundStyle(AppTheme.terracotta) // 执行语句
                    } // 结束代码块

                    Button { // 执行语句
                        Task { await saveToPhotos() } // 执行语句
                    } label: { // 执行语句
                        HStack(spacing: 9) { // 调用 HStack
                            if isSaving { // 条件判断
                                ProgressView() // 调用 ProgressView
                                    .tint(.white) // 执行语句
                            } else { // 否则分支
                                Image(systemName: "square.and.arrow.down.fill") // 调用 Image
                            } // 结束代码块
                            Text(isSaving ? "正在保存 4K 原图…" : "保存 4K 到相册") // 调用 Text
                                .font(.headline) // 执行语句
                        } // 结束代码块
                        .frame(maxWidth: .infinity) // 执行语句
                        .padding(.vertical, 15) // 执行语句
                        .background(AppTheme.terracotta) // 执行语句
                        .foregroundStyle(.white) // 执行语句
                        .clipShape(RoundedRectangle(cornerRadius: 16, style: .continuous)) // 执行语句
                    } // 结束代码块
                    .disabled(isSaving) // 执行语句

                    if let pageURL = detail.pageURL { // 条件判断
                        Link(destination: pageURL) { // 调用 Link
                            HStack { // 执行语句
                                Image(systemName: "safari.fill") // 调用 Image
                                Text("打开来源网页") // 调用 Text
                                Spacer() // 调用 Spacer
                                Image(systemName: "arrow.up.right") // 调用 Image
                            } // 结束代码块
                            .font(.subheadline.weight(.semibold)) // 执行语句
                            .padding(15) // 执行语句
                            .background(Color.white.opacity(0.85)) // 执行语句
                            .foregroundStyle(AppTheme.teal) // 执行语句
                            .clipShape(RoundedRectangle(cornerRadius: 16, style: .continuous)) // 执行语句
                        } // 结束代码块
                    } // 结束代码块

                    VStack(alignment: .leading, spacing: 8) { // 调用 VStack
                        Label("iOS 壁纸说明", systemImage: "info.circle.fill") // 调用 Label
                            .font(.subheadline.weight(.bold)) // 执行语句
                            .foregroundStyle(AppTheme.teal) // 执行语句
                        Text("iOS 不允许第三方 App 直接更改墙纸。保存后请打开“照片” → 选择图片 → 分享或“用作墙纸”，再按系统提示确认。") // 调用 Text
                            .font(.footnote) // 执行语句
                            .foregroundStyle(AppTheme.muted) // 执行语句
                            .fixedSize(horizontal: false, vertical: true) // 执行语句
                    } // 结束代码块
                    .padding(16) // 执行语句
                    .frame(maxWidth: .infinity, alignment: .leading) // 执行语句
                    .background(AppTheme.gold.opacity(0.18)) // 执行语句
                    .clipShape(RoundedRectangle(cornerRadius: 16, style: .continuous)) // 执行语句
                } // 结束代码块
                .padding(18) // 执行语句
            } // 结束代码块
            .background(AppTheme.background.ignoresSafeArea()) // 执行语句
            .navigationTitle("预览") // 执行语句
            .navigationBarTitleDisplayMode(.inline) // 执行语句
            .toolbar { // 执行语句
                ToolbarItem(placement: .topBarTrailing) { // 调用 ToolbarItem
                    Button("关闭") { // 调用 Button
                        dismiss() // 调用 dismiss
                    } // 结束代码块
                } // 结束代码块
            } // 结束代码块
            .alert("保存结果", isPresented: $showResult) { // 执行语句
                Button("好", role: .cancel) {} // 调用 Button
            } message: { // 执行语句
                Text(resultMessage ?? "") // 调用 Text
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    private var detailPlaceholder: some View { // 声明变量 detailPlaceholder
        ZStack { // 执行语句
            AppTheme.teal // 执行语句
            Image(systemName: "photo") // 调用 Image
                .font(.system(size: 52)) // 执行语句
                .foregroundStyle(.white.opacity(0.65)) // 执行语句
        } // 结束代码块
        .frame(height: 260) // 执行语句
    } // 结束代码块

    private func saveToPhotos() async { // 定义函数 saveToPhotos
        isSaving = true // 赋值 isSaving
        defer { isSaving = false } // 延迟清理逻辑
        do { // 执行循环体
            let data = try await ImageDownloader.data(from: detail.fullURL) // 声明常量 data
            try await PhotoLibrarySaver.save(data: data) // 异常捕获块
            resultMessage = "已保存到相册。打开“照片”后手动设为墙纸。" // 赋值 resultMessage
        } catch { // 捕获并处理异常
            resultMessage = error.localizedDescription // 赋值 resultMessage
        } // 结束代码块
        showResult = true // 赋值 showResult
    } // 结束代码块
} // 结束代码块

struct AboutView: View { // 定义结构体 AboutView
    var body: some View { // 声明变量 body
        NavigationStack { // 执行语句
            ScrollView { // 执行语句
                VStack(alignment: .leading, spacing: 18) { // 调用 VStack
                    PageHeader( // 调用 PageHeader
                        eyebrow: "WALLPAPER STUDIO FOR IOS", // 执行语句
                        title: "关于", // 执行语句
                        subtitle: "这是 wallpaper-rs 的 iPhone / iPad 原生入口。" // 执行语句
                    ) // 结束代码块

                    VStack(alignment: .leading, spacing: 14) { // 调用 VStack
                        Label("浏览必应每日壁纸与 4K 图库", systemImage: "sparkles") // 调用 Label
                        Label("原图保存到系统相册", systemImage: "photo.on.rectangle.angled") // 调用 Label
                        Label("按 iPhone 安全区与触控尺寸设计", systemImage: "iphone") // 调用 Label
                    } // 结束代码块
                    .font(.subheadline) // 执行语句
                    .foregroundStyle(AppTheme.ink) // 执行语句
                    .padding(18) // 执行语句
                    .frame(maxWidth: .infinity, alignment: .leading) // 执行语句
                    .studioCard() // 执行语句

                    VStack(alignment: .leading, spacing: 9) { // 调用 VStack
                        Text("为什么不能直接设置壁纸？") // 调用 Text
                            .font(.headline) // 执行语句
                            .foregroundStyle(AppTheme.ink) // 执行语句
                        Text("iOS 没有向第三方 App 开放修改系统墙纸的能力。这个限制无法通过签名、描述文件或侧载绕过，因此 iOS 版把“保存到相册”作为最终操作。") // 调用 Text
                            .font(.footnote) // 执行语句
                            .foregroundStyle(AppTheme.muted) // 执行语句
                            .fixedSize(horizontal: false, vertical: true) // 执行语句
                    } // 结束代码块
                    .padding(18) // 执行语句
                    .frame(maxWidth: .infinity, alignment: .leading) // 执行语句
                    .background(AppTheme.teal.opacity(0.09)) // 执行语句
                    .clipShape(RoundedRectangle(cornerRadius: 20, style: .continuous)) // 执行语句

                    Link(destination: URL(string: "https://github.com/shuying-code/wallpaper-rs")!) { // 调用 Link
                        HStack { // 执行语句
                            Image(systemName: "chevron.left.forwardslash.chevron.right") // 调用 Image
                            Text("查看开源项目") // 调用 Text
                            Spacer() // 调用 Spacer
                            Image(systemName: "arrow.up.right") // 调用 Image
                        } // 结束代码块
                        .font(.subheadline.weight(.semibold)) // 执行语句
                        .padding(16) // 执行语句
                        .background(Color.white.opacity(0.85)) // 执行语句
                        .foregroundStyle(AppTheme.terracotta) // 执行语句
                        .clipShape(RoundedRectangle(cornerRadius: 16, style: .continuous)) // 执行语句
                    } // 结束代码块

                    Text("版本 \(Bundle.main.infoDictionary?["CFBundleShortVersionString"] as? String ?? "0.14.14") · 非 App Store 侧载构建") // 调用 Text
                        .font(.caption) // 执行语句
                        .foregroundStyle(AppTheme.muted) // 执行语句
                } // 结束代码块
                .padding(.horizontal, 18) // 执行语句
                .padding(.top, 12) // 执行语句
                .padding(.bottom, 28) // 执行语句
            } // 结束代码块
            .background(AppTheme.background.ignoresSafeArea()) // 执行语句
            .navigationBarTitleDisplayMode(.inline) // 执行语句
        } // 结束代码块
    } // 结束代码块
} // 结束代码块
