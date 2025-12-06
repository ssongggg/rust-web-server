# 快速入门指南 ⚡

10分钟快速开始使用Rust Web服务器！

## 第一步：安装Rust

### Windows

访问 [rustup.rs](https://rustup.rs/) 下载安装器，或使用以下命令：

```powershell
# 使用winget
winget install Rustlang.Rustup

# 或使用scoop
scoop install rustup
```

### macOS

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### Linux

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

### 验证安装

```bash
rustc --version
cargo --version
```

应该看到类似输出：
```
rustc 1.75.0 (82e1608df 2024-12-01)
cargo 1.75.0 (1d8b05cdd 2024-11-20)
```

---

## 第二步：运行项目

### 方式1：直接运行（推荐新手）

```bash
# 1. 进入项目目录
cd rust-web-server

# 2. 运行项目（首次会下载依赖，需要几分钟）
cargo run
```

看到以下输出表示成功：

```
🚀 服务器启动成功！
📡 监听地址: http://127.0.0.1:3000

可用端点:
  GET    /                  - 欢迎页面
  GET    /health            - 健康检查
  ...
```

### 方式2：使用Makefile（推荐有经验用户）

```bash
# 查看所有可用命令
make help

# 运行服务器
make run

# 开发模式（自动重载）
make dev
```

### 方式3：Docker方式（推荐部署）

```bash
# 使用Docker Compose
docker-compose up -d

# 或手动构建
docker build -t rust-web-server .
docker run -p 3000:3000 rust-web-server
```

---

## 第三步：测试API

### 使用浏览器

直接访问：
- http://localhost:3000
- http://localhost:3000/health

### 使用curl（命令行）

```bash
# 健康检查
curl http://localhost:3000/health

# 创建用户
curl -X POST http://localhost:3000/api/users \
  -H "Content-Type: application/json" \
  -d '{"name":"张三","email":"zhangsan@example.com","age":25}'

# 获取所有用户
curl http://localhost:3000/api/users
```

### 使用自动化测试脚本

#### Windows (PowerShell)

```powershell
# 运行测试脚本
powershell -ExecutionPolicy Bypass -File examples/api_test.ps1

# 或使用Makefile
make test-api-ps
```

#### Linux/Mac (Bash)

```bash
# 运行测试脚本（需要安装jq）
bash examples/api_test.sh

# 或使用Makefile
make test-api
```

### 使用Postman或其他工具

1. 导入以下API端点
2. 设置Base URL为 `http://localhost:3000`
3. 开始测试！

---

## 第四步：探索代码

### 项目结构

```
rust-web-server/
├── src/
│   ├── main.rs         👈 从这里开始！路由配置
│   ├── handlers.rs     👈 然后看这里！请求处理
│   └── models.rs       👈 最后看这里！数据模型
├── Cargo.toml          📦 依赖配置
└── README.md           📖 完整文档
```

### 学习路径

1. **第1天**：阅读 `main.rs`，理解路由配置
2. **第2天**：阅读 `handlers.rs`，学习处理请求
3. **第3天**：阅读 `models.rs`，掌握数据结构
4. **第4天**：阅读 `LEARNING_GUIDE.md`，深入理解
5. **第5天**：修改代码，添加新功能！

---

## 第五步：动手实践 🚀

### 练习1：添加新的用户字段

在 `models.rs` 中给 `User` 添加一个 `phone` 字段：

```rust
pub struct User {
    pub id: String,
    pub name: String,
    pub email: String,
    pub phone: String,  // 新增！
    // ...
}
```

### 练习2：添加新的API端点

在 `main.rs` 中添加新路由：

```rust
.route("/api/hello", get(handlers::hello_world))
```

在 `handlers.rs` 中实现：

```rust
pub async fn hello_world() -> impl IntoResponse {
    Json(ApiResponse::success(
        "Hello, World!",
        "这是我的第一个自定义端点"
    ))
}
```

### 练习3：实现搜索功能

添加按名字搜索用户的功能：

1. 在 `main.rs` 添加路由：`/api/users/search/:name`
2. 在 `handlers.rs` 实现搜索逻辑
3. 测试你的新API！

---

## 常见问题 ❓

### 编译速度慢？

首次编译需要下载和编译所有依赖，可能需要5-10分钟。后续编译会快很多。

**加速方法：**

```bash
# 使用国内镜像源
# 创建 ~/.cargo/config.toml (Linux/Mac)
# 或 %USERPROFILE%\.cargo\config.toml (Windows)

[source.crates-io]
replace-with = 'ustc'

[source.ustc]
registry = "https://mirrors.ustc.edu.cn/crates.io-index"
```

### 端口被占用？

```bash
# 在代码中修改端口
# main.rs 第41行
let addr = SocketAddr::from(([127, 0, 0, 1], 8080));  // 改为8080
```

### 代码提示不工作？

```bash
# 安装rust-analyzer
rustup component add rust-analyzer

# 在VSCode中安装扩展
code --install-extension rust-lang.rust-analyzer
```

### 找不到某个crate？

```bash
# 清理并重新构建
cargo clean
cargo build
```

---

## 开发工具推荐 🛠️

### VSCode扩展

- `rust-analyzer` - Rust语言支持（必装）
- `crates` - Cargo.toml依赖管理
- `Even Better TOML` - TOML文件支持
- `Error Lens` - 行内错误显示

### 安装方式

```bash
# 一键安装所有推荐扩展
code --install-extension rust-lang.rust-analyzer
code --install-extension serayuzgur.crates
code --install-extension tamasfe.even-better-toml
code --install-extension usernamehw.errorlens
```

### 有用的Cargo命令

```bash
# 检查代码（不编译）
cargo check

# 运行并监视文件变化
cargo install cargo-watch
cargo watch -x run

# 格式化代码
cargo fmt

# 代码检查（Linter）
cargo clippy

# 运行测试
cargo test

# 查看依赖树
cargo tree

# 更新依赖
cargo update

# 生成文档
cargo doc --open
```

---

## 下一步 🎯

- 📖 阅读 [README.md](README.md) - 完整功能介绍
- 📚 阅读 [LEARNING_GUIDE.md](LEARNING_GUIDE.md) - 深入学习Rust
- 🚀 阅读 [DEPLOYMENT.md](DEPLOYMENT.md) - 部署到生产环境
- 🎓 访问 [Rust官方书籍](https://doc.rust-lang.org/book/) - 系统学习
- 💬 加入 [Rust中文社区](https://rust.cc/) - 交流讨论

---

## 获取帮助 💬

遇到问题？

1. **查看文档**：README.md和LEARNING_GUIDE.md
2. **查看错误信息**：Rust的错误提示非常友好
3. **搜索**：大多数问题Stack Overflow都有答案
4. **提问**：Rust中文论坛、Discord频道

---

**祝你学习愉快！开始你的Rust之旅吧！** 🦀✨

记住：编程最好的学习方式就是**动手写代码**！

