# 贡献指南

感谢你对本项目的兴趣！这是一个教学项目，欢迎任何形式的贡献。

## 如何贡献

### 报告Bug

如果你发现了bug，请创建一个Issue，包含：

- 问题描述
- 重现步骤
- 预期行为
- 实际行为
- 环境信息（操作系统、Rust版本等）

### 建议新功能

如果你有好的想法，请创建一个Issue说明：

- 功能描述
- 使用场景
- 可能的实现方式

### 提交代码

1. **Fork项目**

2. **创建分支**
   ```bash
   git checkout -b feature/your-feature-name
   ```

3. **编写代码**
   - 遵循Rust编码规范
   - 添加必要的注释
   - 编写测试用例

4. **运行检查**
   ```bash
   # 格式化
   cargo fmt
   
   # 代码检查
   cargo clippy
   
   # 运行测试
   cargo test
   ```

5. **提交更改**
   ```bash
   git add .
   git commit -m "feat: add your feature"
   ```

   提交信息格式：
   - `feat:` 新功能
   - `fix:` Bug修复
   - `docs:` 文档更新
   - `style:` 代码格式
   - `refactor:` 重构
   - `test:` 测试相关
   - `chore:` 构建/工具相关

6. **推送并创建PR**
   ```bash
   git push origin feature/your-feature-name
   ```

## 代码规范

- 使用 `cargo fmt` 格式化代码
- 使用 `cargo clippy` 检查代码质量
- 为公共API编写文档注释
- 为新功能添加测试
- 保持代码简洁易懂（这是教学项目）

## 测试

```bash
# 运行所有测试
cargo test

# 运行特定测试
cargo test test_name

# 查看测试输出
cargo test -- --nocapture
```

## 文档

- 使用中文编写注释和文档
- 公共API必须有文档注释
- 复杂逻辑需要解释性注释
- 更新相关的markdown文档

## 许可证

提交代码即表示你同意代码以MIT许可证发布。

---

感谢你的贡献！🎉

