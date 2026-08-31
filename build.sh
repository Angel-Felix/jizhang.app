#!/bin/bash
# 记账 APP 生产构建脚本
# 用法：在 Git Bash 中运行 bash build.sh

export RUSTUP_HOME="D:/rust-home"
export CARGO_HOME="D:/cargo-home"
export PATH="/d/cargo-home/bin:/d/mingw64/mingw64/bin:$PATH"

echo "========================================"
echo "  记账 APP - 生产构建"
echo "========================================"

cd "$(dirname "$0")"
npm run tauri build
