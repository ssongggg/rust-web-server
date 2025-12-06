// Rust Web服务端 - 主程序入口
// 展示Rust基本语法和HTTP服务开发最佳实践

// 引入外部crate（类似其他语言的库）
use axum::{
    Router,
    routing::{get, post, put, delete},
};
use std::net::SocketAddr;
use tower_http::cors::{CorsLayer, Any};
use tower_http::trace::TraceLayer;
use tracing_subscriber;

// 声明模块（Rust的代码组织方式）
mod handlers;
mod models;

// 使用async fn定义异步主函数
// #[tokio::main]是过程宏，用于设置异步运行时
#[tokio::main]
async fn main() {
    // 初始化日志追踪系统
    tracing_subscriber::fmt()
        .with_target(false)
        .compact()
        .init();

    // 创建应用路由
    // Router::new()使用构造器模式
    let app = Router::new()
        // 健康检查端点
        .route("/", get(handlers::root))
        .route("/health", get(handlers::health_check))
        
        // RESTful API示例 - 用户管理
        .route("/api/users", get(handlers::get_users))
        .route("/api/users", post(handlers::create_user))
        .route("/api/users/:id", get(handlers::get_user))
        .route("/api/users/:id", put(handlers::update_user))
        .route("/api/users/:id", delete(handlers::delete_user))
        
        // 演示不同的数据格式
        .route("/api/echo", post(handlers::echo_json))
        .route("/api/greet/:name", get(handlers::greet))
        
        // 中间件：添加CORS支持
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any)
        )
        // 中间件：添加请求追踪
        .layer(TraceLayer::new_for_http());

    // 定义服务器监听地址
    // SocketAddr是Rust标准库中的类型
    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    
    // 打印启动信息
    println!("🚀 服务器启动成功！");
    println!("📡 监听地址: http://{}", addr);
    println!("\n可用端点:");
    println!("  GET    /                  - 欢迎页面");
    println!("  GET    /health            - 健康检查");
    println!("  GET    /api/users         - 获取所有用户");
    println!("  POST   /api/users         - 创建新用户");
    println!("  GET    /api/users/:id     - 获取指定用户");
    println!("  PUT    /api/users/:id     - 更新用户");
    println!("  DELETE /api/users/:id     - 删除用户");
    println!("  POST   /api/echo          - JSON回显");
    println!("  GET    /api/greet/:name   - 问候");

    // 创建TCP监听器
    // unwrap()用于处理Result类型，生产环境应使用更好的错误处理
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .unwrap();

    // 启动服务器
    // axum::serve使用构建器模式启动HTTP服务
    axum::serve(listener, app)
        .await
        .unwrap();
}

