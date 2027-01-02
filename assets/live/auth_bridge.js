// Adapted from ysp-live (assets/auth_bridge.js), MIT licensed.
// Copyright (c) 2026 ysp-live contributors.
(function () { // 执行语句
  if (window.__yspBridgeInstalled) return; // 条件判断
  try { // 异常捕获块
    if (window.top && window !== window.top) return; // 条件判断
  } catch (_) { // 捕获并处理异常
    return; // 返回结果
  } // 结束代码块
  window.__yspBridgeInstalled = true; // 赋值 window.__yspBridgeIns...

  var lastUrl = ""; // 声明变量 lastUrl
  var lastPid = ""; // 声明变量 lastPid
  var lastDefn = ""; // 声明变量 lastDefn
  var captured = false; // 声明变量 captured
  var nativeOwnsStream = false; // 声明变量 nativeOwnsStream
  var nudgeTimer = null; // 声明变量 nudgeTimer
  var nudgeAttempts = 0; // 声明变量 nudgeAttempts
  var focusedVideo = null; // 声明变量 focusedVideo
  var requestedPid = ""; // 声明变量 requestedPid
  var lastVideoWidth = 0; // 声明变量 lastVideoWidth
  var lastVideoHeight = 0; // 声明变量 lastVideoHeight
  var nextVideoId = 0; // 声明变量 nextVideoId
  var backupVideo = null; // 声明变量 backupVideo
  var backupHls = null; // 声明变量 backupHls
  var lastHeartbeatTime = -1; // 声明变量 lastHeartbeatTime
  var heartbeatTimer = null; // 声明变量 heartbeatTimer
  var geoBlockedReported = false; // 避免 flv.js 重试 403 时重复上报
  var MAX_BRIDGE_MESSAGE_LENGTH = 128 * 1024; // 声明变量 MAX_BRIDGE_MESSAGE_LENGTH

  function endsWithText(value, suffix) { // 定义函数 endsWithText
    return ( // 返回结果
      typeof value === "string" && // 执行语句
      value.length >= suffix.length && // 执行语句
      value.slice(value.length - suffix.length) === suffix // 执行语句
    ); // 执行语句
  } // 结束代码块

  function isConnectedNode(node) { // 定义函数 isConnectedNode
    if (!node) return false; // 条件判断
    if (typeof node.isConnected === "boolean") return node.isConnected; // 条件判断
    try { // 异常捕获块
      return document.documentElement.contains(node); // 返回结果
    } catch (_) { // 捕获并处理异常
      return false; // 返回结果
    } // 结束代码块
  } // 结束代码块

  function forEachMedia(visitor) { // 定义函数 forEachMedia
    var media = document.querySelectorAll("video,audio"); // 声明变量 media
    for (var i = 0; i < media.length; i += 1) { // 遍历循环
      try { // 异常捕获块
        visitor(media[i]); // 调用 visitor
      } catch (_) {} // 捕获并处理异常
    } // 结束代码块
  } // 结束代码块

  function pinToViewport(node) { // 定义函数 pinToViewport
    node.style.setProperty("top", "0", "important"); // 执行语句
    node.style.setProperty("right", "0", "important"); // 执行语句
    node.style.setProperty("bottom", "0", "important"); // 执行语句
    node.style.setProperty("left", "0", "important"); // 执行语句
    node.style.setProperty("width", "100vw", "important"); // 执行语句
    node.style.setProperty("height", "100vh", "important"); // 执行语句
  } // 结束代码块

  function requestedPidFromLocation() { // 定义函数 requestedPidFromLocation
    try { // 异常捕获块
      var host = String(location.hostname || "").toLowerCase(); // 声明变量 host
      if (host === "gdtv.cn" || endsWithText(host, ".gdtv.cn")) { // 条件判断
        var gdMatch = /\/tvChannelDetail\/(\d+)(?:[/?#]|$)/i.exec(location.pathname); // 声明变量 gdMatch
        return gdMatch ? "gdtv-" + gdMatch[1] : ""; // 返回结果
      } // 结束代码块
      if (host === "fengshows.com" || endsWithText(host, ".fengshows.com")) { // 条件判断
        var fsMatch = /\/live\/([0-9a-fA-F-]{8,64})(?:[/?#]|$)/.exec(location.pathname); // 声明变量 fsMatch
        return fsMatch ? "fengshows-" + fsMatch[1].toLowerCase() : ""; // 返回结果
      } // 结束代码块
      var match = /[?&]pid=([^&#]+)/.exec(location.href); // 声明变量 match
      return match ? decodeURIComponent(match[1]) : ""; // 返回结果
    } catch (_) { // 捕获并处理异常
      return ""; // 返回结果
    } // 结束代码块
  } // 结束代码块

  requestedPid = requestedPidFromLocation(); // 赋值 requestedPid

  function syncNativeMode() { // 定义函数 syncNativeMode
    try { // 异常捕获块
      if ( // 条件判断
        window.YspAndroidBridge && // 执行语句
        typeof window.YspAndroidBridge.isOfficialPlayerMode === "function" // 执行语句
      ) { // 执行语句
        nativeOwnsStream = !window.YspAndroidBridge.isOfficialPlayerMode(); // 赋值 nativeOwnsStream
        if (nativeOwnsStream) silenceOfficialPlayback(); // 条件判断
      } // 结束代码块
    } catch (_) {} // 捕获并处理异常
  } // 结束代码块

  function allowedHost() { // 定义函数 allowedHost
    var host = String(location.hostname || "").toLowerCase(); // 声明变量 host
    return ( // 返回结果
      host === "yangshipin.cn" || // 执行语句
      endsWithText(host, ".yangshipin.cn") || // 调用 endsWithText
      host === "cctv.com" || // 执行语句
      endsWithText(host, ".cctv.com") || // 调用 endsWithText
      host === "cctv.cn" || // 执行语句
      endsWithText(host, ".cctv.cn") || // 调用 endsWithText
      host === "cntv.cn" || // 执行语句
      endsWithText(host, ".cntv.cn") || // 调用 endsWithText
      host === "fengshows.com" || // 执行语句
      endsWithText(host, ".fengshows.com") || // 调用 endsWithText
      host === "fengshows.cn" || // 执行语句
      endsWithText(host, ".fengshows.cn") || // 调用 endsWithText
      host === "gdtv.cn" || // 执行语句
      endsWithText(host, ".gdtv.cn") || // 调用 endsWithText
      host === "itouchtv.cn" || // 执行语句
      endsWithText(host, ".itouchtv.cn") // 调用 endsWithText
    ); // 执行语句
  } // 结束代码块

  function isGdtvPage() {
    var host = String(location.hostname || "").toLowerCase();
    return host === "gdtv.cn" || endsWithText(host, ".gdtv.cn");
  }

  function isFengshowsPage() {
    var host = String(location.hostname || "").toLowerCase();
    return host === "fengshows.com" || endsWithText(host, ".fengshows.com");
  }

  function isFengshowsMediaUrl(url) {
    try {
      var parsed = new URL(String(url), location.href);
      var host = String(parsed.hostname || "").toLowerCase();
      var lowerPath = String(parsed.pathname || "").toLowerCase();
      var hostOk =
        host === "fengshows.com" ||
        endsWithText(host, ".fengshows.com") ||
        host === "fengshows.cn" ||
        endsWithText(host, ".fengshows.cn");
      return hostOk && (endsWithText(lowerPath, ".flv") || endsWithText(lowerPath, ".m3u8"));
    } catch (_) {
      return false;
    }
  }

  function isGdtvChannelDetailUrl(url) {
    try {
      var parsed = new URL(String(url), location.href);
      var host = String(parsed.hostname || "").toLowerCase();
      if (!(host === "gdtv.cn" || endsWithText(host, ".gdtv.cn"))) return false;
      return /\/api\/tv\/v2\/tvChannel\/(\d+)\/?$/.test(parsed.pathname);
    } catch (_) {
      return false;
    }
  }

  function gdtvChannelIdFromUrl(url) {
    try {
      var parsed = new URL(String(url), location.href);
      var m = /\/api\/tv\/v2\/tvChannel\/(\d+)\/?$/.exec(parsed.pathname);
      return m ? m[1] : "";
    } catch (_) {
      return "";
    }
  }

  function isFengshowsAuthUrl(url) {
    try {
      var parsed = new URL(String(url), location.href);
      var host = String(parsed.hostname || "").toLowerCase();
      return (
        (host === "fengshows.cn" || endsWithText(host, ".fengshows.cn") ||
          host === "fengshows.com" || endsWithText(host, ".fengshows.com")) &&
        /\/hub\/live\/auth-url\/?$/.test(parsed.pathname)
      );
    } catch (_) {
      return false;
    }
  }

  function isHttpsM3u8(url) {
    try {
      var parsed = new URL(String(url), location.href);
      return (
        parsed.protocol === "https:" &&
        endsWithText(String(parsed.pathname || "").toLowerCase(), ".m3u8")
      );
    } catch (_) {
      return false;
    }
  }

  function emitLiveInfo(payload) {
    if (!payload || typeof payload.playurl !== "string" || !payload.playurl) return;
    var playurl = payload.playurl;
    var definition = payload.defn == null ? "" : String(payload.defn);
    var livePid = payload.livepid == null ? "" : String(payload.livepid);
    if (requestedPid && livePid && livePid !== requestedPid) return;
    if (playurl === lastUrl && livePid === lastPid && definition === lastDefn) {
      return;
    }
    lastUrl = playurl;
    lastPid = livePid;
    lastDefn = definition;
    captured = true;
    stopNudge();
    post({
      type: "live_info",
      playurl: playurl,
      defn: payload.defn || null,
      livepid: livePid || null,
      encrypt: payload.encrypt == null ? null : payload.encrypt,
      formats: Array.isArray(payload.formats) ? payload.formats : [],
      backupurls: Array.isArray(payload.backupurls) ? payload.backupurls : [],
    });
  }

  function reportFengshowsGeoBlocked() {
    if (geoBlockedReported) return;
    geoBlockedReported = true;
    var message = "该频道受官方地区限制，当前地区暂不可播（HTTP 403）";
    post({
      type: "playback_error",
      backup: false,
      message: message,
    });
    if (!captured) {
      post({
        type: "error",
        code: "geo_blocked",
        message: message,
      });
    }
  }

  function handleGdtvChannelResponse(data, requestUrl) {
    if (!data || typeof data !== "object") return;
    var playUrlRaw = data.playUrl;
    var parsedMap = null;
    if (typeof playUrlRaw === "string") {
      parsedMap = parseMaybeJson(playUrlRaw);
    } else if (playUrlRaw && typeof playUrlRaw === "object") {
      parsedMap = playUrlRaw;
    }
    if (!parsedMap || typeof parsedMap !== "object") return;
    var order = ["uhd", "4k", "fhd", "hd", "shd", "sd", "ld"];
    var keys = [];
    for (var i = 0; i < order.length; i += 1) {
      if (typeof parsedMap[order[i]] === "string" && isHttpsM3u8(parsedMap[order[i]])) {
        keys.push(order[i]);
      }
    }
    var extraKeys = Object.keys(parsedMap);
    for (var j = 0; j < extraKeys.length; j += 1) {
      var k = extraKeys[j];
      if (keys.indexOf(k) < 0 && typeof parsedMap[k] === "string" && isHttpsM3u8(parsedMap[k])) {
        keys.push(k);
      }
    }
    if (!keys.length) return;
    var labelMap = {
      uhd: "4K 超高清",
      "4k": "4K 超高清",
      fhd: "蓝光 1080P",
      hd: "高清",
      shd: "超清 720P",
      sd: "标清",
      ld: "流畅",
    };
    var primaryKey = keys[0];
    var primaryUrl = parsedMap[primaryKey];
    var backupurls = [];
    var formats = [];
    for (var m = 0; m < keys.length; m += 1) {
      var key = keys[m];
      var candidate = parsedMap[key];
      if (m > 0 && candidate !== primaryUrl && backupurls.indexOf(candidate) < 0) {
        backupurls.push(candidate);
      }
      formats.push({
        id: m + 1,
        fn: key,
        fnname: labelMap[key.toLowerCase()] || key.toUpperCase(),
        defnname: labelMap[key.toLowerCase()] || key.toUpperCase(),
        defnrate: "",
        encrypt: 0,
      });
    }
    var pk = data.pk != null ? String(data.pk) : gdtvChannelIdFromUrl(requestUrl);
    var livePid = pk ? "gdtv-" + pk : requestedPidFromLocation();
    emitLiveInfo({
      playurl: primaryUrl,
      defn: primaryKey,
      livepid: livePid,
      encrypt: 0,
      formats: formats,
      backupurls: backupurls,
    });
  }

  function handleFengshowsAuthResponse(data) {
    if (!data || typeof data !== "object") return;
    var body = data.data && typeof data.data === "object" ? data.data : data;
    var liveUrl = body && body.live_url;
    if (typeof liveUrl !== "string" || !isHttpsM3u8(liveUrl)) return;
    var livePid = requestedPid || requestedPidFromLocation();
    emitLiveInfo({
      playurl: liveUrl,
      defn: "hd",
      livepid: livePid,
      encrypt: 0,
      formats: [{ id: 1, fn: "hd", fnname: "高清", defnname: "高清", defnrate: "", encrypt: 0 }],
      backupurls: [],
    });
  }

  function handleFengshowsMediaResult(url, status) {
    if (status === 403) {
      reportFengshowsGeoBlocked();
      return;
    }
    if (!(status >= 200 && status < 300)) return;
    try {
      var parsed = new URL(String(url), location.href);
      if (parsed.protocol !== "https:") return;
      var lowerPath = String(parsed.pathname || "").toLowerCase();
      var isFlv = endsWithText(lowerPath, ".flv");
      var isM3u8 = endsWithText(lowerPath, ".m3u8");
      if (!isFlv && !isM3u8) return;
      var livePid = requestedPid || requestedPidFromLocation();
      emitLiveInfo({
        playurl: parsed.href,
        defn: "hd",
        livepid: livePid,
        encrypt: isFlv ? 1 : 0,
        formats: [{ id: 1, fn: "hd", fnname: "高清", defnname: "高清", defnrate: "", encrypt: isFlv ? 1 : 0 }],
        backupurls: [],
      });
    } catch (_) {}
  }

  function applyPreferredAudio(video) {
    if (!video) return;
    if (window.__yspHostMuted) {
      video.muted = true;
      return;
    }
    video.muted = false;
    if (Number(video.volume || 0) === 0) video.volume = 1;
  }

  function post(payload) { // 定义函数 post
    if (!allowedHost()) return; // 条件判断
    var text; // 声明变量 text
    try { // 异常捕获块
      if ( // 条件判断
        typeof window.__yspBridgeSessionToken === "string" && // 执行语句
        window.__yspBridgeSessionToken // 执行语句
      ) { // 执行语句
        payload.__yspBridgeToken = window.__yspBridgeSessionToken; // 赋值 payload.__yspBridgeToken
      } // 结束代码块
      text = JSON.stringify(payload); // 赋值 text
      if (text.length > MAX_BRIDGE_MESSAGE_LENGTH) return; // 条件判断
    } catch (_) { // 捕获并处理异常
      return; // 返回结果
    } // 结束代码块

    try { // 异常捕获块
      if (window.ipc && typeof window.ipc.postMessage === "function") { // 条件判断
        window.ipc.postMessage(text); // 执行语句
      } else if ( // 否则若满足条件
        window.YspAndroidBridge && // 执行语句
        typeof window.YspAndroidBridge.postMessage === "function" // 执行语句
      ) { // 执行语句
        window.YspAndroidBridge.postMessage(text); // 执行语句
      } else if ( // 否则若满足条件
        window.chrome && // 执行语句
        window.chrome.webview && // 执行语句
        typeof window.chrome.webview.postMessage === "function" // 执行语句
      ) { // 执行语句
        window.chrome.webview.postMessage(text); // 执行语句
      } // 结束代码块
    } catch (_) { // 捕获并处理异常
      // The host may have destroyed the bridge while the page was unloading.（中文说明）
    } // 结束代码块
  } // 结束代码块

  function simplifyFormats(formats) { // 定义函数 simplifyFormats
    if (!Array.isArray(formats)) return []; // 条件判断
    return formats.map(function (item) { // 返回结果
      return { // 返回结果
        id: item && item.id, // 执行语句
        fn: item && item.fn, // 执行语句
        fnname: item && item.fnname, // 执行语句
        defnname: item && item.defnname, // 执行语句
        defnrate: item && item.defnrate, // 执行语句
        encrypt: item && item.encrypt, // 执行语句
      }; // 结束代码块
    }); // 结束代码块
  } // 结束代码块

  function findOfficialVideo() { // 定义函数 findOfficialVideo
    if ( // 条件判断
      window.__yspBackupActive && // 执行语句
      backupVideo && // 执行语句
      isConnectedNode(backupVideo) // 调用 isConnectedNode
    ) { // 执行语句
      return backupVideo; // 返回结果
    } // 结束代码块
    var videos = document.querySelectorAll("video"); // 声明变量 videos
    if (!videos.length) return null; // 条件判断
    var best = null; // 声明变量 best
    var bestArea = 0; // 声明变量 bestArea
    for (var i = 0; i < videos.length; i += 1) { // 遍历循环
      var candidate = videos[i]; // 声明变量 candidate
      if (!isConnectedNode(candidate)) continue; // 条件判断
      var rect = candidate.getBoundingClientRect(); // 声明变量 rect
      var area = Math.max(0, rect.width) * Math.max(0, rect.height); // 声明变量 area
      if (!best || area > bestArea) { // 条件判断
        best = candidate; // 赋值 best
        bestArea = area; // 赋值 bestArea
      } // 结束代码块
    } // 结束代码块
    return best || videos[0]; // 返回结果
  } // 结束代码块

  function videoIdentity(video) { // 定义函数 videoIdentity
    if (!video) return ""; // 条件判断
    if (!video.__yspHostVideoId) { // 条件判断
      nextVideoId += 1; // 执行语句
      video.__yspHostVideoId = "v" + nextVideoId; // 赋值 video.__yspHostVideoId
    } // 结束代码块
    return video.__yspHostVideoId; // 返回结果
  } // 结束代码块

  function isBackupMedia(video) { // 定义函数 isBackupMedia
    return Boolean( // 返回结果
      window.__yspBackupActive && backupVideo && video === backupVideo // 执行语句
    ); // 执行语句
  } // 结束代码块

  function isStaleOfficialMedia(video) { // 定义函数 isStaleOfficialMedia
    return Boolean( // 返回结果
      window.__yspBackupActive && backupVideo && video !== backupVideo // 执行语句
    ); // 执行语句
  } // 结束代码块

  function videoDimensions(video) { // 定义函数 videoDimensions
    if (!video) return null; // 条件判断
    var width = Number(video.videoWidth || 0); // 声明变量 width
    var height = Number(video.videoHeight || 0); // 声明变量 height
    if (!isFinite(width) || !isFinite(height) || width <= 0 || height <= 0) { // 条件判断
      return null; // 返回结果
    } // 结束代码块
    return { // 返回结果
      width: Math.round(width), // 执行语句
      height: Math.round(height), // 执行语句
    }; // 结束代码块
  } // 结束代码块

  function reportVideoSize(video, force) { // 定义函数 reportVideoSize
    if (nativeOwnsStream || !video || isStaleOfficialMedia(video)) return null; // 条件判断
    var dimensions = videoDimensions(video); // 声明变量 dimensions
    if (!dimensions) return null; // 条件判断
    var width = dimensions.width; // 声明变量 width
    var height = dimensions.height; // 声明变量 height
    if ( // 条件判断
      !force && // 执行语句
      width === lastVideoWidth && // 执行语句
      height === lastVideoHeight // 执行语句
    ) { // 执行语句
      return dimensions; // 返回结果
    } // 结束代码块
    lastVideoWidth = width; // 赋值 lastVideoWidth
    lastVideoHeight = height; // 赋值 lastVideoHeight
    post({ // 调用 post
      type: "video_size", // 执行语句
      width: width, // 执行语句
      height: height, // 执行语句
      backup: isBackupMedia(video), // 执行语句
    }); // 结束代码块
    return dimensions; // 返回结果
  } // 结束代码块

  function startVideoHeartbeat() { // 定义函数 startVideoHeartbeat
    if (heartbeatTimer) return; // 条件判断
    heartbeatTimer = window.setInterval(function () { // 赋值 heartbeatTimer
      if (nativeOwnsStream) { // 条件判断
        silenceOfficialPlayback(); // 调用 silenceOfficialPlayback
        return; // 返回结果
      } // 结束代码块
      var video = findOfficialVideo(); // 声明变量 video
      if (!video || video.paused || Number(video.readyState || 0) < 2) { // 条件判断
        return; // 返回结果
      } // 结束代码块
      var dimensions = videoDimensions(video); // 声明变量 dimensions
      var currentTime = Number(video.currentTime || 0); // 声明变量 currentTime
      if (!dimensions || !isFinite(currentTime)) { // 条件判断
        return; // 返回结果
      } // 结束代码块
      if (currentTime < lastHeartbeatTime - 1) { // 条件判断
        lastHeartbeatTime = -1; // 赋值 lastHeartbeatTime
      } // 结束代码块
      if (currentTime <= lastHeartbeatTime + 0.04) { // 条件判断
        return; // 返回结果
      } // 结束代码块
      lastHeartbeatTime = currentTime; // 赋值 lastHeartbeatTime
      post({ // 调用 post
        type: "video_progress", // 执行语句
        currentTime: currentTime, // 执行语句
        width: dimensions.width, // 执行语句
        height: dimensions.height, // 执行语句
        backup: isBackupMedia(video), // 执行语句
      }); // 结束代码块
    }, 2000); // 执行语句
  } // 结束代码块

  function focusOfficialVideo(force) { // 定义函数 focusOfficialVideo
    if (nativeOwnsStream) return false; // 条件判断
    var video = findOfficialVideo(); // 声明变量 video
    if (!video) return false; // 条件判断
    if (!force && video === focusedVideo && isConnectedNode(video)) return true; // 条件判断
    focusedVideo = video; // 赋值 focusedVideo
    var node = video; // 声明变量 node

    while (node && node !== document.body && node.parentElement) { // 条件循环
      var parent = node.parentElement; // 声明变量 parent
      var children = parent.children; // 声明变量 children
      for (var i = 0; i < children.length; i += 1) { // 遍历循环
        var child = children[i]; // 声明变量 child
        if (child === node) continue; // 条件判断
        if (/^(SCRIPT|STYLE|LINK|NOSCRIPT)$/.test(child.tagName)) continue; // 条件判断
        child.style.setProperty("display", "none", "important"); // 执行语句
      } // 结束代码块

      node.style.setProperty("position", "fixed", "important"); // 执行语句
      pinToViewport(node); // 调用 pinToViewport
      node.style.setProperty("transform", "none", "important"); // 执行语句
      node.style.setProperty("overflow", "hidden", "important"); // 执行语句
      node.style.setProperty("background", "#000", "important"); // 执行语句
      node.style.setProperty("z-index", "2147483647", "important"); // 执行语句
      node = parent; // 赋值 node
    } // 结束代码块

    document.documentElement.style.setProperty("background", "#000", "important"); // 执行语句
    document.body.style.setProperty("margin", "0", "important"); // 执行语句
    document.body.style.setProperty("overflow", "hidden", "important"); // 执行语句
    document.body.style.setProperty("background", "#000", "important"); // 执行语句
    video.style.setProperty("width", "100vw", "important"); // 执行语句
    video.style.setProperty("height", "100vh", "important"); // 执行语句
    video.style.setProperty("object-fit", "contain", "important"); // 执行语句
    video.style.setProperty("background", "#000", "important"); // 执行语句
    video.controls = false; // 赋值 video.controls
    if (isFengshowsPage() || isGdtvPage()) {
      applyPreferredAudio(video);
    }
    reportVideoSize(video); // 调用 reportVideoSize
    return true; // 返回结果
  } // 结束代码块

  window.__yspFocusOfficialVideo = function () { // 赋值 window.__yspFocusOffi...
    return focusOfficialVideo(true); // 返回结果
  }; // 结束代码块

  function handlePlayerResponse(data) { // 定义函数 handlePlayerResponse
    if (!data || typeof data !== "object") return; // 条件判断
    var body = data.data && typeof data.data === "object" ? data.data : data; // 声明变量 body
    var playurl = body && body.playurl; // 声明变量 playurl
    if (typeof playurl !== "string" || !playurl) return; // 条件判断
    var livePid = // 声明变量 livePid
      body.livepid == null ? "" : String(body.livepid); // 执行语句
    emitLiveInfo({
      playurl: playurl,
      defn: body.defn || null,
      livepid: livePid || null,
      encrypt: body.encrypt == null ? null : body.encrypt,
      formats: simplifyFormats(body.formats),
      backupurls: backupUrlsFrom(body),
    });
  } // 结束代码块

  function backupUrlsFrom(body) { // 定义函数 backupUrlsFrom
    var list = body && body.backurl_list; // 声明变量 list
    if (!Array.isArray(list)) return []; // 条件判断
    var result = []; // 声明变量 result
    for (var index = 0; index < list.length; index += 1) { // 遍历循环
      var item = list[index]; // 声明变量 item
      var candidate = // 声明变量 candidate
        typeof item === "string" // 执行语句
          ? item // 执行语句
          : item && typeof item.url === "string" // 执行语句
            ? item.url // 执行语句
            : ""; // 执行语句
      if (!candidate) continue; // 条件判断
      try { // 异常捕获块
        var parsed = new URL(candidate, location.href); // 声明变量 parsed
        if ( // 条件判断
          parsed.protocol !== "https:" || // 执行语句
          !endsWithText(parsed.pathname.toLowerCase(), ".m3u8") // 执行语句
        ) { // 执行语句
          continue; // 跳过本轮继续循环
        } // 结束代码块
        if (result.indexOf(parsed.href) < 0) result.push(parsed.href); // 条件判断
      } catch (_) {} // 捕获并处理异常
      if (result.length >= 4) break; // 条件判断
    } // 结束代码块
    return result; // 返回结果
  } // 结束代码块

  function parseMaybeJson(text) { // 定义函数 parseMaybeJson
    if (typeof text !== "string") return null; // 条件判断
    try { // 异常捕获块
      return JSON.parse(text); // 返回结果
    } catch (_) { // 捕获并处理异常
      return null; // 返回结果
    } // 结束代码块
  } // 结束代码块

  function isLiveInfoUrl(url) { // 定义函数 isLiveInfoUrl
    try { // 异常捕获块
      var parsed = new URL(String(url), location.href); // 声明变量 parsed
      return /\/v1\/player\/get_live_info\/?$/.test(parsed.pathname); // 返回结果
    } catch (_) { // 捕获并处理异常
      return String(url || "").indexOf("/v1/player/get_live_info") >= 0; // 返回结果
    } // 结束代码块
  } // 结束代码块

  var originalOpen = XMLHttpRequest.prototype.open; // 声明变量 originalOpen
  XMLHttpRequest.prototype.open = function (method, url) { // 赋值 XMLHttpRequest.protot...
    this.__yspRequestUrl = String(url || ""); // 赋值 this.__yspRequestUrl
    return originalOpen.apply(this, arguments); // 返回结果
  }; // 结束代码块

  var originalSend = XMLHttpRequest.prototype.send; // 声明变量 originalSend
  XMLHttpRequest.prototype.send = function () { // 赋值 XMLHttpRequest.protot...
    var xhr = this; // 声明变量 xhr
    var reqUrl = String(xhr.__yspRequestUrl || "");
    if (isLiveInfoUrl(reqUrl)) { // 条件判断
      xhr.addEventListener("load", function () { // 执行语句
        try { // 异常捕获块
          if (typeof xhr.responseText !== "string") return; // 条件判断
          var data = parseMaybeJson(xhr.responseText); // 声明变量 data
          if (data) handlePlayerResponse(data); // 条件判断
        } catch (_) {} // 捕获并处理异常
      }); // 结束代码块
    } else if (isGdtvChannelDetailUrl(reqUrl)) {
      xhr.addEventListener("load", function () {
        try {
          if (typeof xhr.responseText !== "string") return;
          var data = parseMaybeJson(xhr.responseText);
          if (data) handleGdtvChannelResponse(data, reqUrl);
        } catch (_) {}
      });
    } else if (isFengshowsAuthUrl(reqUrl)) {
      xhr.addEventListener("load", function () {
        try {
          if (typeof xhr.responseText !== "string") return;
          var data = parseMaybeJson(xhr.responseText);
          if (data) handleFengshowsAuthResponse(data);
        } catch (_) {}
      });
    } else if (isFengshowsMediaUrl(reqUrl)) {
      xhr.addEventListener("readystatechange", function () {
        try {
          if (xhr.readyState >= 2 && xhr.status) {
            handleFengshowsMediaResult(reqUrl, xhr.status);
          }
        } catch (_) {}
      });
    } else if (isGdtvPage() && isHttpsM3u8(reqUrl)) {
      xhr.addEventListener("load", function () {
        try {
          if (!captured && xhr.status >= 200 && xhr.status < 300) {
            emitLiveInfo({
              playurl: new URL(reqUrl, location.href).href,
              defn: "hd",
              livepid: requestedPid || requestedPidFromLocation(),
              encrypt: 0,
              formats: [{ id: 1, fn: "hd", fnname: "高清", defnname: "高清", defnrate: "", encrypt: 0 }],
              backupurls: [],
            });
          }
        } catch (_) {}
      });
    }
    return originalSend.apply(this, arguments); // 返回结果
  }; // 结束代码块

  if (typeof window.fetch === "function") { // 条件判断
    var originalFetch = window.fetch; // 声明变量 originalFetch
    window.fetch = function (input, init) { // 赋值 window.fetch
      var url = // 声明变量 url
        typeof input === "string" // 执行语句
          ? input // 执行语句
          : input && input.url // 执行语句
            ? input.url // 执行语句
            : ""; // 执行语句
      var promise = originalFetch.apply(this, arguments); // 声明变量 promise
      var wantLiveInfo = isLiveInfoUrl(url);
      var wantGdtv = isGdtvChannelDetailUrl(url);
      var wantFsAuth = isFengshowsAuthUrl(url);
      var wantFsMedia = isFengshowsMediaUrl(url);
      var wantGdtvM3u8 = isGdtvPage() && isHttpsM3u8(url);
      if (!wantLiveInfo && !wantGdtv && !wantFsAuth && !wantFsMedia && !wantGdtvM3u8) {
        return promise; // 条件判断
      }

      return promise.then(function (response) { // 返回结果
        try { // 异常捕获块
          if (wantFsMedia) {
            handleFengshowsMediaResult(url, Number(response && response.status || 0));
          } else if (wantGdtvM3u8) {
            if (!captured && response && response.ok) {
              emitLiveInfo({
                playurl: new URL(url, location.href).href,
                defn: "hd",
                livepid: requestedPid || requestedPidFromLocation(),
                encrypt: 0,
                formats: [{ id: 1, fn: "hd", fnname: "高清", defnname: "高清", defnrate: "", encrypt: 0 }],
                backupurls: [],
              });
            }
          } else {
            response // 执行语句
              .clone() // 执行语句
              .json() // 执行语句
              .then(function (data) { // 执行语句
                if (wantLiveInfo) handlePlayerResponse(data);
                else if (wantGdtv) handleGdtvChannelResponse(data, url);
                else if (wantFsAuth) handleFengshowsAuthResponse(data);
              }) // 结束代码块
              .catch(function () {}); // 执行语句
          }
        } catch (_) {} // 捕获并处理异常
        return response; // 返回结果
      }); // 结束代码块
    }; // 结束代码块
  } // 结束代码块

  function nudgePlayback() { // 定义函数 nudgePlayback
    if (nativeOwnsStream) { // 条件判断
      silenceOfficialPlayback(); // 调用 silenceOfficialPlayback
      return; // 返回结果
    } // 结束代码块
    if (captured) { // 条件判断
      stopNudge(); // 调用 stopNudge
      return; // 返回结果
    } // 结束代码块
    nudgeAttempts += 1; // 执行语句
    if (nudgeAttempts > 8) { // 条件判断
      stopNudge(); // 调用 stopNudge
      return; // 返回结果
    } // 结束代码块
    focusOfficialVideo(false); // 调用 focusOfficialVideo
    var video = findOfficialVideo(); // 声明变量 video
    if (!video) return; // 条件判断
    try { // 异常捕获块
      applyPreferredAudio(video);
      if (video.paused) { // 条件判断
        var result = video.play(); // 声明变量 result
        if (result && typeof result.catch === "function") result.catch(function () {}); // 条件判断
      } // 结束代码块
    } catch (_) {} // 捕获并处理异常
  } // 结束代码块

  function stopNudge() { // 定义函数 stopNudge
    if (nudgeTimer) { // 条件判断
      clearInterval(nudgeTimer); // 调用 clearInterval
      nudgeTimer = null; // 赋值 nudgeTimer
    } // 结束代码块
  } // 结束代码块

  function startNudge() { // 定义函数 startNudge
    stopNudge(); // 调用 stopNudge
    nudgeAttempts = 0; // 赋值 nudgeAttempts
    nudgeTimer = window.setInterval(nudgePlayback, 2000); // 赋值 nudgeTimer
    window.setTimeout(nudgePlayback, 600); // 执行语句
  } // 结束代码块

  startNudge(); // 调用 startNudge
  startVideoHeartbeat(); // 调用 startVideoHeartbeat
  syncNativeMode(); // 调用 syncNativeMode

  document.addEventListener( // 执行语句
    "loadedmetadata", // 执行语句
    function (event) { // 调用 function
      var target = event && event.target; // 声明变量 target
      if (target && String(target.tagName || "").toUpperCase() === "VIDEO") { // 条件判断
        if (isStaleOfficialMedia(target)) return; // 条件判断
        reportVideoSize(target); // 调用 reportVideoSize
      } // 结束代码块
    }, // 结束代码块
    true // 执行语句
  ); // 执行语句

  window.addEventListener("resize", function () { // 执行语句
    reportVideoSize(findOfficialVideo()); // 调用 reportVideoSize
  }); // 结束代码块

  document.addEventListener( // 执行语句
    "DOMContentLoaded", // 执行语句
    function () { // 调用 function
      if (!requestedPid) requestedPid = requestedPidFromLocation(); // 条件判断
      syncNativeMode(); // 调用 syncNativeMode
    } // 结束代码块
  ); // 执行语句

  function silenceOfficialPlayback() { // 定义函数 silenceOfficialPlayback
    try { // 异常捕获块
      forEachMedia(function (video) { // 调用 forEachMedia
        video.muted = true; // 赋值 video.muted
        if (!video.paused) video.pause(); // 条件判断
      }); // 结束代码块
    } catch (_) {} // 捕获并处理异常
  } // 结束代码块

  function stopBackupPlayback() { // 定义函数 stopBackupPlayback
    if (backupHls) { // 条件判断
      try { // 异常捕获块
        backupHls.destroy(); // 执行语句
      } catch (_) {} // 捕获并处理异常
      backupHls = null; // 赋值 backupHls
    } // 结束代码块
    if (backupVideo) { // 条件判断
      try { // 异常捕获块
        backupVideo.pause(); // 执行语句
        backupVideo.removeAttribute("src"); // 执行语句
        backupVideo.load(); // 执行语句
        backupVideo.remove(); // 执行语句
      } catch (_) {} // 捕获并处理异常
      backupVideo = null; // 赋值 backupVideo
    } // 结束代码块
    window.__yspBackupActive = false; // 赋值 window.__yspBackupActive
    lastHeartbeatTime = -1; // 赋值 lastHeartbeatTime
    lastVideoWidth = 0; // 赋值 lastVideoWidth
    lastVideoHeight = 0; // 赋值 lastVideoHeight
    var app = document.getElementById("app"); // 声明变量 app
    if (app) { // 条件判断
      app.style.setProperty("display", "block", "important"); // 执行语句
      window.dispatchEvent(new Event("resize")); // 执行语句
    } // 结束代码块
  } // 结束代码块

  window.__yspStopBackupPlayer = function () { // 赋值 window.__yspStopBacku...
    stopBackupPlayback(); // 调用 stopBackupPlayback
    return true; // 返回结果
  }; // 结束代码块

  window.__yspPlayBackupUrl = function (raw) { // 赋值 window.__yspPlayBacku...
    if (nativeOwnsStream) return false; // 条件判断
    var source = String(raw || ""); // 声明变量 source
    try { // 异常捕获块
      var parsed = new URL(source, location.href); // 声明变量 parsed
      if ( // 条件判断
        parsed.protocol !== "https:" || // 执行语句
        !endsWithText(parsed.pathname.toLowerCase(), ".m3u8") // 执行语句
      ) { // 执行语句
        return false; // 返回结果
      } // 结束代码块
    } catch (_) { // 捕获并处理异常
      return false; // 返回结果
    } // 结束代码块

    stopBackupPlayback(); // 调用 stopBackupPlayback
    silenceOfficialPlayback(); // 调用 silenceOfficialPlayback
    forEachMedia(function (candidate) { // 调用 forEachMedia
      candidate.muted = true; // 赋值 candidate.muted
      candidate.pause(); // 执行语句
    }); // 结束代码块

    var video = document.createElement("video"); // 声明变量 video
    video.id = "yspBackupVideo"; // 赋值 video.id
    video.autoplay = true; // 赋值 video.autoplay
    video.playsInline = true; // 赋值 video.playsInline
    video.controls = false; // 赋值 video.controls
    video.muted = false; // 赋值 video.muted
    video.volume = 1; // 赋值 video.volume
    video.style.setProperty("position", "fixed", "important"); // 执行语句
    pinToViewport(video); // 调用 pinToViewport
    video.style.setProperty("background", "#000", "important"); // 执行语句
    video.style.setProperty("z-index", "2147483647", "important"); // 执行语句
    video.style.setProperty("object-fit", "contain", "important"); // 执行语句
    video.style.setProperty("display", "block", "important"); // 执行语句
    video.addEventListener("error", function () { // 执行语句
      var code = video.error ? Number(video.error.code || 0) : 0; // 声明变量 code
      post({ // 调用 post
        type: "playback_error", // 执行语句
        backup: true, // 执行语句
        message: "备用线路 video error " + code, // 执行语句
      }); // 结束代码块
    }); // 结束代码块
    document.body.appendChild(video); // 执行语句
    backupVideo = video; // 赋值 backupVideo
    window.__yspBackupActive = true; // 赋值 window.__yspBackupActive
    document.documentElement.style.setProperty("background", "#000", "important"); // 执行语句
    document.body.style.setProperty("margin", "0", "important"); // 执行语句
    document.body.style.setProperty("overflow", "hidden", "important"); // 执行语句
    document.body.style.setProperty("background", "#000", "important"); // 执行语句

    if (window.Hls && window.Hls.isSupported()) { // 条件判断
      var hls = new window.Hls({ // 声明变量 hls
        enableWorker: true, // 执行语句
        lowLatencyMode: false, // 执行语句
        liveSyncDurationCount: 3, // 执行语句
        maxBufferLength: 30, // 执行语句
        backBufferLength: 30, // 执行语句
      }); // 结束代码块
      backupHls = hls; // 赋值 backupHls
      hls.on(window.Hls.Events.ERROR, function (_, data) { // 执行语句
        if (!data || !data.fatal) return; // 条件判断
        post({ // 调用 post
          type: "playback_error", // 执行语句
          backup: true, // 执行语句
          message: "备用线路 HLS " + String(data.details || data.type || "错误"), // 执行语句
        }); // 结束代码块
      }); // 结束代码块
      hls.on(window.Hls.Events.MANIFEST_PARSED, function () { // 执行语句
        try { // 异常捕获块
          var playResult = video.play(); // 声明变量 playResult
          if (playResult && typeof playResult.catch === "function") { // 条件判断
            playResult.catch(function () {}); // 执行语句
          } // 结束代码块
        } catch (_) {} // 捕获并处理异常
      }); // 结束代码块
      hls.attachMedia(video); // 执行语句
      hls.loadSource(source); // 执行语句
    } else { // 否则分支
      video.src = source; // 赋值 video.src
      try { // 异常捕获块
        var playResult = video.play(); // 声明变量 playResult
        if (playResult && typeof playResult.catch === "function") { // 条件判断
          playResult.catch(function () {}); // 执行语句
        } // 结束代码块
      } catch (_) {} // 捕获并处理异常
    } // 结束代码块
    return true; // 返回结果
  }; // 结束代码块

  window.__yspPauseOfficialVideo = function () { // 赋值 window.__yspPauseOffi...
    silenceOfficialPlayback(); // 调用 silenceOfficialPlayback
    return true; // 返回结果
  }; // 结束代码块

  window.__yspResumeOfficialVideo = function () { // 赋值 window.__yspResumeOff...
    if (nativeOwnsStream) return false; // 条件判断
    var video = findOfficialVideo(); // 声明变量 video
    if (!video) return false; // 条件判断
    try { // 异常捕获块
      forEachMedia(function (candidate) { // 调用 forEachMedia
        if (candidate !== video) { // 条件判断
          candidate.muted = true; // 赋值 candidate.muted
          candidate.volume = 0; // 赋值 candidate.volume
        } // 结束代码块
      }); // 结束代码块
      applyPreferredAudio(video);
      if (video.paused) { // 条件判断
        var result = video.play(); // 声明变量 result
        if (result && typeof result.catch === "function") result.catch(function () {}); // 条件判断
      } // 结束代码块
    } catch (_) {} // 捕获并处理异常
    focusOfficialVideo(true); // 调用 focusOfficialVideo
    return true; // 返回结果
  }; // 结束代码块

  window.__yspUseOfficialPlayer = function () { // 赋值 window.__yspUseOffici...
    stopBackupPlayback(); // 调用 stopBackupPlayback
    nativeOwnsStream = false; // 赋值 nativeOwnsStream
    stopNudge(); // 调用 stopNudge
    var video = findOfficialVideo(); // 声明变量 video
    if (!video) return false; // 条件判断
    focusOfficialVideo(true); // 调用 focusOfficialVideo
    return window.__yspResumeOfficialVideo(); // 返回结果
  }; // 结束代码块

  window.__yspRecoverOfficialVideo = function () { // 赋值 window.__yspRecoverOf...
    nativeOwnsStream = false; // 赋值 nativeOwnsStream
    var video = findOfficialVideo(); // 声明变量 video
    if (!video) return false; // 条件判断
    try { // 异常捕获块
      var ranges = video.seekable; // 声明变量 ranges
      if (ranges && ranges.length) { // 条件判断
        var end = Number(ranges.end(ranges.length - 1)); // 声明变量 end
        var current = Number(video.currentTime || 0); // 声明变量 current
        if (isFinite(end) && end > 0 && end - current > 2) { // 条件判断
          video.currentTime = Math.max(0, end - 0.35); // 赋值 video.currentTime
        } // 结束代码块
      } // 结束代码块
      applyPreferredAudio(video);
      if (video.paused) { // 条件判断
        var result = video.play(); // 声明变量 result
        if (result && typeof result.catch === "function") result.catch(function () {}); // 条件判断
      } // 结束代码块
    } catch (_) {} // 捕获并处理异常
    focusOfficialVideo(true); // 调用 focusOfficialVideo
    return true; // 返回结果
  }; // 结束代码块

  window.__yspGetOfficialState = function () { // 赋值 window.__yspGetOffici...
    var video = findOfficialVideo(); // 声明变量 video
    if (!video) return ""; // 条件判断
    var mediaError = video.error // 声明变量 mediaError
      ? { // 执行语句
          code: Number(video.error.code || 0), // 执行语句
          message: String(video.error.message || ""), // 执行语句
        } // 结束代码块
      : null; // 执行语句
    return JSON.stringify({ // 返回结果
      videoId: videoIdentity(video), // 执行语句
      paused: Boolean(video.paused), // 执行语句
      readyState: Number(video.readyState || 0), // 执行语句
      networkState: Number(video.networkState || 0), // 执行语句
      currentTime: Number(video.currentTime || 0), // 执行语句
      videoWidth: Number(video.videoWidth || 0), // 执行语句
      videoHeight: Number(video.videoHeight || 0), // 执行语句
      error: mediaError, // 执行语句
    }); // 结束代码块
  }; // 结束代码块

  document.addEventListener( // 执行语句
    "play", // 执行语句
    function (event) { // 调用 function
      if (!nativeOwnsStream) return; // 条件判断
      var target = event.target; // 声明变量 target
      if (!target || !/^(VIDEO|AUDIO)$/.test(target.tagName)) return; // 条件判断
      try { // 异常捕获块
        target.muted = true; // 赋值 target.muted
        target.pause(); // 执行语句
      } catch (_) {} // 捕获并处理异常
    }, // 结束代码块
    true // 执行语句
  ); // 执行语句

  document.addEventListener( // 执行语句
    "playing", // 执行语句
    function (event) { // 调用 function
      if (nativeOwnsStream) return; // 条件判断
      var target = event.target; // 声明变量 target
      if (!target || !/^(VIDEO|AUDIO)$/.test(target.tagName)) return; // 条件判断
      if (window.__yspBackupActive && target !== backupVideo) { // 条件判断
        try { // 异常捕获块
          target.muted = true; // 赋值 target.muted
          target.pause(); // 执行语句
        } catch (_) {} // 捕获并处理异常
        return; // 返回结果
      } // 结束代码块
      stopNudge(); // 调用 stopNudge
      if (target.tagName === "VIDEO") applyPreferredAudio(target);
      focusOfficialVideo(false); // 调用 focusOfficialVideo
      var dimensions = reportVideoSize(target, true); // 声明变量 dimensions
      post({ // 调用 post
        type: "playing", // 执行语句
        width: dimensions ? dimensions.width : 0, // 执行语句
        height: dimensions ? dimensions.height : 0, // 执行语句
        backup: isBackupMedia(target), // 执行语句
      }); // 结束代码块
    }, // 结束代码块
    true // 执行语句
  ); // 执行语句

  document.addEventListener( // 执行语句
    "waiting", // 执行语句
    function (event) { // 调用 function
      if (nativeOwnsStream) return; // 条件判断
      var target = event.target; // 声明变量 target
      if (!target || target.tagName !== "VIDEO") return; // 条件判断
      if (window.__yspBackupActive && target !== backupVideo) { // 条件判断
        try { // 异常捕获块
          target.muted = true; // 赋值 target.muted
          target.pause(); // 执行语句
        } catch (_) {} // 捕获并处理异常
        return; // 返回结果
      } // 结束代码块
      var dimensions = videoDimensions(target); // 声明变量 dimensions
      post({ // 调用 post
        type: "buffering", // 执行语句
        width: dimensions ? dimensions.width : 0, // 执行语句
        height: dimensions ? dimensions.height : 0, // 执行语句
        backup: isBackupMedia(target), // 执行语句
      }); // 结束代码块
    }, // 结束代码块
    true // 执行语句
  ); // 执行语句

  document.addEventListener( // 执行语句
    "error", // 执行语句
    function (event) { // 调用 function
      if (nativeOwnsStream) return; // 条件判断
      var target = event && event.target; // 声明变量 target
      if (!target || target.tagName !== "VIDEO") return; // 条件判断
      if (window.__yspBackupActive && target !== backupVideo) return; // 条件判断
      var code = target.error ? target.error.code : 0; // 声明变量 code
      post({ // 调用 post
        type: "playback_error", // 执行语句
        backup: isBackupMedia(target), // 执行语句
        message: "video error " + String(code), // 执行语句
      }); // 结束代码块
    }, // 结束代码块
    true // 执行语句
  ); // 执行语句

  window.__yspSetNativeMode = function (enabled) { // 赋值 window.__yspSetNative...
    nativeOwnsStream = Boolean(enabled); // 赋值 nativeOwnsStream
    if (nativeOwnsStream) { // 条件判断
      stopBackupPlayback(); // 调用 stopBackupPlayback
      silenceOfficialPlayback(); // 调用 silenceOfficialPlayback
    } // 结束代码块
  }; // 结束代码块

  function prepareChannelSwitch(pid) { // 定义函数 prepareChannelSwitch
    requestedPid = String(pid || ""); // 赋值 requestedPid
    captured = false; // 赋值 captured
    geoBlockedReported = false; // 切台重置地区限制上报标记
    lastUrl = ""; // 赋值 lastUrl
    lastPid = ""; // 赋值 lastPid
    lastDefn = ""; // 赋值 lastDefn
    lastHeartbeatTime = -1; // 赋值 lastHeartbeatTime
    focusedVideo = null; // 赋值 focusedVideo
    stopBackupPlayback(); // 调用 stopBackupPlayback
    silenceOfficialPlayback(); // 调用 silenceOfficialPlayback
    startNudge(); // 调用 startNudge
  } // 结束代码块

  function findTvComponent() { // 定义函数 findTvComponent
    var app = // 声明变量 app
      document.getElementById("app") || // 执行语句
      document.querySelector("#app") || // 执行语句
      document.body; // 执行语句
    var root = app && app.__vue__; // 声明变量 root
    if (!root) return null; // 条件判断
    var stack = [root]; // 声明变量 stack
    var visited = []; // 声明变量 visited
    while (stack.length) { // 条件循环
      var vm = stack.pop(); // 声明变量 vm
      if (!vm || visited.indexOf(vm) >= 0) continue; // 条件判断
      visited.push(vm); // 执行语句
      if (typeof vm.changeTV === "function") return vm; // 条件判断
      if (vm.$children && vm.$children.length) { // 条件判断
        for (var i = 0; i < vm.$children.length; i += 1) { // 遍历循环
          stack.push(vm.$children[i]); // 执行语句
        } // 结束代码块
      } // 结束代码块
    } // 结束代码块
    return null; // 返回结果
  } // 结束代码块

  function findTvChannel(vm, pid) { // 定义函数 findTvChannel
    var groups = [vm.tabA, vm.tabB]; // 声明变量 groups
    for (var i = 0; i < groups.length; i += 1) { // 遍历循环
      var group = groups[i]; // 声明变量 group
      if (!Array.isArray(group)) continue; // 条件判断
      for (var j = 0; j < group.length; j += 1) { // 遍历循环
        if (group[j] && String(group[j].pid) === pid) return group[j]; // 条件判断
      } // 结束代码块
    } // 结束代码块
    return null; // 返回结果
  } // 结束代码块

  function eachVueComponent(visitor) { // 定义函数 eachVueComponent
    var app = // 声明变量 app
      document.getElementById("app") || // 执行语句
      document.querySelector("#app") || // 执行语句
      document.body; // 执行语句
    var root = app && app.__vue__; // 声明变量 root
    if (!root) return null; // 条件判断
    var stack = [root]; // 声明变量 stack
    var visited = []; // 声明变量 visited
    while (stack.length) { // 条件循环
      var vm = stack.pop(); // 声明变量 vm
      if (!vm || visited.indexOf(vm) >= 0) continue; // 条件判断
      visited.push(vm); // 执行语句
      if (visitor(vm)) return vm; // 条件判断
      if (vm.$children && vm.$children.length) { // 条件判断
        for (var i = 0; i < vm.$children.length; i += 1) { // 遍历循环
          stack.push(vm.$children[i]); // 执行语句
        } // 结束代码块
      } // 结束代码块
    } // 结束代码块
    return null; // 返回结果
  } // 结束代码块

  function findLiveQualityPlayer(pid) { // 定义函数 findLiveQualityPlayer
    return eachVueComponent(function (vm) { // 返回结果
      var config = vm && vm.videoConfig; // 声明变量 config
      if (!config || typeof vm.getLiveUrlsByVid !== "function") return false; // 条件判断
      return !pid || String(config.pid) === pid; // 返回结果
    }); // 结束代码块
  } // 结束代码块

  /**
   * Ask the official player to fetch a specific stream definition. The host
   * calls this to select the highest available quality and to step down when
   * native playback fails.
   */
  window.__yspApplyLiveQuality = function (definition) { // 赋值 window.__yspApplyLive...
    var target = String(definition || ""); // 声明变量 target
    if (!target) return false; // 条件判断
    stopBackupPlayback(); // 调用 stopBackupPlayback
    var pid = requestedPid || requestedPidFromLocation(); // 声明变量 pid
    var vm = findLiveQualityPlayer(pid); // 声明变量 vm
    if (!vm) return false; // 条件判断
    // A lower rung may resolve to the same URL as the initial stream. Clear（中文说明：解析、地址）
    // deduplication here so the host still receives that stream and can play it.（中文说明：接收）
    captured = true; // 赋值 captured
    lastUrl = ""; // 赋值 lastUrl
    lastPid = ""; // 赋值 lastPid
    lastDefn = ""; // 赋值 lastDefn
    stopNudge(); // 调用 stopNudge
    try { // 异常捕获块
      var result = vm.getLiveUrlsByVid( // 声明变量 result
        String(vm.videoConfig.pid), // 调用 String
        vm.videoConfig.vid, // 执行语句
        target, // 执行语句
        0 // 执行语句
      ); // 执行语句
      if (result && typeof result.catch === "function") { // 条件判断
        result.catch(function () {}); // 执行语句
      } // 结束代码块
      return true; // 返回结果
    } catch (_) { // 捕获并处理异常
      try { // 异常捕获块
        if (typeof vm.onChangeQuality === "function") { // 条件判断
          vm.onChangeQuality({ fn: target }); // 执行语句
          return true; // 返回结果
        } // 结束代码块
      } catch (_) {} // 捕获并处理异常
      return false; // 返回结果
    } // 结束代码块
  }; // 结束代码块

  window.__yspSwitchOfficialChannel = function (pid) { // 赋值 window.__yspSwitchOff...
    var targetPid = String(pid || ""); // 声明变量 targetPid
    if (!targetPid) return false; // 条件判断
    var vm = findTvComponent(); // 声明变量 vm
    if (!vm) return false; // 条件判断
    var channel = findTvChannel(vm, targetPid); // 声明变量 channel
    if (!channel) return false; // 条件判断
    if (vm.tvIndex && String(vm.tvIndex.pid) === targetPid) { // 条件判断
      requestedPid = targetPid; // 赋值 requestedPid
      return true; // 返回结果
    } // 结束代码块
    try { // 异常捕获块
      prepareChannelSwitch(targetPid); // 调用 prepareChannelSwitch
      vm.changeTV(channel); // 执行语句
      return true; // 返回结果
    } catch (_) { // 捕获并处理异常
      return false; // 返回结果
    } // 结束代码块
  }; // 结束代码块

  function __yspSanitizeMessage(text) { // 定义函数 __yspSanitizeMessage
    return String(text == null ? "" : text).replace(/https?:\/\/[^\s"'<>]+/gi, "[url]"); // 返回结果
  } // 结束代码块

  window.addEventListener("error", function (event) { // 执行语句
    if (captured) return; // 条件判断
    var message = String((event && event.message) || "page error"); // 声明变量 message
    if (/AbortError/.test(message) && /play\(\) request was interrupted/.test(message)) { // 条件判断
      return; // 返回结果
    } // 结束代码块
    post({ // 调用 post
      type: "error", // 执行语句
      code: "page_error", // 执行语句
      message: __yspSanitizeMessage(message).slice(0, 300), // 执行语句
    }); // 结束代码块
  }); // 结束代码块

  window.addEventListener("unhandledrejection", function (event) { // 执行语句
    if (captured) return; // 条件判断
    var message = String((event && event.reason) || "unhandled rejection"); // 声明变量 message
    if (/AbortError/.test(message) && /play\(\) request was interrupted/.test(message)) { // 条件判断
      return; // 返回结果
    } // 结束代码块
    post({ // 调用 post
      type: "error", // 执行语句
      code: "unhandled_rejection", // 执行语句
      message: __yspSanitizeMessage(message).slice(0, 300), // 执行语句
    }); // 结束代码块
  }); // 结束代码块

  function announceReady() { // 定义函数 announceReady
    post({ type: "bridge_ready", url: location.href }); // 调用 post
  } // 结束代码块

  if (document.readyState === "loading") { // 条件判断
    document.addEventListener("DOMContentLoaded", announceReady, { once: true }); // 执行语句
  } else { // 否则分支
    announceReady(); // 调用 announceReady
  } // 结束代码块

  // 宿主窗口内的快捷键：Esc 在官方全屏时回到窗口，在窗口模式结束本次
  // 直播；Ctrl+Q 直接退出。事件只回传控制意图，不携带页面内容。
  window.addEventListener(
    "keydown",
    function (event) {
      if (!event || event.defaultPrevented) return;
      if (event.key === "Escape" || event.key === "Esc") {
        event.preventDefault();
        post({ type: "host_escape" });
      } else if (
        (event.ctrlKey || event.metaKey) &&
        String(event.key || "").toLowerCase() === "q"
      ) {
        event.preventDefault();
        post({ type: "host_exit" });
      }
    },
    true
  );
})(); // 执行语句

