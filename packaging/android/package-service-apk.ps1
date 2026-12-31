param(
    [string]$InputApk = "target\release\apk\wallpaper-rs.apk",
    [string]$OutputApk = "target\release\apk\wallpaper-rs-android-video.apk" # 类型或参数特性
) # 结束代码块

$ErrorActionPreference = "Stop" # 设置严格/错误处理模式
$repoRoot = Resolve-Path (Join-Path $PSScriptRoot "..\..") # 变量赋值 $repoRoot
if (-not (Test-Path $InputApk)) { # 条件判断
    throw "找不到输入 APK：$InputApk（先运行 `cargo apk build --release --lib -p wallpaper-android` 构建）" # 抛出异常
} # 结束代码块
$sdk = if ($env:ANDROID_HOME) { $env:ANDROID_HOME } elseif ($env:ANDROID_SDK_ROOT) { $env:ANDROID_SDK_ROOT } else { "C:\Android\sdk" } # 变量赋值 $sdk
$buildTools = Join-Path $sdk "build-tools\34.0.0" # 变量赋值 $buildTools
$aapt = Join-Path $buildTools "aapt2.exe" # 变量赋值 $aapt
$aapt1 = Join-Path $buildTools "aapt.exe" # 变量赋值 $aapt1
$platform = Join-Path $sdk "platforms\android-34\android.jar" # 变量赋值 $platform
$workDir = Join-Path $repoRoot "work\android-package" # 变量赋值 $workDir
$asciiWork = "C:\Android\wallpaper-rs-build" # 变量赋值 $asciiWork
$javaDir = Join-Path $asciiWork "java" # 变量赋值 $javaDir
$resDir = Join-Path $asciiWork "res" # 变量赋值 $resDir
$manifest = Join-Path $asciiWork "AndroidManifest-service.xml" # 变量赋值 $manifest

Remove-Item $workDir -Recurse -Force -ErrorAction SilentlyContinue # 删除文件或目录
Remove-Item $asciiWork -Recurse -Force -ErrorAction SilentlyContinue # 删除文件或目录
New-Item -ItemType Directory -Force "$workDir\classes", "$workDir\compiled-res", "$workDir\apk", `
    (Split-Path $javaDir), $resDir | Out-Null # 执行脚本语句
Copy-Item (Join-Path $PSScriptRoot "java") $javaDir -Recurse -Force # 复制文件或目录
Copy-Item (Join-Path $PSScriptRoot "res\*") $resDir -Recurse -Force # 复制文件或目录
Copy-Item (Join-Path $repoRoot "assets\res\*") $resDir -Recurse -Force # 复制文件或目录

# 合并清单的版本号必须与 base APK 完全一致（系统按 versionCode 判断升级安装），
# 这里从 base APK 里解析后替换模板占位符。
$badging = (& $aapt1 dump badging $InputApk) -join "`n" # 变量赋值 $badging
$versionCode = [regex]::Match($badging, "versionCode='(\d+)'").Groups[1].Value # 变量赋值 $versionCode
$versionName = [regex]::Match($badging, "versionName='([^']+)'").Groups[1].Value # 变量赋值 $versionName
if (-not $versionCode -or -not $versionName) { # 条件判断
    throw "无法从 $InputApk 解析 versionCode / versionName" # 抛出异常
} # 结束代码块
$template = [System.IO.File]::ReadAllText(
    (Join-Path $PSScriptRoot "AndroidManifest-service.xml"),
    [System.Text.Encoding]::UTF8) # 类型或参数特性
$template = $template.Replace("__VERSION_CODE__", $versionCode).Replace("__VERSION_NAME__", $versionName) # 变量赋值 $template
[System.IO.File]::WriteAllText($manifest, $template, (New-Object System.Text.UTF8Encoding($true))) # 类型或参数特性
Write-Host "合并清单版本：versionCode=$versionCode versionName=$versionName" # 输出提示信息

& javac -encoding UTF-8 --release 8 -cp $platform -d "$workDir\classes" `
    (Get-ChildItem $javaDir -Recurse -Filter *.java).FullName # 执行脚本语句
if ($LASTEXITCODE -ne 0) { throw "javac failed" } # 条件判断

& "$buildTools\d8.bat" --release --lib $platform --min-api 24 --output "$workDir\classes" `
    (Get-ChildItem "$workDir\classes" -Recurse -Filter *.class).FullName # 执行脚本语句
