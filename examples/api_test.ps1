# Rust Web服务器API测试脚本（PowerShell版本）
# 使用前确保服务器已启动：cargo run

$BaseUrl = "http://127.0.0.1:3000"

Write-Host "🧪 开始测试Rust Web服务器API" -ForegroundColor Green
Write-Host "================================" -ForegroundColor Green
Write-Host ""

# 1. 健康检查
Write-Host "1️⃣  测试健康检查端点" -ForegroundColor Cyan
$response = Invoke-RestMethod -Uri "$BaseUrl/health" -Method Get
$response | ConvertTo-Json -Depth 10
Write-Host ""

# 2. 创建用户1
Write-Host "2️⃣  创建第一个用户（张三）" -ForegroundColor Cyan
$body = @{
    name = "张三"
    email = "zhangsan@example.com"
    age = 25
    role = "Admin"
} | ConvertTo-Json

$user1 = Invoke-RestMethod -Uri "$BaseUrl/api/users" -Method Post `
    -Body $body -ContentType "application/json"
$user1 | ConvertTo-Json -Depth 10
$user1Id = $user1.data.id
Write-Host "✅ 用户ID: $user1Id" -ForegroundColor Green
Write-Host ""

# 3. 创建用户2
Write-Host "3️⃣  创建第二个用户（李四）" -ForegroundColor Cyan
$body = @{
    name = "李四"
    email = "lisi@example.com"
    age = 30
    role = "User"
} | ConvertTo-Json

$user2 = Invoke-RestMethod -Uri "$BaseUrl/api/users" -Method Post `
    -Body $body -ContentType "application/json"
$user2 | ConvertTo-Json -Depth 10
$user2Id = $user2.data.id
Write-Host "✅ 用户ID: $user2Id" -ForegroundColor Green
Write-Host ""

# 4. 获取所有用户
Write-Host "4️⃣  获取所有用户列表" -ForegroundColor Cyan
$users = Invoke-RestMethod -Uri "$BaseUrl/api/users" -Method Get
$users | ConvertTo-Json -Depth 10
Write-Host ""

# 5. 获取单个用户
Write-Host "5️⃣  获取特定用户（张三）" -ForegroundColor Cyan
$user = Invoke-RestMethod -Uri "$BaseUrl/api/users/$user1Id" -Method Get
$user | ConvertTo-Json -Depth 10
Write-Host ""

# 6. 更新用户
Write-Host "6️⃣  更新用户信息" -ForegroundColor Cyan
$body = @{
    name = "张三（已更新）"
    age = 26
} | ConvertTo-Json

$updated = Invoke-RestMethod -Uri "$BaseUrl/api/users/$user1Id" -Method Put `
    -Body $body -ContentType "application/json"
$updated | ConvertTo-Json -Depth 10
Write-Host ""

# 7. 问候测试
Write-Host "7️⃣  测试问候端点" -ForegroundColor Cyan
$greet = Invoke-RestMethod -Uri "$BaseUrl/api/greet/Rust学习者" -Method Get
$greet | ConvertTo-Json -Depth 10
Write-Host ""

# 8. JSON回显测试
Write-Host "8️⃣  测试JSON回显" -ForegroundColor Cyan
$body = @{
    message = "Hello from Rust!"
    timestamp = "2024-01-01"
    nested = @{
        value = 42
    }
} | ConvertTo-Json

$echo = Invoke-RestMethod -Uri "$BaseUrl/api/echo" -Method Post `
    -Body $body -ContentType "application/json"
$echo | ConvertTo-Json -Depth 10
Write-Host ""

# 9. 验证更新
Write-Host "9️⃣  验证用户是否已更新" -ForegroundColor Cyan
$user = Invoke-RestMethod -Uri "$BaseUrl/api/users/$user1Id" -Method Get
$user | ConvertTo-Json -Depth 10
Write-Host ""

# 10. 删除用户
Write-Host "🔟 删除用户（李四）" -ForegroundColor Cyan
$deleted = Invoke-RestMethod -Uri "$BaseUrl/api/users/$user2Id" -Method Delete
$deleted | ConvertTo-Json -Depth 10
Write-Host ""

# 11. 验证删除
Write-Host "1️⃣1️⃣  验证用户列表（应该只剩一个用户）" -ForegroundColor Cyan
$users = Invoke-RestMethod -Uri "$BaseUrl/api/users" -Method Get
$users | ConvertTo-Json -Depth 10
Write-Host ""

# 12. 错误测试 - 获取不存在的用户
Write-Host "1️⃣2️⃣  测试错误处理（获取已删除的用户）" -ForegroundColor Cyan
try {
    $user = Invoke-RestMethod -Uri "$BaseUrl/api/users/$user2Id" -Method Get
    $user | ConvertTo-Json -Depth 10
} catch {
    Write-Host "❌ 预期的错误: $($_.Exception.Message)" -ForegroundColor Yellow
}
Write-Host ""

# 13. 错误测试 - 无效数据
Write-Host "1️⃣3️⃣  测试数据验证（空用户名）" -ForegroundColor Cyan
$body = @{
    name = ""
    email = "test@example.com"
    age = 25
} | ConvertTo-Json

try {
    $invalid = Invoke-RestMethod -Uri "$BaseUrl/api/users" -Method Post `
        -Body $body -ContentType "application/json"
    $invalid | ConvertTo-Json -Depth 10
} catch {
    Write-Host "❌ 预期的错误: $($_.Exception.Message)" -ForegroundColor Yellow
}
Write-Host ""

Write-Host "================================" -ForegroundColor Green
Write-Host "✅ 测试完成！" -ForegroundColor Green

