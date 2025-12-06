# 部署指南

本文档介绍如何将Rust Web服务器部署到不同的环境。

## 目录

1. [本地部署](#本地部署)
2. [Docker部署](#docker部署)
3. [云平台部署](#云平台部署)
4. [生产环境优化](#生产环境优化)

---

## 本地部署

### 开发环境

```bash
# 1. 克隆或下载项目
git clone <repository-url>
cd rust-web-server

# 2. 安装依赖并运行
cargo run

# 3. 开发模式（自动重载）
cargo install cargo-watch
cargo watch -x run
```

### 生产构建

```bash
# 编译优化版本
cargo build --release

# 运行
./target/release/rust-web-server
```

---

## Docker部署

### 构建镜像

```bash
# 构建Docker镜像
docker build -t rust-web-server:latest .

# 查看镜像大小
docker images rust-web-server
```

### 运行容器

```bash
# 运行容器
docker run -d \
  --name rust-web \
  -p 3000:3000 \
  -e RUST_LOG=info \
  rust-web-server:latest

# 查看日志
docker logs -f rust-web

# 停止容器
docker stop rust-web

# 删除容器
docker rm rust-web
```

### 使用Docker Compose

```bash
# 启动服务
docker-compose up -d

# 查看日志
docker-compose logs -f

# 停止服务
docker-compose down
```

---

## 云平台部署

### AWS部署

#### 使用EC2

```bash
# 1. 连接到EC2实例
ssh -i your-key.pem ec2-user@your-instance-ip

# 2. 安装Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env

# 3. 克隆项目并构建
git clone <repository-url>
cd rust-web-server
cargo build --release

# 4. 使用systemd管理服务
sudo nano /etc/systemd/system/rust-web.service
```

创建systemd服务文件：

```ini
[Unit]
Description=Rust Web Server
After=network.target

[Service]
Type=simple
User=ec2-user
WorkingDirectory=/home/ec2-user/rust-web-server
ExecStart=/home/ec2-user/rust-web-server/target/release/rust-web-server
Restart=always
Environment="RUST_LOG=info"

[Install]
WantedBy=multi-user.target
```

启动服务：

```bash
sudo systemctl daemon-reload
sudo systemctl enable rust-web
sudo systemctl start rust-web
sudo systemctl status rust-web
```

#### 使用ECS (Docker)

```bash
# 1. 登录到ECR
aws ecr get-login-password --region region | docker login --username AWS --password-stdin aws_account_id.dkr.ecr.region.amazonaws.com

# 2. 标记镜像
docker tag rust-web-server:latest aws_account_id.dkr.ecr.region.amazonaws.com/rust-web-server:latest

# 3. 推送镜像
docker push aws_account_id.dkr.ecr.region.amazonaws.com/rust-web-server:latest

# 4. 在ECS控制台创建任务定义和服务
```

### Azure部署

#### 使用Azure Container Instances

```bash
# 1. 登录Azure
az login

# 2. 创建资源组
az group create --name rust-web-rg --location eastus

# 3. 创建容器注册表
az acr create --resource-group rust-web-rg --name rustwebacr --sku Basic

# 4. 登录到ACR
az acr login --name rustwebacr

# 5. 标记并推送镜像
docker tag rust-web-server:latest rustwebacr.azurecr.io/rust-web-server:latest
docker push rustwebacr.azurecr.io/rust-web-server:latest

# 6. 创建容器实例
az container create \
  --resource-group rust-web-rg \
  --name rust-web \
  --image rustwebacr.azurecr.io/rust-web-server:latest \
  --dns-name-label rust-web-demo \
  --ports 3000
```

### Google Cloud Platform

#### 使用Cloud Run

```bash
# 1. 安装gcloud CLI并登录
gcloud auth login

# 2. 设置项目
gcloud config set project YOUR_PROJECT_ID

# 3. 构建并推送镜像到GCR
gcloud builds submit --tag gcr.io/YOUR_PROJECT_ID/rust-web-server

# 4. 部署到Cloud Run
gcloud run deploy rust-web-server \
  --image gcr.io/YOUR_PROJECT_ID/rust-web-server \
  --platform managed \
  --region us-central1 \
  --allow-unauthenticated \
  --port 3000
```

### Heroku部署

创建 `Procfile`：

```
web: ./target/release/rust-web-server
```

创建 `heroku.yml`：

```yaml
build:
  docker:
    web: Dockerfile
```

部署：

```bash
# 1. 登录Heroku
heroku login

# 2. 创建应用
heroku create your-app-name

# 3. 设置stack为container
heroku stack:set container

# 4. 推送代码
git push heroku main

# 5. 查看日志
heroku logs --tail
```

---

## 生产环境优化

### 1. 环境变量配置

创建 `.env` 文件：

```env
# 服务器配置
SERVER_HOST=0.0.0.0
SERVER_PORT=3000

# 日志级别
RUST_LOG=info

# 其他配置
MAX_CONNECTIONS=1000
REQUEST_TIMEOUT=30
```

### 2. 性能优化

编译时优化（`Cargo.toml`）：

```toml
[profile.release]
opt-level = 3           # 最高优化级别
lto = true             # 链接时优化
codegen-units = 1      # 减少并行代码生成以提高优化
strip = true           # 移除调试符号
panic = 'abort'        # panic时直接终止
```

### 3. 安全加固

#### 使用HTTPS

使用反向代理（Nginx）：

```nginx
server {
    listen 80;
    server_name your-domain.com;
    return 301 https://$server_name$request_uri;
}

server {
    listen 443 ssl http2;
    server_name your-domain.com;

    ssl_certificate /path/to/cert.pem;
    ssl_certificate_key /path/to/key.pem;

    location / {
        proxy_pass http://127.0.0.1:3000;
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
    }
}
```

#### 限流和防护

在Nginx配置中添加：

```nginx
# 限制请求速率
limit_req_zone $binary_remote_addr zone=mylimit:10m rate=10r/s;

server {
    # ...
    location / {
        limit_req zone=mylimit burst=20 nodelay;
        proxy_pass http://127.0.0.1:3000;
    }
}
```

### 4. 监控和日志

#### 添加健康检查

已在代码中实现 `/health` 端点。

#### 集成监控工具

使用Prometheus：

```yaml
# prometheus.yml
scrape_configs:
  - job_name: 'rust-web-server'
    static_configs:
      - targets: ['localhost:3000']
```

#### 日志聚合

使用ELK Stack或云服务：

```bash
# 将日志输出到文件
./rust-web-server 2>&1 | tee -a /var/log/rust-web.log
```

### 5. 备份和恢复

由于当前使用内存存储，生产环境应：

1. **集成数据库**：PostgreSQL、MySQL或MongoDB
2. **定期备份**：数据库自动备份
3. **灾难恢复计划**：多区域部署

---

## 故障排查

### 常见问题

#### 端口已被占用

```bash
# 查找占用端口的进程
lsof -i :3000  # Linux/Mac
netstat -ano | findstr :3000  # Windows

# 终止进程
kill -9 <PID>  # Linux/Mac
taskkill /PID <PID> /F  # Windows
```

#### 内存不足

```bash
# 查看内存使用
free -h  # Linux
top  # Linux/Mac

# 调整Docker内存限制
docker run -m 512m rust-web-server
```

#### 日志查看

```bash
# 开发环境
RUST_LOG=debug cargo run

# 生产环境
RUST_LOG=info ./target/release/rust-web-server

# Docker
docker logs -f <container-name>
```

---

## 性能测试

### 使用wrk进行压力测试

```bash
# 安装wrk
# Ubuntu: sudo apt install wrk
# Mac: brew install wrk

# 运行测试
wrk -t12 -c400 -d30s http://localhost:3000/health
```

### 使用Apache Bench

```bash
ab -n 10000 -c 100 http://localhost:3000/health
```

---

## 总结

选择合适的部署方式取决于：

- **小型项目/原型**：本地部署或Heroku
- **中型项目**：Docker + Cloud Run/AWS ECS
- **大型项目**：Kubernetes集群
- **预算有限**：VPS (DigitalOcean, Linode)
- **企业级**：AWS/Azure/GCP完整解决方案

记住在生产环境中：
- ✅ 使用HTTPS
- ✅ 实施监控和日志
- ✅ 定期备份数据
- ✅ 性能测试和优化
- ✅ 安全审计和更新

祝部署顺利！🚀

