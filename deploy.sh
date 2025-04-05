#!/bin/bash

# 解析命令行参数
BUILD_RELEASE=false
while [[ $# -gt 0 ]]; do
    case "$1" in
        --release)
            BUILD_RELEASE=true
            shift
            ;;
        *)
            echo "Unknown option: $1"
            exit 1
            ;;
    esac
done

# 构建调试版
cargo build || exit 1

# 如果需要构建发布版
if $BUILD_RELEASE; then
    cargo build --release || exit 1
fi

# 创建目标目录
mkdir -p lib/debug
mkdir -p lib/release

# 复制调试版动态库和静态库
find target/debug -type f \( -name "*.dll" -o -name "*.dll.lib" -o -name "*.so" -o -name "*.dylib" \) -a ! -name "*rust*" -exec cp -f {} lib/debug \;

# 如果需要复制发布版动态库和静态库
if $BUILD_RELEASE; then
    find target/release -type f \( -name "*.dll" -o -name "*.dll.lib" -o -name "*.so" -o -name "*.dylib" \) -a ! -name "*rust*" -exec cp -f {} lib/release \;
fi

echo "代码行数统计："
find . -type d -name "target" -prune -o -type f \( -name "*.cpp" -o -name "*.h" -o -name "*.rs" -o -name "*.lalrpop" \) -exec cat {} + | wc -l
