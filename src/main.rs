//! Redis服务器主程序 - 展示Rust的异步并发
//!
//! Rust特点展示:
//! - tokio异步运行时
//! - 并发任务处理
//! - 错误处理和传播

use redis_lib::connection::{cleanup_task, Connection};
use redis_lib::store::Store;
use redis_lib::{DEFAULT_PORT, VERSION};
use std::env;
use tokio::net::TcpListener;

/// 程序入口点
///
/// Rust特点:
/// - #[tokio::main] 宏设置异步运行时
/// - Result返回类型允许使用?操作符
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 打印欢迎信息
    print_banner();

    // 解析命令行参数获取端口
    let port = parse_port();

    // 创建共享存储
    // Rust特点: Store实现了Clone，内部使用Arc实现共享
    let store = Store::new();

    // 启动后台清理任务
    // Rust特点: tokio::spawn创建独立的异步任务
    let cleanup_store = store.clone();
    tokio::spawn(async move {
        cleanup_task(cleanup_store, 10).await;
    });

    // 绑定TCP监听器
    let addr = format!("0.0.0.0:{}", port);
    let listener = TcpListener::bind(&addr).await?;

    println!("🚀 服务器启动成功，监听 {}", addr);
    println!("📝 支持的命令: PING, GET, SET, DEL, EXISTS, KEYS, INCR, DECR, TTL, EXPIRE 等");
    println!("💡 使用 redis-cli 或 telnet 连接测试");
    println!();

    // 接受连接循环
    // Rust特点: loop是无限循环，比while true更惯用
    loop {
        // 等待新连接
        // Rust特点: 模式匹配解构元组
        let (socket, _addr) = listener.accept().await?;

        // 为每个连接克隆store
        let conn_store = store.clone();

        // 为每个连接创建新任务
        // Rust特点:
        // - move 闭包获取变量所有权
        // - async move 创建异步闭包
        tokio::spawn(async move {
            let mut connection = Connection::new(socket);

            // 处理连接，忽略错误（已在handle中记录日志）
            if let Err(e) = connection.handle(&conn_store).await {
                eprintln!("[{}] 连接错误: {}", connection.addr(), e);
            }
        });
    }
}

/// 打印欢迎横幅
fn print_banner() {
    println!(
        r#"
╔═══════════════════════════════════════════════════════════╗
║                                                           ║
║   ██████╗ ██╗   ██╗███████╗████████╗                      ║
║   ██╔══██╗██║   ██║██╔════╝╚══██╔══╝                      ║
║   ██████╔╝██║   ██║███████╗   ██║                         ║
║   ██╔══██╗██║   ██║╚════██║   ██║                         ║
║   ██║  ██║╚██████╔╝███████║   ██║                         ║
║   ╚═╝  ╚═╝ ╚═════╝ ╚══════╝   ╚═╝                         ║
║                                                           ║
║   ██████╗ ███████╗██████╗ ██╗███████╗                     ║
║   ██╔══██╗██╔════╝██╔══██╗██║██╔════╝                     ║
║   ██████╔╝█████╗  ██║  ██║██║███████╗                     ║
║   ██╔══██╗██╔══╝  ██║  ██║██║╚════██║                     ║
║   ██║  ██║███████╗██████╔╝██║███████║                     ║
║   ╚═╝  ╚═╝╚══════╝╚═════╝ ╚═╝╚══════╝                     ║
║                                                           ║
║   版本: v{}                                             ║
║   一个用Rust实现的简单Redis服务器                         ║
║                                                           ║
╚═══════════════════════════════════════════════════════════╝
"#,
        VERSION
    );
}

/// 从命令行参数解析端口号
fn parse_port() -> u16 {
    // Rust特点: 迭代器和Option的链式调用
    env::args()
        .nth(1)
        .and_then(|arg| arg.parse().ok())
        .unwrap_or(DEFAULT_PORT)
}

