# Rust Web服务器 Makefile

.PHONY: help build run dev test clean fmt check install

# 默认目标
help:
	@echo "可用命令:"
	@echo "  make build    - 编译项目"
	@echo "  make run      - 运行服务器"
	@echo "  make dev      - 开发模式（自动重载）"
	@echo "  make test     - 运行测试"
	@echo "  make clean    - 清理构建文件"
	@echo "  make fmt      - 格式化代码"
	@echo "  make check    - 代码检查"
	@echo "  make install  - 安装开发工具"

# 编译项目
build:
	@echo "🔨 编译项目..."
	cargo build

# 编译发布版本
build-release:
	@echo "🔨 编译发布版本..."
	cargo build --release

# 运行服务器
run:
	@echo "🚀 启动服务器..."
	cargo run

# 开发模式（需要安装cargo-watch）
dev:
	@echo "👀 开发模式启动（自动重载）..."
	cargo watch -x run

# 运行测试
test:
	@echo "🧪 运行测试..."
	cargo test

# 运行测试（显示输出）
test-verbose:
	@echo "🧪 运行测试（详细输出）..."
	cargo test -- --nocapture

# 清理构建文件
clean:
	@echo "🧹 清理构建文件..."
	cargo clean

# 格式化代码
fmt:
	@echo "✨ 格式化代码..."
	cargo fmt

# 代码检查
check:
	@echo "🔍 代码检查..."
	cargo clippy -- -D warnings

# 代码检查（修复）
fix:
	@echo "🔧 自动修复问题..."
	cargo clippy --fix --allow-dirty

# 安装开发工具
install:
	@echo "📦 安装开发工具..."
	cargo install cargo-watch
	cargo install cargo-edit
	rustup component add rustfmt
	rustup component add clippy

# 更新依赖
update:
	@echo "⬆️  更新依赖..."
	cargo update

# 查看过期依赖
outdated:
	@echo "📋 检查过期依赖..."
	cargo outdated

# 生成文档
doc:
	@echo "📚 生成文档..."
	cargo doc --open

# API测试（bash版本）
test-api:
	@echo "🧪 测试API..."
	bash examples/api_test.sh

# API测试（PowerShell版本）
test-api-ps:
	@echo "🧪 测试API（PowerShell）..."
	powershell -ExecutionPolicy Bypass -File examples/api_test.ps1

# 完整检查流程
ci: fmt check test
	@echo "✅ 所有检查通过！"

