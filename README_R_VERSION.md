# 📊 R 版本使用指南

## 🎯 R 版本特点

### ✅ **优势特性**
- 🔧 **快速原型开发** - 解释型语言，易于修改和调试
- 📦 **丰富的R生态** - 可利用R语言的所有包和统计功能
- 🎓 **学术研究友好** - 适合学术研究和教学环境
- 📈 **强大的数据处理** - 内置统计分析和数据可视化能力
- 🧪 **实验性开发** - 适合快速实验和算法验证

### ⚡ **快速启动**

```bash
# 进入R版本目录
cd R

# 确保R版本已安装
R --version

# 安装必要的R包（如果尚未安装）
Rscript -e "install.packages(c('optparse', 'httr', 'jsonlite', 'yaml', 'cli', 'crayon', 'base64enc', 'pdftools'), repos='https://cran.rstudio.com/')"

# 设置执行权限
chmod +x starlight.R

# 运行程序
./starlight.R

# 或者使用Rscript直接运行
Rscript starlight.R --help
```

### 🔧 **环境设置**

#### 1. 创建配置文件

```bash
# 在项目根目录创建.env文件
cat > .env << EOF
# OpenAI配置
OPENAI_API_KEY=sk-your-openai-api-key

# DeepSeek配置
DEEPSEEK_API_KEY=sk-your-deepseek-api-key

# 嵌入配置
EMBEDDING_URL=https://api.siliconflow.cn/v1/embeddings
EMBEDDING_API_KEY=sk-your-embedding-api-key

# 图像生成配置
IMAGEGEN_BASE_URL=https://api-inference.modelscope.cn/
IMAGEGEN_API_KEY=your-imagegen-api-key
EOF
```

#### 2. 验证安装

```bash
# 检查R包是否正确安装
Rscript -e "
packages <- c('optparse', 'httr', 'jsonlite', 'yaml', 'cli', 'crayon', 'base64enc', 'pdftools')
missing <- packages[!packages %in% installed.packages()[,'Package']]
if(length(missing) > 0) {
  cat('缺少以下R包:', paste(missing, collapse=', '), '\n')
  cat('请运行: install.packages(c(', paste(paste0('\"', missing, '\"'), collapse=', '), '))\n')
} else {
  cat('所有R包已正确安装 ✓\n')
}
"
```

### 🎮 **基本使用**

#### 命令行参数

```bash
# 显示帮助信息
./starlight.R --help

# 单次提问模式
./starlight.R -q "什么是人工智能？"

# 指定供应商和模型
./starlight.R -p openai -m gpt-4o -q "解释量子计算"

# 调试模式
./starlight.R -d

# 恢复上次会话
./starlight.R -r

# 交互模式
./starlight.R
```

#### 交互模式命令

在交互模式中，可以使用以下命令：

```bash
💬 You: /help                    # 显示所有可用命令
💬 You: /new                     # 创建新会话
💬 You: /sessions                # 列出所有会话
💬 You: /switch 1               # 切换到会话1
💬 You: /delete 2               # 删除会话2
💬 You: /title "新的会话标题"     # 设置会话标题
💬 You: /addpdf document.pdf    # 添加PDF文档
💬 You: /listpdf                # 列出所有PDF
💬 You: /image cat.jpg          # 发送图片
💬 You: /generate "一只猫"       # 生成AI图像
💬 You: /debug                  # 切换调试模式
💬 You: /status                 # 显示系统状态
💬 You: /quit                   # 退出程序
```

### 📚 **高级功能**

#### RAG文档检索

```bash
# 添加PDF文档到RAG系统
./starlight.R -p openai -q "/addpdf research_paper.pdf"

# 查看已加载的PDF
./starlight.R -p openai -q "/listpdf"

# 卸载PDF文档
./starlight.R -p openai -q "/unloadpdf research_paper.pdf"
```

#### 图像处理

```bash
# 发送本地图片
./starlight.R -p openai -q "/image /path/to/image.jpg"

# 发送网络图片
./starlight.R -p openai -q "/image https://example.com/image.jpg"

# 查看图片信息
./starlight.R -p openai -q "/imageinfo"

# 设置图片目录
./starlight.R -p openai -q "/imagedir /path/to/images"
```

#### AI图像生成

```bash
# 生成图像
./starlight.R -p openai -q "/generate '一只可爱的小猫'"

# 查看生成的图像
./starlight.R -p openai -q "/images"
```

#### 会话管理

