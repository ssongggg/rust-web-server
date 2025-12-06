# 项目结构说明

本文档详细说明了项目的文件组织结构和各文件的用途。

## 📁 完整目录结构

```
rust-web-server/
│
├── src/                              # 源代码目录
│   ├── main.rs                       # 主程序入口，路由配置
│   ├── handlers.rs                   # 请求处理器，业务逻辑
│   └── models.rs                     # 数据模型定义
│
├── examples/                         # 示例和测试脚本
│   ├── api_test.sh                   # API测试脚本（Bash）
│   └── api_test.ps1                  # API测试脚本（PowerShell）
│
├── .vscode/                          # VSCode配置
│   ├── settings.json                 # 编辑器设置
│   └── extensions.json               # 推荐扩展列表
│
├── target/                           # 编译输出（.gitignore中）
│   ├── debug/                        # 调试版本
│   └── release/                      # 发布版本
│
├── Cargo.toml                        # 项目配置和依赖管理
├── Cargo.lock                        # 依赖版本锁定
├── rustfmt.toml                      # 代码格式化配置
│
├── Dockerfile                        # Docker镜像构建文件
├── .dockerignore                     # Docker构建忽略文件
├── docker-compose.yml                # Docker Compose配置
│
├── Makefile                          # 构建和开发命令
├── .gitignore                        # Git忽略文件
│
├── README.md                         # 项目主文档
├── QUICKSTART.md                     # 快速入门指南
├── LEARNING_GUIDE.md                 # 深入学习指南
├── DEPLOYMENT.md                     # 部署指南
├── CONTRIBUTING.md                   # 贡献指南
└── PROJECT_STRUCTURE.md              # 本文件
```

---

## 📄 核心文件说明

### 源代码文件

#### `src/main.rs` (主程序)

**用途**：应用程序入口，负责：
- 初始化日志系统
- 配置路由
- 添加中间件
- 启动HTTP服务器

**关键代码**：
```rust
#[tokio::main]
async fn main() {
    // 初始化日志
    tracing_subscriber::fmt().init();
    
    // 创建路由
    let app = Router::new()
        .route("/", get(handlers::root))
        // ... 更多路由
        .layer(CorsLayer::new())
        .layer(TraceLayer::new_for_http());
    
    // 启动服务器
    axum::serve(listener, app).await.unwrap();
}
```

**学习要点**：
- Rust模块系统
- 异步编程（`async`/`await`）
- 构建器模式
- 中间件配置

---

#### `src/handlers.rs` (处理器)

**用途**：实现所有HTTP请求处理器：
- CRUD操作（创建、读取、更新、删除）
- 数据验证
- 错误处理
- 业务逻辑

**主要处理器**：
- `get_users()` - 获取用户列表
- `create_user()` - 创建新用户
- `update_user()` - 更新用户信息
- `delete_user()` - 删除用户
- `health_check()` - 健康检查

**学习要点**：
- 异步函数
- 提取器（Extractors）
- 错误处理（`Result<T, E>`）
- 线程安全（`Arc<Mutex<T>>`）
- 自定义错误类型

---

#### `src/models.rs` (数据模型)

**用途**：定义数据结构和业务模型：
- 用户结构体（`User`）
- 用户角色枚举（`UserRole`）
- 请求/响应模型
- 方法实现

**主要结构**：
```rust
pub struct User {
    pub id: String,
    pub name: String,
    pub email: String,
    pub age: u32,
    pub role: UserRole,
    pub created_at: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
}

pub enum UserRole {
    Admin,
    User,
    Guest,
}
```

**学习要点**：
- 结构体（Struct）
- 枚举（Enum）
- Trait实现（`impl`块）
- 派生宏（`#[derive(...)]`）
- 泛型（Generic）
- 单元测试

---

### 配置文件

#### `Cargo.toml` (项目配置)

**用途**：Rust项目的核心配置文件
- 项目元数据
- 依赖管理
- 构建配置

**主要依赖**：
```toml
[dependencies]
axum = "0.7"              # Web框架
tokio = "1"               # 异步运行时
serde = "1.0"             # 序列化
tower-http = "0.5"        # HTTP中间件
tracing = "0.1"           # 日志
```

---

#### `rustfmt.toml` (格式化配置)

**用途**：配置代码格式化规则
- 代码风格统一
- 自动格式化设置

---

#### `Dockerfile` (容器化)

**用途**：构建Docker镜像
- 多阶段构建优化大小
- 生产环境部署

**特点**：
- 使用缓存加速构建
- 精简的运行时镜像
- 非root用户运行

