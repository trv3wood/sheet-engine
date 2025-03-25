#!/bin/bash

# 构建项目
cargo build || exit 1

# 创建目标目录
mkdir -p lib

# 复制调试版动态库和静态库
find target/debug -type f \( -name "*.dll" -o -name "*.so" -o -name "*.dylib" -o -name "*.a" \) -a ! -name "librust*" -exec cp -f {} lib \;

# 复制发布版动态库和静态库
find target/release -type f \( -name "*.dll" -o -name "*.so" -o -name "*.dylib" -o -name "*.a" \) -a ! -name "librust*" -exec cp -f {} lib \;

echo "代码行数统计："
find . -type d -name "target" -prune -o -type f \( -name "*.cpp" -o -name "*.h" -o -name "*.rs" -o -name "*.lalrpop" \) -exec cat {} + | wc -l
