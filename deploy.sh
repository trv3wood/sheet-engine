#!/bin/bash

# 构建项目
cargo build || exit 1
cargo build --release || exit 1

# 创建目标目录
mkdir -p lib/debug
mkdir -p lib/release

# 复制调试版动态库和静态库
find target/debug -type f \( -name "*.dll" -o -name "*.dll.lib" -o -name "*.so" -o -name "*.dylib" \) -a ! -name "*rust*" -exec cp -f {} lib/debug \;

# 复制发布版动态库和静态库
find target/release -type f \( -name "*.dll" -o -name "*.dll.lib" -o -name "*.so" -o -name "*.dylib" \) -a ! -name "*rust*" -exec cp -f {} lib/release \;

echo "代码行数统计："
find . -type d -name "target" -prune -o -type f \( -name "*.cpp" -o -name "*.h" -o -name "*.rs" -o -name "*.lalrpop" \) -exec cat {} + | wc -l