---

#### `Makefile` (任务自动化)

**用途**：提供常用开发命令
```bash
make build      # 编译
make run        # 运行
make test       # 测试
make fmt        # 格式化
make check      # 代码检查
```

---

### 文档文件

#### `README.md` (主文档)

**内容**：
- 项目介绍
- 功能特性
- API文档
- 快速开始
- 使用示例

**适合**：首次了解项目的用户

---

#### `QUICKSTART.md` (快速入门)

**内容**：
- 5步快速上手
- 环境安装
- 运行指南
- 基础练习
- 常见问题

**适合**：想快速运行起来的新手

---

#### `LEARNING_GUIDE.md` (学习指南)

**内容**：
- Rust基础语法详解
- 所有权系统
- 错误处理
- 异步编程
- Trait系统
- HTTP最佳实践

**适合**：想深入理解代码的学习者

---

#### `DEPLOYMENT.md` (部署指南)

**内容**：
- 本地部署
- Docker部署
- 云平台部署（AWS、Azure、GCP）
- 生产优化
- 监控和日志

**适合**：需要部署到生产环境的用户

---

#### `CONTRIBUTING.md` (贡献指南)

**内容**：
- 如何贡献
- 代码规范
- 提交流程
- 测试要求

**适合**：想参与项目开发的贡献者

---

## 🔍 文件依赖关系

```
main.rs
  ↓ 使用
handlers.rs ←→ models.rs
  ↓ 使用        ↓ 定义
数据模型      业务逻辑
```

**流程**：
1. `main.rs` 启动服务器并配置路由
2. 路由调用 `handlers.rs` 中的处理器
3. 处理器使用 `models.rs` 中定义的数据结构
4. 处理器返回响应给客户端

---

## 📊 代码统计

| 文件 | 行数 | 功能 |
|------|------|------|
| `src/main.rs` | ~70行 | 服务器配置 |
| `src/handlers.rs` | ~200行 | 业务逻辑 |
| `src/models.rs` | ~150行 | 数据模型 |
| **总计** | **~420行** | **核心代码** |

---

## 🎯 学习路径建议

### 初学者（第1周）

1. **Day 1-2**：阅读 `QUICKSTART.md`，运行项目
2. **Day 3-4**：阅读 `main.rs`，理解路由配置
3. **Day 5-6**：阅读 `handlers.rs`，学习请求处理
4. **Day 7**：阅读 `models.rs`，掌握数据建模

### 进阶（第2周）

1. **Day 1-2**：深入研究 `LEARNING_GUIDE.md`
2. **Day 3-4**：修改代码，添加新功能
3. **Day 5-6**：编写测试，提高代码质量
4. **Day 7**：Docker部署，学习容器化

### 高级（第3周）

1. **Day 1-3**：集成数据库（PostgreSQL）
2. **Day 4-5**：实现JWT认证
3. **Day 6**：添加API文档（Swagger）
4. **Day 7**：部署到云平台

---

## 🛠️ 开发工作流

```bash
# 1. 开发新功能
git checkout -b feature/new-feature

# 2. 编写代码
# 修改 src/*.rs

# 3. 格式化代码
cargo fmt

# 4. 代码检查
cargo clippy

# 5. 运行测试
cargo test

# 6. 本地测试
cargo run

# 7. 提交代码
git add .
git commit -m "feat: add new feature"
git push
```

---

## 📦 构建产物

### Debug版本（开发用）

```bash
cargo build
# 生成: target/debug/rust-web-server
# 大小: ~15MB
# 优化: 无
```

### Release版本（生产用）

```bash
cargo build --release
# 生成: target/release/rust-web-server
# 大小: ~5MB
# 优化: 完全优化
```

---

## 🔒 安全说明

- ✅ 使用类型安全的Rust
- ✅ 无SQL注入风险（内存存储）
- ✅ CORS配置
- ⚠️ 生产环境需要HTTPS
- ⚠️ 需要添加认证授权
- ⚠️ 需要添加速率限制

---

## 🚀 性能特点

- **并发处理**：基于Tokio异步运行时
- **零拷贝**：Rust所有权系统优化
- **低内存占用**：无垃圾回收
- **高吞吐量**：可处理数千并发连接

---

## 📚 扩展阅读

- [Axum框架文档](https://docs.rs/axum/)
- [Tokio异步运行时](https://tokio.rs/)
- [Serde序列化](https://serde.rs/)
- [Rust异步编程](https://rust-lang.github.io/async-book/)

---

**希望这份文档能帮助你更好地理解项目结构！** 📖✨

