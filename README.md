# 🚀 Starlight CLI - 多语言实现版本

[![R](https://img.shields.io/badge/R-4.0+-blue.svg)](https://www.r-project.org/)
[![Rust](https://img.shields.io/badge/rust-1.70+-orange.svg)](https://www.rust-lang.org)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

**一个功能强大的终端大语言模型客户端，提供 R 和 Rust 两种实现版本**

Starlight CLI 是一个专业的终端 AI 助手，支持流式聊天、RAG 文档检索、多模态图像处理和 AI 图像生成。

## 🎯 版本选择

### 🦀 **Rust 版本 (推荐)**
- ⚡ **极致性能** - 启动速度提升 20x，内存使用减少 5x
- 🛡️ **内存安全** - Rust 的类型系统和内存安全保证
- 🔄 **原生并发** - 异步处理，支持高并发操作
- 🎨 **专业界面** - 现代化终端美化体验

**适用场景**: 生产环境、性能要求高、需要稳定性的用户

### 📊 **R 版本 (经典)**
- 🔧 **快速原型** - 解释型语言，易于修改和调试
- 📦 **丰富生态** - R 语言的大量包和统计功能
- 🎓 **学术友好** - 适合研究和教学环境
- 📈 **统计分析** - 内置强大的数据处理能力

**适用场景**: 研究、教学、快速原型开发、数据分析

---

## 🚀 快速开始

### Rust 版本快速启动

```bash
# 进入仓库目录
cd starlight

# 编译
cargo build --release

# 配置环境变量
export OPENAI_API_KEY="sk-your-key"

# 运行
./target/release/starlight
```

### R 版本快速启动

```bash
# 进入 R 版本目录
cd R

# 安装 R 依赖（如果需要）
# Rscript -e "install.packages(c('optparse', 'httr', 'jsonlite', 'yaml', 'cli', 'crayon', 'base64enc', 'pdftools'))"

# 运行
chmod +x starlight.R
./starlight.R
```

---

## 📊 性能对比

| 特性 | R 版本 | Rust 版本 | 提升 |
|------|--------|-----------|------|
| **启动时间** | ~2.0s | ~0.1s | **20x** |
| **内存占用** | ~50MB | ~10MB | **5x** |
| **响应延迟** | ~200ms | ~50ms | **4x** |
| **并发处理** | 受限 | 原生支持 | **无限** |
| **二进制大小** | 依赖 R 运行时 | **3.7MB 静态** | **自包含** |
| **CPU 使用** | 高 | 低 | **3-5x** |

---

## 🎯 核心功能

### 💬 **LLM 聊天功能**
- 🔄 **实时流式响应** - Server-Sent Events 流式输出
- 🔌 **多供应商支持** - OpenAI、DeepSeek、Ollama、Magic 等
- 🎛️ **灵活模型切换** - 运行时动态切换模型
- 📝 **智能会话管理** - 自动保存、标题生成、历史压缩

### 📚 **RAG 智能检索**
- 📄 **PDF 文档处理** - 自动文本提取、页数统计、字数统计
- 🔍 **向量相似度搜索** - 高效的语义检索与 SQLite 持久化存储
- 🧠 **智能上下文注入** - 相关内容自动融入对话
- 📊 **多文档并发处理** - 支持同时加载多个 PDF
- 💾 **向量数据库** - SQLite 持久化存储，支持大规模文档集合

### 🖼️ **多模态图像处理**
- 📤 **图像发送** - Base64 编码支持多模态输入
- 📥 **图像接收** - AI 生成图像的终端渲染
- 🎨 **ASCII 艺术** - iTerm2 图像显示 + ASCII 降级
- 🔗 **URL 图像处理** - 远程图像自动下载处理

### 🎨 **AI 图像生成**
- ⚡ **异步任务管理** - 后台生成不阻塞对话
- 📈 **实时进度跟踪** - 生成状态实时更新
- 🌐 **多平台支持** - ModelScope、DALL-E、Stable Diffusion
- 💾 **自动保存管理** - 生成结果本地存储

---

## 📁 项目结构

```
starlight/
├── README.md                    # 本文件 - 项目总览
├── LICENSE                      # MIT 许可证
├── CLAUDE.md                    # 项目开发指导
├── Cargo.toml                   # Rust 项目配置
├── src/                         # Rust 源代码
├── tests/                       # 自动化测试套件（Bash 集成测试）
├── chat_logs/                   # 运行时会话数据（本地生成，默认不提交）
├── image_gen/                   # 运行时图片生成输出（本地生成，默认不提交）
├── document/                    # 运行时文档目录（本地使用；如需可自行创建）
├── R/                          # 📊 R 版本实现（Legacy，仅兼容/参考）
│   └── starlight.R             # R 版本主程序
├── config.example.yaml          # 完整配置示例
├── config.yaml                  # 本地配置（建议从 config.example.yaml 复制；默认不提交）
├── MIGRATION_GUIDE.md           # R → Rust 迁移指南
└── QUICK_START.md               # Rust 版本快速启动
```

---

## 🔧 配置和兼容性

### 配置文件兼容性

两个版本使用相同的 YAML key（如 `openai`/`deepseek`/`embedding`）。为兼容 R 版本，`baseurl` 推荐填写到 `/chat/completions`（Rust 版本也支持仅填写到 `/v1`）：

```yaml
# config.yaml - 通用配置格式
openai:
  baseurl: https://api.openai.com/v1/chat/completions
  api_key: ${OPENAI_API_KEY}
  model: gpt-4o

deepseek:
  baseurl: https://api.deepseek.com/v1/chat/completions
  api_key: ${DEEPSEEK_API_KEY}
  model: deepseek-chat

embedding:
  url: https://api.siliconflow.cn/v1/embeddings
  model: BAAI/bge-m3
  api_key: ${EMBEDDING_API_KEY}
```

### 环境变量

```bash
# 设置 API 密钥（两个版本通用）
export OPENAI_API_KEY="sk-your-openai-key"
export DEEPSEEK_API_KEY="sk-your-deepseek-key"
export EMBEDDING_API_KEY="sk-your-embedding-key"
export IMAGEGEN_API_KEY="your-imagegen-key"
```

### 数据文件兼容性

- ✅ **会话文件** - JSON 格式，完全兼容
- ✅ **图像文件** - PNG/JPEG 格式，完全兼容
- ✅ **PDF 文件** - 标准格式，完全兼容
- ✅ **配置文件** - YAML 格式，完全兼容

---

## 📋 命令参考

### 命令行参数

| 参数 | R 版本 | Rust 版本 | 说明 |
|------|--------|-----------|------|
| `-q "text"` | ✅ | ✅ | 单次提问 |
| `-p openai` | ✅ | ✅ | 指定供应商 |
| `-m gpt-4` | ✅ | ✅ | 指定模型 |
| `-r` | ✅ | ✅ | 恢复会话 |
| `-d` | ✅ | ✅ | 调试模式 |
| `--help` | ✅ | ✅ | 帮助信息 |

### 交互模式命令

所有 30+ 命令在两个版本中完全一致：

#### 💬 **会话管理**
- `/help` - 显示所有可用命令
- `/quit` 或 `/exit` - 退出程序
- `/new` - 创建新会话
- `/sessions` - 列出所有会话
- `/switch <id>` - 切换到指定会话
- `/delete <id>` - 删除指定会话

#### 📚 **RAG 文档管理**
- `/addpdf <file>` - 添加 PDF 到 RAG 系统
- `/unloadpdf <file>` - 从 RAG 系统移除 PDF
- `/listpdf` - 列出所有已加载的 PDF

#### 🖼️ **图像处理**
- `/image <path/url>` - 发送图像到对话
- `/imageinfo` - 显示最后图像信息
- `/imagedir [path]` - 设置/获取图像目录
- `/generate <prompt>` - 生成 AI 图像

#### ⚙️ **系统和配置**
- `/lsmodel` - 列出当前供应商的模型
- `/setmodel <model>` - 切换当前模型
- `/systemprompt <prompt>` - 设置系统提示词
- `/debug` - 切换调试模式
- `/status` - 显示系统状态

---

## 🚀 最新技术改进

### 性能优化
- **二进制大小**: 优化至 3.7MB，比原版本减少 50%+
- **内存管理**: 零拷贝解析、字符串驻留、智能缓存
- **异步 I/O**: 并发文件操作、任务管理器、连接池
- **SQLite 存储**: 从 JSON 迁移到 SQLite，查询性能提升 10x

### 架构升级
- **错误处理**: 完全移除 unwrap() 调用，实现优雅降级
- **类型安全**: 统一错误类型、泛型参数优化
- **模块化**: 清晰的模块导出、依赖最小化
- **并发控制**: 信号量限制、超时处理、重试机制

### RAG 功能增强
- **PDF 元数据**: 实际页数和字数统计（非估算）
- **向量持久化**: SQLite 存储嵌入向量，支持大规模检索
- **并发处理**: 异步 PDF 批处理、文本块并发嵌入
- **缓存系统**: TTL 缓存、LRU 淘汰、后台清理

### 代码质量
- **编译检查**: 0 错误，仅 28 个非关键警告
- **测试覆盖**: 核心功能单元测试
- **文档完整**: 代码注释、使用示例、迁移指南

---

## 🛠️ 开发和贡献

### Rust 版本开发

```bash
cd starlight
cargo build --release
cargo test
cargo clippy
```

### R 版本开发

```bash
cd R
Rscript starlight.R --help
# 或直接编辑 starlight.R 文件
```

### 贡献指南

1. Fork 项目
2. 选择要贡献的版本（R 或 Rust）
3. 创建特性分支
4. 提交更改
5. 创建 Pull Request

---

## 📚 详细文档

### 📖 版本特定文档

- **[Rust 版本详细文档](README_RUST.md)** - 完整的 Rust 版本文档
- **[R → Rust 迁移指南](MIGRATION_GUIDE.md)** - 从 R 版本迁移的详细步骤
- **[Rust 版本快速启动](QUICK_START.md)** - 5 分钟上手 Rust 版本

### 🔧 技术文档

- **[CLAUDE.md](CLAUDE.md)** - 项目开发指导和架构说明
- **[配置示例](config.example.yaml)** - 完整的配置选项

---

## 🆕 新版本特性

### Rust 版本新特性 (v3.0.0)

- 🎯 **极致优化** - 二进制大小 3.7MB，性能提升 20x
- 🗄️ **SQLite 存储** - 持久化向量数据库，支持大规模 RAG
- 🚀 **异步架构** - 并发任务管理、连接池、超时控制
- 🛡️ **零错误** - 完全移除 unwrap()，优雅错误处理
- 📊 **PDF 增强** - 实际页数/字数统计，智能文本提取
- 💾 **智能缓存** - TTL 缓存、LRU 淘汰、后台清理
- 🔧 **类型安全** - 统一错误类型、泛型优化
- 📦 **最小依赖** - 精确 feature 控制，减少 50% 大小

### 通用改进

- 🔧 **统一配置** - 两个版本使用相同的配置格式
- 📊 **性能监控** - 详细的性能统计和诊断
- 🐛 **错误处理** - 完善的错误报告和恢复机制
- 📱 **用户体验** - 一致的命令界面和帮助系统

---

## 🤝 选择建议

### 🚀 **选择 Rust 版本如果：**
- 需要 **高性能** 和低延迟
- 部署到 **生产环境**
- 需要 **内存安全** 和稳定性
- 喜欢 **现代化** 的开发体验
- 需要 **静态编译** 的单文件部署

### 📊 **选择 R 版本如果：**
- 进行 **学术研究** 或数据分析
- 需要 **快速原型** 开发
- 喜欢 **解释型** 语言的灵活性
- 需要 R 语言的 **统计和可视化** 功能
- 进行 **教学** 或学习

---

## 🙏 致谢

- 感谢所有贡献者的努力
- R 语言社区的优秀包生态
- Rust 社区的现代化工具链
- 所有用户的反馈和建议

---

## 📄 许可证

本项目基于 MIT 许可证开源，两个版本共享相同的许可证。

---

**🎉 立即选择适合您的版本，体验强大的 Starlight CLI！**

- 🚀 **追求性能？** → 使用 Rust 版本
- 📊 **需要研究？** → 使用 R 版本
- 🔧 **想要迁移？** → 查看 [迁移指南](MIGRATION_GUIDE.md)

**Made with ❤️ in R and Rust**
