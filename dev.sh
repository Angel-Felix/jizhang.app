#!/bin/bash
# 记账 APP 开发环境启动脚本
# 用法：在 Git Bash 中运行 bash dev.sh

export RUSTUP_HOME="D:/rust-home"
export CARGO_HOME="D:/cargo-home"
export PATH="/d/cargo-home/bin:/d/mingw64/mingw64/bin:$PATH"

echo "========================================"
echo "  记账 APP - 开发环境"
echo "========================================"
echo "Rust: $(rustc --version)"
echo "Cargo: $(cargo --version)"
echo "Node: $(node --version)"
echo "========================================"
echo ""
echo "启动开发服务器..."
cd "$(dirname "$0")"
npm run tauri dev
