# 多阶段构建Dockerfile - 优化镜像大小

# 构建阶段
FROM rust:1.75 as builder

# 创建工作目录
WORKDIR /app

# 复制依赖文件
COPY Cargo.toml Cargo.lock ./

# 创建虚拟源文件以缓存依赖
RUN mkdir src && \
    echo "fn main() {}" > src/main.rs && \
    cargo build --release && \
    rm -rf src

# 复制实际源代码
COPY src ./src

# 构建应用（由于依赖已缓存，这里会很快）
RUN cargo build --release

# 运行阶段 - 使用更小的基础镜像
FROM debian:bookworm-slim

# 安装运行时依赖
RUN apt-get update && \
    apt-get install -y ca-certificates && \
    rm -rf /var/lib/apt/lists/*

# 创建非root用户
RUN useradd -m -u 1000 appuser

# 创建工作目录
WORKDIR /app

# 从构建阶段复制二进制文件
COPY --from=builder /app/target/release/rust-web-server /app/rust-web-server

# 切换到非root用户
USER appuser

# 暴露端口
EXPOSE 3000

# 设置环境变量
ENV RUST_LOG=info

# 启动应用
CMD ["./rust-web-server"]

