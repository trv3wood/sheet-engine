param (
    [switch]$BuildRelease = $false
)

# 启用严格错误处理（可选）
$ErrorActionPreference = 'Stop'

# 构建调试版
cargo build
if ($LASTEXITCODE -ne 0) {
    throw "Debug build failed with exit code $LASTEXITCODE"
}

# 如果需要构建发布版
if ($BuildRelease) {
    cargo build --release
    if ($LASTEXITCODE -ne 0) {
        throw "Release build failed with exit code $LASTEXITCODE"
    }
}

# 创建目录（递归创建，若存在则忽略）
New-Item -ItemType Directory -Force -Path "lib/debug", "lib/release"

# 复制调试版动态库和静态库
Get-ChildItem -Path "target/debug" -Recurse -File -Include "*.dll", "*.dll.lib", "*.so", "*.dylib" |
    Where-Object { $_.Name -notlike "*rust*" } |
    ForEach-Object { Copy-Item -Path $_.FullName -Destination "lib/debug" -Force }

# 如果需要复制发布版动态库和静态库
if ($BuildRelease) {
    Get-ChildItem -Path "target/release" -Recurse -File -Include "*.dll", "*.dll.lib", "*.so", "*.dylib" |
        Where-Object { $_.Name -notlike "*rust*" } |
        ForEach-Object { Copy-Item -Path $_.FullName -Destination "lib/release" -Force }
}
