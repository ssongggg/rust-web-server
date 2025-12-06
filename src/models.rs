// 数据模型模块
// 展示Rust的结构体、枚举、trait等核心概念

use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use uuid::Uuid;

// 用户结构体
// #[derive(...)]是派生宏，自动实现trait
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    // pub关键字表示公开字段
    pub id: String,
    pub name: String,
    pub email: String,
    pub age: u32,  // u32是无符号32位整数
    pub role: UserRole,
    pub created_at: DateTime<Utc>,
    // Option<T>表示可选值，类似其他语言的nullable
    pub updated_at: Option<DateTime<Utc>>,
}

// 用户角色枚举
// 枚举是Rust的强大特性之一
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum UserRole {
    Admin,
    User,
    Guest,
}

// 创建用户的请求体
#[derive(Debug, Deserialize)]
pub struct CreateUserRequest {
    pub name: String,
    pub email: String,
    pub age: u32,
    // 如果不提供，默认为User角色
    #[serde(default = "default_role")]
    pub role: UserRole,
}

// 更新用户的请求体
// 所有字段都是可选的
#[derive(Debug, Deserialize)]
pub struct UpdateUserRequest {
    pub name: Option<String>,
    pub email: Option<String>,
    pub age: Option<u32>,
    pub role: Option<UserRole>,
}

// 通用API响应结构
#[derive(Debug, Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub message: String,
    // 泛型T可以是任何类型
    pub data: Option<T>,
}

// 为ApiResponse实现方法
// impl块用于定义类型的方法
impl<T> ApiResponse<T> {
    // 关联函数（类似静态方法）
    pub fn success(data: T, message: impl Into<String>) -> Self {
        Self {
            success: true,
            message: message.into(),
            data: Some(data),
        }
    }

    pub fn error(message: impl Into<String>) -> Self 
    where
        T: Default,
    {
        Self {
            success: false,
            message: message.into(),
            data: None,
        }
    }
}

// 实现User的构造函数
impl User {
    pub fn new(name: String, email: String, age: u32, role: UserRole) -> Self {
        Self {
            // Uuid::new_v4()生成随机UUID
            id: Uuid::new_v4().to_string(),
            name,
            email,
            age,
            role,
            created_at: Utc::now(),
            updated_at: None,
        }
    }

    // 更新用户信息的方法
    // &mut self表示可变借用
    pub fn update(&mut self, req: UpdateUserRequest) {
        // 使用if let处理Option类型
        if let Some(name) = req.name {
            self.name = name;
        }
        if let Some(email) = req.email {
            self.email = email;
        }
        if let Some(age) = req.age {
            self.age = age;
        }
        if let Some(role) = req.role {
            self.role = role;
        }
        self.updated_at = Some(Utc::now());
    }
}

// 为UserRole实现Display trait
// 这允许我们使用{}格式化输出
impl std::fmt::Display for UserRole {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // match是Rust的模式匹配，必须覆盖所有情况
        match self {
            UserRole::Admin => write!(f, "管理员"),
            UserRole::User => write!(f, "普通用户"),
            UserRole::Guest => write!(f, "访客"),
        }
    }
}

// 辅助函数：提供默认角色
fn default_role() -> UserRole {
    UserRole::User
}

// 单元测试模块
// #[cfg(test)]表示只在测试时编译
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_user_creation() {
        let user = User::new(
            "张三".to_string(),
            "zhangsan@example.com".to_string(),
            25,
            UserRole::User,
        );
        
        assert_eq!(user.name, "张三");
        assert_eq!(user.age, 25);
        assert!(user.updated_at.is_none());
    }

    #[test]
    fn test_user_update() {
        let mut user = User::new(
            "李四".to_string(),
            "lisi@example.com".to_string(),
            30,
            UserRole::User,
        );

        let update_req = UpdateUserRequest {
            name: Some("李四（已更新）".to_string()),
            email: None,
            age: Some(31),
            role: None,
        };

        user.update(update_req);
        assert_eq!(user.name, "李四（已更新）");
        assert_eq!(user.age, 31);
        assert!(user.updated_at.is_some());
    }
}

