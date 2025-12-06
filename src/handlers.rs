// 请求处理器模块
// 展示Rust的异步编程、错误处理、所有权等概念

use axum::{
    extract::{Path, Json},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use std::sync::{Arc, Mutex};
use std::collections::HashMap;

use crate::models::*;

// 使用Arc<Mutex<T>>实现线程安全的共享状态
// Arc: 原子引用计数，允许多个所有者
// Mutex: 互斥锁，确保同一时间只有一个线程访问数据
type UserStore = Arc<Mutex<HashMap<String, User>>>;

// 懒加载静态变量，存储用户数据（简化示例，生产环境应使用数据库）
lazy_static::lazy_static! {
    static ref USERS: UserStore = Arc::new(Mutex::new(HashMap::new()));
}

// 根路径处理器
pub async fn root() -> impl IntoResponse {
    // 字符串字面量
    "🎉 欢迎使用Rust Web服务器！\n\n访问 /health 查看服务状态"
}

// 健康检查处理器
pub async fn health_check() -> impl IntoResponse {
    // Json()自动将数据序列化为JSON
    Json(ApiResponse::success(
        serde_json::json!({
            "status": "healthy",
            "timestamp": chrono::Utc::now(),
        }),
        "服务运行正常"
    ))
}

// 获取所有用户
pub async fn get_users() -> impl IntoResponse {
    // lock()获取互斥锁
    // unwrap()简化错误处理（生产环境应妥善处理）
    let users = USERS.lock().unwrap();
    
    // values()获取HashMap的所有值
    // cloned()克隆值（因为User实现了Clone trait）
    // collect()收集到Vec中
    let user_list: Vec<User> = users.values().cloned().collect();
    
    Json(ApiResponse::success(user_list, "获取用户列表成功"))
}

// 创建新用户
// Json<T>提取器自动解析请求体
pub async fn create_user(
    Json(req): Json<CreateUserRequest>,
) -> Result<Json<ApiResponse<User>>, AppError> {
    // 数据验证
    if req.name.is_empty() {
        return Err(AppError::BadRequest("用户名不能为空".to_string()));
    }
    
    if !req.email.contains('@') {
        return Err(AppError::BadRequest("邮箱格式不正确".to_string()));
    }

    if req.age == 0 || req.age > 150 {
        return Err(AppError::BadRequest("年龄必须在1-150之间".to_string()));
    }

    // 创建新用户
    let user = User::new(req.name, req.email, req.age, req.role);
    let user_id = user.id.clone();

    // 获取锁并插入用户
    let mut users = USERS.lock().unwrap();
    users.insert(user_id.clone(), user.clone());

    Ok(Json(ApiResponse::success(user, "用户创建成功")))
}

// 获取单个用户
// Path提取器从URL路径中提取参数
pub async fn get_user(
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<User>>, AppError> {
    let users = USERS.lock().unwrap();
    
    // get()返回Option<&User>
    match users.get(&id) {
        Some(user) => Ok(Json(ApiResponse::success(user.clone(), "获取用户成功"))),
        None => Err(AppError::NotFound(format!("用户ID {} 不存在", id))),
    }
}

// 更新用户
pub async fn update_user(
    Path(id): Path<String>,
    Json(req): Json<UpdateUserRequest>,
) -> Result<Json<ApiResponse<User>>, AppError> {
    let mut users = USERS.lock().unwrap();
    
    // get_mut()获取可变引用
    match users.get_mut(&id) {
        Some(user) => {
            user.update(req);
            Ok(Json(ApiResponse::success(user.clone(), "用户更新成功")))
        }
        None => Err(AppError::NotFound(format!("用户ID {} 不存在", id))),
    }
}

// 删除用户
pub async fn delete_user(
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<String>>, AppError> {
    let mut users = USERS.lock().unwrap();
    
    match users.remove(&id) {
        Some(_) => Ok(Json(ApiResponse::success(
            id.clone(),
            "用户删除成功"
        ))),
        None => Err(AppError::NotFound(format!("用户ID {} 不存在", id))),
    }
}

// JSON回显
pub async fn echo_json(
    Json(payload): Json<serde_json::Value>,
) -> impl IntoResponse {
    Json(ApiResponse::success(payload, "回显成功"))
}

// 路径参数问候
pub async fn greet(
    Path(name): Path<String>,
) -> impl IntoResponse {
    // format!宏用于字符串格式化
    let message = format!("你好，{}！欢迎使用Rust Web服务！", name);
    Json(ApiResponse::success(
        serde_json::json!({
            "greeting": message,
            "name": name,
        }),
        "问候成功"
    ))
}

// 自定义错误类型
// 这展示了Rust的错误处理最佳实践
#[derive(Debug)]
pub enum AppError {
    NotFound(String),
    BadRequest(String),
    InternalError(String),
}

// 为AppError实现IntoResponse trait
// 这允许我们的错误类型直接作为HTTP响应返回
impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, error_message) = match self {
            AppError::NotFound(msg) => (StatusCode::NOT_FOUND, msg),
            AppError::BadRequest(msg) => (StatusCode::BAD_REQUEST, msg),
            AppError::InternalError(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg),
        };

        let body = Json(ApiResponse::<()> {
            success: false,
            message: error_message,
            data: None,
        });

        (status, body).into_response()
    }
}

// 为AppError实现Display trait
impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AppError::NotFound(msg) => write!(f, "未找到: {}", msg),
            AppError::BadRequest(msg) => write!(f, "错误的请求: {}", msg),
            AppError::InternalError(msg) => write!(f, "内部错误: {}", msg),
        }
    }
}

// 实现std::error::Error trait
impl std::error::Error for AppError {}

