# Rust Web 服务器示例

这是一个完整的Rust Web服务端项目，展示了Rust语言的基本语法和HTTP服务开发的最佳实践。

## 📚 项目特点

本项目涵盖以下Rust核心概念：

### 1. 基本语法
- **变量与类型**：字符串、数字、布尔值等基本类型
- **结构体（Struct）**：自定义数据类型
- **枚举（Enum）**：表示多种可能的值
- **模式匹配（Match）**：强大的控制流语句
- **Option和Result**：安全的错误处理

### 2. 所有权系统
- **借用（Borrowing）**：`&` 和 `&mut`
- **所有权转移**：`move` 语义
- **生命周期**：引用的有效期

### 3. 并发编程
- **Arc<Mutex<T>>**：线程安全的共享状态
- **异步编程**：`async`/`await` 语法
- **Tokio运行时**：异步任务调度

### 4. Trait系统
- **派生宏**：`#[derive(...)]`
- **自定义trait实现**：`impl Trait for Type`
- **泛型**：`<T>` 类型参数

### 5. HTTP最佳实践
- **RESTful API设计**：标准的CRUD操作
- **中间件**：CORS、日志追踪
- **错误处理**：自定义错误类型
- **数据验证**：请求参数校验
- **JSON序列化**：Serde框架

## 🚀 快速开始

### 前置要求

确保已安装Rust工具链：

```bash
# 安装Rust（如果尚未安装）
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# 验证安装
rustc --version
cargo --version
```

### 运行项目

```bash
# 1. 构建项目（首次运行会下载依赖）
cargo build

# 2. 运行服务器
cargo run

# 3. 开发模式（自动重新编译）
cargo watch -x run  # 需要安装 cargo-watch
```

服务器将在 `http://127.0.0.1:3000` 上启动。

## 📡 API端点

### 基础端点

| 方法 | 路径 | 描述 |
|------|------|------|
| GET | `/` | 欢迎页面 |
| GET | `/health` | 健康检查 |

### 用户管理（RESTful API）

| 方法 | 路径 | 描述 | 请求体示例 |
|------|------|------|------------|
| GET | `/api/users` | 获取所有用户 | - |
| POST | `/api/users` | 创建新用户 | 见下方 |
| GET | `/api/users/:id` | 获取指定用户 | - |
| PUT | `/api/users/:id` | 更新用户 | 见下方 |
| DELETE | `/api/users/:id` | 删除用户 | - |

### 其他端点

| 方法 | 路径 | 描述 |
|------|------|------|
| POST | `/api/echo` | JSON回显测试 |
| GET | `/api/greet/:name` | 个性化问候 |

## 📝 API使用示例

### 创建用户

```bash
curl -X POST http://127.0.0.1:3000/api/users \
  -H "Content-Type: application/json" \
  -d '{
    "name": "张三",
    "email": "zhangsan@example.com",
    "age": 25,
    "role": "User"
  }'
```

响应：
```json
{
  "success": true,
  "message": "用户创建成功",
  "data": {
    "id": "550e8400-e29b-41d4-a716-446655440000",
    "name": "张三",
    "email": "zhangsan@example.com",
    "age": 25,
    "role": "User",
    "created_at": "2024-01-01T12:00:00Z",
    "updated_at": null
  }
}
```

### 获取所有用户

```bash
curl http://127.0.0.1:3000/api/users
```

### 获取特定用户

```bash
curl http://127.0.0.1:3000/api/users/550e8400-e29b-41d4-a716-446655440000
```

### 更新用户

```bash
curl -X PUT http://127.0.0.1:3000/api/users/550e8400-e29b-41d4-a716-446655440000 \
  -H "Content-Type: application/json" \
  -d '{
    "name": "张三（更新）",
    "age": 26
  }'
```

### 删除用户

```bash
curl -X DELETE http://127.0.0.1:3000/api/users/550e8400-e29b-41d4-a716-446655440000
```

### JSON回显

```bash
curl -X POST http://127.0.0.1:3000/api/echo \
  -H "Content-Type: application/json" \
  -d '{"message": "Hello, Rust!"}'
```

### 问候

```bash
curl http://127.0.0.1:3000/api/greet/World
```

## 📂 项目结构

```
rust-web-server/
├── Cargo.toml           # 项目配置和依赖管理
├── README.md            # 项目文档
└── src/
    ├── main.rs          # 主程序入口，路由配置
    ├── handlers.rs      # 请求处理器，业务逻辑
    └── models.rs        # 数据模型定义
```

## 🔧 依赖库说明

| 库 | 版本 | 用途 |
|----|------|------|
| **axum** | 0.7 | Web框架，提供路由和处理器 |
| **tokio** | 1.0 | 异步运行时 |
| **serde** | 1.0 | 序列化/反序列化 |
| **tower-http** | 0.5 | HTTP中间件（CORS、日志） |
| **tracing** | 0.1 | 结构化日志 |
| **chrono** | 0.4 | 日期时间处理 |
| **uuid** | 1.0 | UUID生成 |

## 🎓 学习要点

### 1. 所有权和借用
在 `handlers.rs` 中可以看到：
- `&` 不可变借用
- `&mut` 可变借用
- `.clone()` 创建副本

### 2. 错误处理
使用 `Result<T, E>` 类型：
```rust
pub async fn get_user(
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<User>>, AppError>
```

### 3. 模式匹配
```rust
match users.get(&id) {
    Some(user) => Ok(...),
    None => Err(...),
}
```

### 4. 异步编程
所有处理器都是异步函数：
```rust
pub async fn health_check() -> impl IntoResponse {
    // 异步操作
}
```

### 5. Trait系统
自定义错误实现 `IntoResponse`：
```rust
impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        // 转换逻辑
    }
}
```

## 🧪 测试

运行单元测试：

```bash
cargo test
```

运行特定测试：

```bash
cargo test test_user_creation
```

查看测试输出：

```bash
cargo test -- --nocapture
```

## 🔍 代码检查

```bash
# 代码格式化
cargo fmt

# 代码检查
cargo clippy

# 构建发布版本
cargo build --release
```

## 📖 进阶学习建议

1. **添加数据库**：集成PostgreSQL或MongoDB
2. **认证授权**：实现JWT token验证
3. **配置管理**：使用环境变量和配置文件
4. **单元测试**：扩展测试覆盖率
5. **文档生成**：使用Swagger/OpenAPI
6. **容器化**：创建Docker镜像

## 🤝 贡献

欢迎提交Issue和Pull Request！

## 📄 许可证

MIT License

---

**祝你学习Rust愉快！🦀**

