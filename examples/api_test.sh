#!/bin/bash

# Rust Web服务器API测试脚本
# 使用前确保服务器已启动：cargo run

BASE_URL="http://127.0.0.1:3000"

echo "🧪 开始测试Rust Web服务器API"
echo "================================"
echo ""

# 1. 健康检查
echo "1️⃣  测试健康检查端点"
curl -s "$BASE_URL/health" | jq .
echo -e "\n"

# 2. 创建用户1
echo "2️⃣  创建第一个用户（张三）"
USER1_RESPONSE=$(curl -s -X POST "$BASE_URL/api/users" \
  -H "Content-Type: application/json" \
  -d '{
    "name": "张三",
    "email": "zhangsan@example.com",
    "age": 25,
    "role": "Admin"
  }')
echo "$USER1_RESPONSE" | jq .
USER1_ID=$(echo "$USER1_RESPONSE" | jq -r '.data.id')
echo "✅ 用户ID: $USER1_ID"
echo ""

# 3. 创建用户2
echo "3️⃣  创建第二个用户（李四）"
USER2_RESPONSE=$(curl -s -X POST "$BASE_URL/api/users" \
  -H "Content-Type: application/json" \
  -d '{
    "name": "李四",
    "email": "lisi@example.com",
    "age": 30,
    "role": "User"
  }')
echo "$USER2_RESPONSE" | jq .
USER2_ID=$(echo "$USER2_RESPONSE" | jq -r '.data.id')
echo "✅ 用户ID: $USER2_ID"
echo ""

# 4. 获取所有用户
echo "4️⃣  获取所有用户列表"
curl -s "$BASE_URL/api/users" | jq .
echo ""

# 5. 获取单个用户
echo "5️⃣  获取特定用户（张三）"
curl -s "$BASE_URL/api/users/$USER1_ID" | jq .
echo ""

# 6. 更新用户
echo "6️⃣  更新用户信息"
curl -s -X PUT "$BASE_URL/api/users/$USER1_ID" \
  -H "Content-Type: application/json" \
  -d '{
    "name": "张三（已更新）",
    "age": 26
  }' | jq .
echo ""

# 7. 问候测试
echo "7️⃣  测试问候端点"
curl -s "$BASE_URL/api/greet/Rust学习者" | jq .
echo ""

# 8. JSON回显测试
echo "8️⃣  测试JSON回显"
curl -s -X POST "$BASE_URL/api/echo" \
  -H "Content-Type: application/json" \
  -d '{
    "message": "Hello from Rust!",
    "timestamp": "2024-01-01",
    "nested": {
      "value": 42
    }
  }' | jq .
echo ""

# 9. 验证更新
echo "9️⃣  验证用户是否已更新"
curl -s "$BASE_URL/api/users/$USER1_ID" | jq .
echo ""

# 10. 删除用户
echo "🔟 删除用户（李四）"
curl -s -X DELETE "$BASE_URL/api/users/$USER2_ID" | jq .
echo ""

# 11. 验证删除
echo "1️⃣1️⃣  验证用户列表（应该只剩一个用户）"
curl -s "$BASE_URL/api/users" | jq .
echo ""

# 12. 错误测试 - 获取不存在的用户
echo "1️⃣2️⃣  测试错误处理（获取已删除的用户）"
curl -s "$BASE_URL/api/users/$USER2_ID" | jq .
echo ""

# 13. 错误测试 - 无效数据
echo "1️⃣3️⃣  测试数据验证（空用户名）"
curl -s -X POST "$BASE_URL/api/users" \
  -H "Content-Type: application/json" \
  -d '{
    "name": "",
    "email": "test@example.com",
    "age": 25
  }' | jq .
echo ""

echo "================================"
echo "✅ 测试完成！"