```bash
# 查看所有会话
./starlight.R -p openai -q "/sessions"

# 切换到特定会话
./starlight.R -p openai -q "/switch 3"

# 导出当前会话
./starlight.R -p openai -q "/export my_session.json"

# 清空当前对话上下文
./starlight.R -p openai -q "/clean"
```

### 🔧 **配置选项**

R版本使用YAML格式的配置文件，支持环境变量扩展：

```yaml
# .env文件内容示例
openai:
  baseurl: "https://api.openai.com/v1/chat/completions"
  api_key: "${OPENAI_API_KEY}"
  model: "gpt-4o"

deepseek:
  baseurl: "https://api.deepseek.com/v1/chat/completions"
  api_key: "${DEEPSEEK_API_KEY}"
  model: "deepseek-chat"

embedding:
  url: "${EMBEDDING_URL}"
  model: "BAAI/bge-m3"
  api_key: "${EMBEDDING_API_KEY}"

imagegen:
  base_url: "${IMAGEGEN_BASE_URL}"
  model: "Tongyi-MAI/Z-Image-Turbo"
  api_key: "${IMAGEGEN_API_KEY}"
  timeout: 300
  poll_interval: 5
```

### 🐛 **故障排除**

#### 常见问题

1. **R包安装失败**
```bash
# 更换CRAN镜像
Rscript -e "install.packages('package_name', repos='https://mirrors.tuna.tsinghua.edu.cn/CRAN/')"
```

2. **权限问题**
```bash
# 确保脚本有执行权限
chmod +x starlight.R

# 检查文件所有者
ls -la starlight.R
```

3. **环境变量未生效**
```bash
# 重新加载环境变量
source ~/.bashrc  # 或 ~/.zshrc

# 验证环境变量
echo $OPENAI_API_KEY
```

4. **依赖包版本问题**
```bash
# 更新R包
Rscript -e "update.packages(ask = FALSE)"
```

### 📈 **性能优化**

#### 内存管理
```bash
# 使用更轻量的模型
./starlight.R -p deepseek -m deepseek-chat

# 启用历史压缩
./starlight.R -p openai -q "/setmemory 1 '系统提示词'"
```

#### 响应速度
```bash
# 使用本地模型（如果有Ollama）
./starlight.R -p ollama -m llama3:8b
```

### 🔗 **与其他工具集成**

#### 与R数据分析集成

```r
# 在R中调用Starlight CLI
system("./starlight.R -q '解释这个数据的统计特征'")

# 或者使用R的system2函数获取JSON响应
result <- system2("./starlight.R", args = c("-q", "分析数据趋势", "-p", "openai"), stdout = TRUE)
```

#### 与Jupyter Notebook集成

```python
# 在Python中调用R版本
import subprocess
import json

def call_starlight(query, provider="openai"):
    result = subprocess.run(
        ["./R/starlight.R", "-q", query, "-p", provider],
        capture_output=True, text=True
    )
    return result.stdout
```

### 🚀 **从R版本迁移到Rust版本**

如果您想要获得更好的性能，可以参考迁移指南：

```bash
# 查看迁移指南
cat ../starlight-rust-minimal/MIGRATION_GUIDE.md

# 会话文件完全兼容，无需转换
ls chat_logs/
```

### 📊 **版本对比**

| 特性 | R版本 | Rust版本 |
|------|-------|----------|
| 开发速度 | ⚡⚡⚡ 快 | ⚡ 中等 |
| 运行性能 | 🐌 较慢 | 🚀⚡⚡ 极快 |
| 内存使用 | 💾💾 高 | 💾 低 |
| 调试便利 | 🔧🔧🔧 极佳 | 🔧🔧 良好 |
| 部署难度 | 📦📦 依赖R运行时 | 📦 单文件 |
| 代码体积 | 📄 小 | 📄 较大 |

### 💡 **最佳实践**

1. **开发阶段**: 使用R版本进行快速原型开发
2. **测试阶段**: 利用R版本丰富的调试工具
3. **生产部署**: 迁移到Rust版本获得更好性能
4. **学术研究**: 两个版本都可以，根据具体需求选择

### 🆘 **获取帮助**

- 查看完整文档: `./starlight.R --help`
- 交互模式帮助: `/help`
- 调试模式: `-d` 参数
- 项目Issues: [GitHub Issues](https://github.com/your-repo/issues)

---

**📊 R版本为您提供灵活的开发体验，快速原型验证！**

**Made with ❤️ in R**
