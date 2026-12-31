import Foundation // 引入依赖 Foundation
import Photos // 引入依赖 Photos
import UIKit // 引入依赖 UIKit

enum WallpaperError: LocalizedError { // 定义枚举 WallpaperError
    case badResponse(Int) // 分支选项
    case invalidResponse // 分支选项
    case emptyImage // 分支选项
    case invalidImage // 分支选项
    case photoAccessDenied // 分支选项
    case saveFailed(String) // 分支选项

    var errorDescription: String? { // 声明变量 errorDescription
        switch self { // 分支匹配
        case .badResponse(let code): // 分支选项
            return "服务器返回 HTTP \(code)。" // 返回结果
        case .invalidResponse: // 分支选项
            return "服务器返回的数据格式不正确。" // 返回结果
        case .emptyImage: // 分支选项
            return "下载到的图片为空。" // 返回结果
        case .invalidImage: // 分支选项
            return "图片解码失败，换一张试试。" // 返回结果
        case .photoAccessDenied: // 分支选项
            return "没有相册写入权限。请到设置 → 隐私与安全性 → 照片中允许访问。" // 返回结果
        case .saveFailed(let message): // 分支选项
            return "保存失败：\(message)" // 返回结果
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

private enum HTTPSupport { // 定义枚举 HTTPSupport
    static let userAgent = // 声明常量 userAgent
        "Mozilla/5.0 (iPhone; CPU iPhone OS 17_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.0 Mobile/15E148 Safari/604.1" // 执行语句

    static func validate(_ response: URLResponse) throws { // 定义函数 validate
        guard let http = response as? HTTPURLResponse else { // 前置条件守卫
            throw WallpaperError.invalidResponse // 抛出异常
        } // 结束代码块
        guard (200..<300).contains(http.statusCode) else { // 前置条件守卫
            throw WallpaperError.badResponse(http.statusCode) // 抛出异常
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

struct BingDailyService { // 定义结构体 BingDailyService
    private struct Response: Decodable { // 定义结构体 Response
        let images: [Image] // 声明常量 images
    } // 结束代码块

    private struct Image: Decodable { // 定义结构体 Image
        let url: String? // 声明常量 url
        let urlbase: String? // 声明常量 urlbase
        let title: String? // 声明常量 title
        let copyright: String? // 声明常量 copyright
        let startdate: String? // 声明常量 startdate
    } // 结束代码块

    func fetch(count: Int = 8) async throws -> [DailyWallpaper] { // 定义函数 fetch
        var components = URLComponents(string: "https://cn.bing.com/HPImageArchive.aspx")! // 声明变量 components
        components.queryItems = [ // 赋值 components.queryItems
            URLQueryItem(name: "format", value: "js"), // 调用 URLQueryItem
            URLQueryItem(name: "idx", value: "0"), // 调用 URLQueryItem
            URLQueryItem(name: "n", value: String(max(1, min(count, 8)))), // 调用 URLQueryItem
            URLQueryItem(name: "mkt", value: "zh-CN") // 调用 URLQueryItem
        ] // 结束代码块
        guard let url = components.url else { // 前置条件守卫
            throw WallpaperError.invalidResponse // 抛出异常
        } // 结束代码块

        var request = URLRequest(url: url) // 声明变量 request
        request.setValue(HTTPSupport.userAgent, forHTTPHeaderField: "User-Agent") // 执行语句
        request.setValue("https://cn.bing.com/", forHTTPHeaderField: "Referer") // 执行语句

        let (data, response) = try await URLSession.shared.data(for: request) // 赋值 let (data, response)
        try HTTPSupport.validate(response) // 异常捕获块
        let payload = try JSONDecoder().decode(Response.self, from: data) // 声明常量 payload

        return payload.images.compactMap { image in // 返回结果
            guard let path = image.url, !path.isEmpty else { return nil } // 前置条件守卫
            let base = URL(string: "https://cn.bing.com/")! // 声明常量 base
            guard let thumbnail = URL(string: path, relativeTo: base)?.absoluteURL else { // 前置条件守卫
                return nil // 返回结果
            } // 结束代码块

            let fullPath: String // 声明常量 fullPath
            if let urlbase = Self.imageBase(image.urlbase) { // 条件判断
                fullPath = "/th?id=\(urlbase)_UHD.jpg" // 赋值 fullPath
            } else { // 否则分支
                let pathWithoutQuery = path.split(separator: "&").first.map(String.init) ?? path // 声明常量 pathWithoutQuery
                fullPath = pathWithoutQuery.replacingOccurrences(of: "_1920x1080", with: "_UHD") // 赋值 fullPath
            } // 结束代码块
            guard let fullURL = URL(string: fullPath, relativeTo: base)?.absoluteURL else { // 前置条件守卫
                return nil // 返回结果
            } // 结束代码块

            let date = image.startdate ?? "" // 声明常量 date
            let title = (image.title?.isEmpty == false ? image.title! : "必应每日壁纸") // 声明常量 title
            return DailyWallpaper( // 返回结果
                id: "\(date)-\(image.urlbase ?? path)", // 执行语句
                title: title, // 执行语句
                copyright: image.copyright ?? "Microsoft Bing", // 执行语句
                date: date, // 执行语句
                thumbnailURL: thumbnail, // 执行语句
                fullURL: fullURL // 执行语句
            ) // 结束代码块
        } // 结束代码块
    } // 结束代码块

    private static func imageBase(_ raw: String?) -> String? { // 定义函数 imageBase
        guard var value = raw?.trimmingCharacters(in: .whitespacesAndNewlines), !value.isEmpty else { // 前置条件守卫
            return nil // 返回结果
        } // 结束代码块
        if let range = value.range(of: "id=") { // 条件判断
            value = String(value[range.upperBound...]) // 赋值 value
        } // 结束代码块
        let base = value.split(separator: "&").first.map(String.init) ?? value // 声明常量 base
        return base.isEmpty ? nil : base // 返回结果
    } // 结束代码块
} // 结束代码块

struct BingGalleryService { // 定义结构体 BingGalleryService
    private let base = URL(string: "https://bing.ioliu.cn")! // 声明常量 base
    private let session: URLSession // 声明常量 session

    private struct Challenge: Decodable { // 定义结构体 Challenge
        let nonce: String // 声明常量 nonce
        let token: String // 声明常量 token
    } // 结束代码块

    private struct Response: Decodable { // 定义结构体 Response
        let items: [Item] // 声明常量 items
        let page: Int? // 声明常量 page
        let pageSize: Int? // 声明常量 pageSize
        let total: Int? // 声明常量 total
        let hasMore: Bool? // 声明常量 hasMore
    } // 结束代码块

    private struct Item: Decodable { // 定义结构体 Item
        let slug: String? // 声明常量 slug
        let urlbase: String? // 声明常量 urlbase
        let title: String? // 声明常量 title
    } // 结束代码块

    init() { // 调用 init
        let configuration = URLSessionConfiguration.default // 声明常量 configuration
        configuration.httpCookieStorage = HTTPCookieStorage.shared // 赋值 configuration.httpCoo...
        configuration.httpShouldSetCookies = true // 赋值 configuration.httpSho...
        configuration.timeoutIntervalForRequest = 20 // 赋值 configuration.timeout...
        configuration.timeoutIntervalForResource = 40 // 赋值 configuration.timeout...
        session = URLSession(configuration: configuration) // 赋值 session
    } // 结束代码块

    func list(page: Int, query: String) async throws -> GalleryPage { // 定义函数 list
        var components = URLComponents( // 声明变量 components
            url: base.appendingPathComponent("api/wallpapers"), // 执行语句
            resolvingAgainstBaseURL: false // 执行语句
        )! // 执行语句
        var items = [ // 声明变量 items
            URLQueryItem(name: "page", value: String(max(1, page))), // 调用 URLQueryItem
            URLQueryItem(name: "pageSize", value: "24") // 调用 URLQueryItem
        ] // 结束代码块
        if !query.isEmpty { // 条件判断
            items.append(URLQueryItem(name: "q", value: query)) // 执行语句
        } // 结束代码块
        components.queryItems = items // 赋值 components.queryItems
        guard let url = components.url else { // 前置条件守卫
            throw WallpaperError.invalidResponse // 抛出异常
        } // 结束代码块

        var lastError: Error? // 声明变量 lastError
        for attempt in 0..<3 { // 遍历循环
            do { // 执行循环体
                let data = try await load(url: url) // 声明常量 data
                return try parse(data: data, requestedPage: page) // 返回结果
            } catch { // 捕获并处理异常
                lastError = error // 赋值 lastError
                try? await Task.sleep(nanoseconds: 800_000_000) // 执行语句
            } // 结束代码块
        } // 结束代码块
        throw lastError ?? WallpaperError.invalidResponse // 抛出异常
    } // 结束代码块

    private func load(url: URL) async throws -> Data { // 定义函数 load
        let challengeURL = base.appendingPathComponent("api/public/challenge") // 声明常量 challengeURL
        var challengeRequest = URLRequest(url: challengeURL) // 声明变量 challengeRequest
        challengeRequest.setValue("https://bing.ioliu.cn/", forHTTPHeaderField: "Referer") // 执行语句
        challengeRequest.setValue(HTTPSupport.userAgent, forHTTPHeaderField: "User-Agent") // 执行语句
        let (challengeData, challengeResponse) = try await session.data(for: challengeRequest) // 赋值 let (challengeData, c...
        try HTTPSupport.validate(challengeResponse) // 异常捕获块

        if let http = challengeResponse as? HTTPURLResponse { // 条件判断
            let fields = http.allHeaderFields.reduce(into: [String: String]()) { result, pair in // 声明常量 fields
                if let key = pair.key as? String { // 条件判断
                    result[key] = String(describing: pair.value) // 赋值 result[key]
                } // 结束代码块
            } // 结束代码块
            HTTPCookie.cookies(withResponseHeaderFields: fields, for: challengeURL).forEach { // 执行语句
                HTTPCookieStorage.shared.setCookie($0) // 执行语句
            } // 结束代码块
        } // 结束代码块

        let challenge = try JSONDecoder().decode(Challenge.self, from: challengeData) // 声明常量 challenge
        var request = URLRequest(url: url) // 声明变量 request
        request.setValue("https://bing.ioliu.cn/", forHTTPHeaderField: "Referer") // 执行语句
        request.setValue(HTTPSupport.userAgent, forHTTPHeaderField: "User-Agent") // 执行语句
        request.setValue(challenge.nonce, forHTTPHeaderField: "x-bf-nonce") // 执行语句
        request.setValue(challenge.token, forHTTPHeaderField: "x-bf-token") // 执行语句
        request.setValue( // 执行语句
            String(Int(Date().timeIntervalSince1970 * 1000)), // 调用 String
            forHTTPHeaderField: "x-bf-ts" // 执行语句
        ) // 结束代码块
        if let cookies = HTTPCookieStorage.shared.cookies(for: url), !cookies.isEmpty { // 条件判断
            request.setValue( // 执行语句
                cookies.map { "\($0.name)=\($0.value)" }.joined(separator: "; "), // 执行语句
                forHTTPHeaderField: "Cookie" // 执行语句
            ) // 结束代码块
        } // 结束代码块

        let (data, response) = try await session.data(for: request) // 赋值 let (data, response)
        try HTTPSupport.validate(response) // 异常捕获块
        return data // 返回结果
    } // 结束代码块

    private func parse(data: Data, requestedPage: Int) throws -> GalleryPage { // 定义函数 parse
        let payload = try JSONDecoder().decode(Response.self, from: data) // 声明常量 payload
        let baseURL = URL(string: "https://cn.bing.com")! // 声明常量 baseURL
        let items = payload.items.enumerated().compactMap { index, item -> GalleryItem? in // 声明常量 items
            guard let urlbase = item.urlbase, !urlbase.isEmpty else { return nil } // 前置条件守卫
            let fullPath: String // 声明常量 fullPath
            let thumbnailPath: String // 声明常量 thumbnailPath
            if urlbase.hasPrefix("OHR.") { // 条件判断
                fullPath = "/th?id=\(urlbase)_UHD.jpg" // 赋值 fullPath
                thumbnailPath = "/th?id=\(urlbase)_1920x1080.jpg&w=800&h=450" // 赋值 thumbnailPath
            } else { // 否则分支
                fullPath = "/th?id=\(urlbase)&rs=2&c=1&w=3840&h=2160" // 赋值 fullPath
                thumbnailPath = "/th?id=\(urlbase)&rs=2&c=1&w=800&h=450" // 赋值 thumbnailPath
            } // 结束代码块
            guard // 执行语句
                let fullURL = URL(string: fullPath, relativeTo: baseURL)?.absoluteURL, // 声明常量 fullURL
                let thumbnailURL = URL(string: thumbnailPath, relativeTo: baseURL)?.absoluteURL // 声明常量 thumbnailURL
            else { // 否则分支
                return nil // 返回结果
            } // 结束代码块
            let slug = item.slug ?? "\(requestedPage)-\(index)" // 声明常量 slug
            return GalleryItem( // 返回结果
                id: slug, // 执行语句
                title: item.title ?? "", // 执行语句
                thumbnailURL: thumbnailURL, // 执行语句
                fullURL: fullURL, // 执行语句
                pageURL: URL(string: "https://bing.ioliu.cn/wallpapers/\(slug)") // 执行语句
            ) // 结束代码块
        } // 结束代码块

        let pageSize = max(1, payload.pageSize ?? 24) // 声明常量 pageSize
        let total = payload.total ?? 0 // 声明常量 total
        let fallbackHasMore = requestedPage * pageSize < total // 声明常量 fallbackHasMore
        return GalleryPage( // 返回结果
            items: items, // 执行语句
            page: payload.page ?? requestedPage, // 执行语句
            hasMore: payload.hasMore ?? fallbackHasMore // 执行语句
        ) // 结束代码块
    } // 结束代码块
} // 结束代码块

enum ImageDownloader { // 定义枚举 ImageDownloader
    static func data(from url: URL) async throws -> Data { // 定义函数 data
        var request = URLRequest(url: url) // 声明变量 request
        request.setValue(HTTPSupport.userAgent, forHTTPHeaderField: "User-Agent") // 执行语句
        request.setValue("https://cn.bing.com/", forHTTPHeaderField: "Referer") // 执行语句
        let (data, response) = try await URLSession.shared.data(for: request) // 赋值 let (data, response)
        try HTTPSupport.validate(response) // 异常捕获块
        guard !data.isEmpty else { // 前置条件守卫
            throw WallpaperError.emptyImage // 抛出异常
        } // 结束代码块
        return data // 返回结果
    } // 结束代码块
} // 结束代码块

enum PhotoLibrarySaver { // 定义枚举 PhotoLibrarySaver
    static func save(data: Data) async throws { // 定义函数 save
        let status = await withCheckedContinuation { continuation in // 声明常量 status
            PHPhotoLibrary.requestAuthorization(for: .addOnly) { status in // 执行语句
                continuation.resume(returning: status) // 执行语句
            } // 结束代码块
        } // 结束代码块
        guard status == .authorized || status == .limited else { // 前置条件守卫
            throw WallpaperError.photoAccessDenied // 抛出异常
        } // 结束代码块
        guard let image = UIImage(data: data) else { // 前置条件守卫
            throw WallpaperError.invalidImage // 抛出异常
        } // 结束代码块

        try await withCheckedThrowingContinuation { (continuation: CheckedContinuation<Void, Error>) in // 异常捕获块
            PHPhotoLibrary.shared().performChanges { // 执行语句
                PHAssetChangeRequest.creationRequestForAsset(from: image) // 执行语句
            } completionHandler: { success, error in // 执行语句
                if success { // 条件判断
                    continuation.resume() // 执行语句
                } else { // 否则分支
                    continuation.resume( // 执行语句
                        throwing: WallpaperError.saveFailed(error?.localizedDescription ?? "未知错误") // 执行语句
                    ) // 结束代码块
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
} // 结束代码块
