# ⚡ Starlight CLI Rust 版本快速启动指南

## 🚀 5分钟快速上手

### 1. 编译项目

```bash
# 克隆仓库（如果还没有）
git clone <repository-url>
cd starlight

# 编译发布版本
cargo build --release

# 二进制文件位置
ls -la target/release/starlight
```

### 2. 配置环境变量

```bash
# 设置 API 密钥（在 ~/.bashrc 或 ~/.zshrc 中）
export OPENAI_API_KEY="sk-your-openai-key"
export DEEPSEEK_API_KEY="sk-your-deepseek-key"

# 重新加载环境变量
source ~/.bashrc  # 或 source ~/.zshrc
```

### 3. 创建配置文件

```bash
# 复制示例配置
cp config.example.yaml config.yaml

# 编辑配置文件（可选，大部分设置已经合理）
nano config.yaml
```

### 4. 开始使用

```bash
# 显示帮助
./target/release/starlight --help

# Mock 模式测试（无需 API 密钥）
./target/release/starlight -p mock -q "Hello World"

# 真实 AI 对话
./target/release/starlight -p openai -q "解释量子计算"

# 交互模式
./target/release/starlight
```

## 🎯 基本使用示例

### 单次提问

```bash
# 基础提问
./starlight -q "什么是人工智能？"

# 指定供应商
./starlight -p deepseek -q "Rust 有什么优势？"

# 指定模型
./starlight -p openai -m gpt-4o -q "写一个 Hello World 程序"
```

### 交互模式

```bash
# 启动交互模式
./starlight

# 交互模式中可用的命令示例：
💬 You: /help                    # 显示所有命令
💬 You: /new                     # 创建新会话
💬 You: /sessions                # 列出所有会话
💬 You: /addpdf document.pdf     # 添加 PDF 文档
💬 You: /generate "一只可爱的猫"  # 生成 AI 图像
💬 You: /quit                    # 退出程序
```

### 恢复会话

```bash
# 恢复上次会话
./starlight -r

# 恢复指定会话
./starlight -r -c path/to/session.json
```

## 🛠️ 常用命令速查

### 会话管理
- `/new` - 新建会话
- `/sessions` - 列出会话
- `/switch <id>` - 切换会话
- `/delete <id>` - 删除会话
- `/title <标题>` - 设置标题

### RAG 功能
- `/addpdf <文件>` - 添加 PDF
- `/listpdf` - 列出 PDF
- `/unloadpdf <文件>` - 移除 PDF

### 图像功能
- `/image <文件>` - 发送图像
- `/generate <描述>` - 生成图像
- `/images` - 查看生成历史
- `/imagedir` - 图像目录

### 系统功能
- `/config` - 查看配置
- `/debug` - 调试模式
- `/status` - 系统状态
- `/help` - 完整帮助

## 🎨 终端美化效果

Rust 版本提供专业的终端体验：

```
🚀 Starlight CLI v3.0.0 (Rust Edition)
────────────────────────────────────────────────────────────
✓ Welcome to Starlight CLI - A powerful terminal AI assistant
✓ Current Session: Chat Session
✓ Provider: openai | Model: gpt-4o
✓ Mode: Interactive Chat
────────────────────────────────────────────────────────────
💡 Type '/help' for available commands or start chatting!
```

## 📁 文件结构

```
starlight/
├── Cargo.toml               # Rust 项目配置
├── src/                     # Rust 源代码
├── tests/                   # 自动化测试套件
├── config.example.yaml      # 完整配置示例
├── config.yaml              # 示例/默认配置（可按需复制并改为本地配置）
└── target/release/starlight # 编译后的程序
```

## 🔧 故障排除

### 问题：找不到配置文件
```bash
# 解决方案：指定配置文件路径
./starlight --config-dir /path/to/config
```

### 问题：环境变量未生效
```bash
# 检查环境变量
echo $OPENAI_API_KEY

# 重新加载
source ~/.bashrc
```

### 问题：编译失败
```bash
# 更新 Rust 工具链
rustup update

# 清理重新编译
cargo clean && cargo build --release
```

## 📊 性能对比

| 功能 | R 版本 | Rust 版本 |
|------|--------|-----------|
| 启动速度 | ~2秒 | ~0.1秒 |
| 内存使用 | ~50MB | ~10MB |
| 响应延迟 | ~200ms | ~50ms |
| 二进制大小 | 依赖 R | ~8MB 静态 |

## 🎉 开始探索

现在您已经准备好使用 Starlight CLI Rust 版本了！

1. **体验基础功能**：尝试各种命令
2. **探索高级功能**：RAG、图像生成等
3. **配置自定义**：调整配置以适应需求
4. **查看完整文档**：阅读 README.md 了解更多

---

**🚀 享受极速的 AI 助手体验！**

有问题？查看 [完整文档](README.md) 或 [迁移指南](MIGRATION_GUIDE.md)