if ($LASTEXITCODE -ne 0) { throw "d8 failed" } # 条件判断

& $aapt compile --dir $resDir -o "$workDir\resources.zip" # 执行脚本语句
if ($LASTEXITCODE -ne 0) { throw "aapt2 compile failed" } # 条件判断
& $aapt link -I $platform --manifest $manifest `
    -o "$workDir\compiled-res\service-res.apk" "$workDir\resources.zip" # 执行脚本语句
if ($LASTEXITCODE -ne 0) { throw "aapt2 link failed" } # 条件判断

$dexPath = Join-Path $workDir "classes\classes.dex" # 变量赋值 $dexPath
$merged = "$workDir\apk\merged.apk" # 变量赋值 $merged
$repackerClasses = "$workDir\repacker-classes" # 变量赋值 $repackerClasses
$javac = if ($env:JAVA_HOME) { Join-Path $env:JAVA_HOME "bin\javac.exe" } else { "javac" } # 变量赋值 $javac
$java = if ($env:JAVA_HOME) { Join-Path $env:JAVA_HOME "bin\java.exe" } else { "java" } # 变量赋值 $java

# Android 11+ requires resources.arsc to be STORED and 4-byte aligned. .NET's（中文说明）
# CompressionLevel.NoCompression still writes a DEFLATE stream, so use the JDK（中文说明：写入）
# repacker to produce a genuinely STORED resource table.（中文说明：表）
New-Item -ItemType Directory -Force "$repackerClasses" | Out-Null # 创建文件或目录
& $javac -encoding UTF-8 --release 8 -d $repackerClasses `
    (Join-Path $PSScriptRoot "ApkRepacker.java") # 执行脚本语句
if ($LASTEXITCODE -ne 0) { throw "apk repacker build failed" } # 条件判断
& $java -cp $repackerClasses ApkRepacker $InputApk `
    "$workDir\compiled-res\service-res.apk" $dexPath $merged # 执行脚本语句
if ($LASTEXITCODE -ne 0) { throw "apk repacker failed" } # 条件判断

& (Join-Path $buildTools "zipalign.exe") -f -p 4 $merged "$workDir\apk\aligned.apk" # 执行脚本语句
if ($LASTEXITCODE -ne 0) { throw "zipalign failed" } # 条件判断
$alignment = & (Join-Path $buildTools "zipalign.exe") -c -v -p 4 "$workDir\apk\aligned.apk" # 变量赋值 $alignment
if ($LASTEXITCODE -ne 0) { throw "zipalign verification failed" } # 条件判断
if ($alignment -match "resources\.arsc.*compressed") { # 条件判断
    throw "resources.arsc is compressed; Android 11+ will reject this APK" # 抛出异常
} # 结束代码块

# 签名密钥放在固定位置（work/ 下，不随每次构建的临时目录一起删除）：
# 每次重新生成密钥会导致「覆盖安装」失败（签名不一致）。
$keystore = Join-Path $repoRoot "work\android-debug.keystore" # 变量赋值 $keystore
if (-not (Test-Path $keystore)) { # 条件判断
    $keytool = if ($env:JAVA_HOME) { Join-Path $env:JAVA_HOME "bin\keytool.exe" } else { "keytool" } # 变量赋值 $keytool
    & $keytool -genkeypair -keystore $keystore -storepass android -keypass android `
        -alias androiddebugkey -keyalg RSA -keysize 2048 -validity 10000 `
        -dname "CN=Android Debug,O=Android,C=US" | Out-Null # 执行脚本语句
    if ($LASTEXITCODE -ne 0) { throw "keytool failed" } # 条件判断
} # 结束代码块

& (Join-Path $buildTools "apksigner.bat") sign --ks $keystore --ks-pass pass:android `
    --key-pass pass:android --out $OutputApk "$workDir\apk\aligned.apk" # 执行脚本语句
if ($LASTEXITCODE -ne 0) { throw "apksigner failed" } # 条件判断
& (Join-Path $buildTools "apksigner.bat") verify --verbose $OutputApk # 执行脚本语句
& (Join-Path $buildTools "aapt.exe") dump badging $OutputApk | Select-String -Pattern "native-code|sdkVersion|uses-permission" # 执行脚本语句
Write-Host "Packaged: $OutputApk" # 输出提示信息
