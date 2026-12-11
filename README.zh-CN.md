[English](./README.md) | **中文**

# Recall

> 本地优先，搜索你机器上所有 AI 编程会话。

[![Recall](docs/recall.png)](https://asciinema.org/a/909453)

在 Claude Code、Codex 以及后续各种 CLI 之间跳转；Recall 将这些分散在本地的会话收进一个可搜索的索引，在可用时跟踪 token 用量，并把你送回原始 CLI。

## 安装

```bash
brew install samzong/tap/recall
```

## 用法

```bash
recall sync          # 增量同步（随时可安全运行）
recall               # 启动 TUI
recall usage         # 用量面板
recall export > recall-export.jsonl # 导出全部会话
recall import recall-export.jsonl --dry-run  # 预览导入
recall session list  # 为 agent/脚本列出会话
recall session share --id <session-id> --format json  # 发布选中的一个会话
recall session delete --id <session-id> --dry-run  # 预览安全删除会话
recall share list --format json  # 列出已发布的分享地址
recall share unpublish <share-id> --yes  # 下线一个公开页面
recall session trash list  # 查看回收站
recall session trash restore <entry>  # 恢复会话
recall session trash empty --yes  # 清空回收站
recall info  # 索引统计与 worker 状态
```

### 终端中的 Agent 图标

Recall 发行包自带 `fonts/OminiSymbols-Regular.ttf`，默认在检测到已安装 `OminiSymbols` 或 `CascadiaOmini` 时渲染 Agent 品牌图标（`U+E1A0`–`U+E1CA`，含 Droid 图标 `U+E1BB`）；若本机尚未安装该字体，首次启动会自动将随附的 `OminiSymbols-Regular.ttf` 安装到用户字体目录，并在当前会话自动优雅降级为纯 Unicode 图标（避免 Windows 11 系统图标截胡或方框乱码）。请在终端字体中配置 `Cascadia Code, OminiSymbols`（或单字体 `CascadiaOmini`）；也可显式设置 `RECALL_ICON_STYLE=omini`（例如远程 SSH 场景）、`RECALL_ICON_STYLE=nerd` 或 `RECALL_ICON_STYLE=plain`。

### 删除会话

`recall session delete` 会从 Recall 删除指定会话；当来源存在安全的原生删除方式时，也会同步删除对应 Agent 的原始会话。

```bash
recall session delete --id <session-id> --dry-run    # 仅预览
recall session delete --id <session-id>              # 移入回收站并安全删除原生数据
recall session delete --id <session-id> --permanent  # 永久删除原生数据
recall session delete --id <session-id> --index-only # 保留 Agent 数据，只删 Recall 索引
```

Codex 与 OpenCode 使用各自官方删除命令，从而保持它们自己的会话元数据一致。Claude Code、Pi、OMP、Antigravity、Gemini、Grok、Copilot CLI、Cline、DeepSeek Harness、Droid 与 Kimi Code 会使用经过验证的独立会话文件或目录。没有稳定原生删除 API 的共享数据库来源需要显式使用 `--index-only`；Recall 不会猜测性地修改这些数据库。

Droid 的原生删除**仅涉及本地文件**：校验 `~/.factory/sessions`（或
`DROID_SESSIONS_DIR`）中的会话 UUID 与 `session_start.id`，仅处理对应
`.jsonl`、`.settings.json`、`.settings.json.bak` 文件。重复、路径不可信
或不匹配时拒绝删除；建议先使用 `--dry-run` 预览。Droid 默认启用
`cloudSessionSync`，Factory 云端副本不会被 Recall 的本地删除功能清除，
仍可能在 Factory 中显示或被同步回来。

Windows 下默认回收备份位于已安装 `recall.exe` 同目录的 `trash` 目录；Scoop 包会通过 persist 在升级间保留该目录。也可使用 `RECALL_TRASH_DIR` 覆盖位置。其他平台仍回退到 Recall 数据目录。回收站条目包含完整 Recall 会话导出，可查看并恢复。TUI 中 `Ctrl+D` 将选中会话移入回收站，`Ctrl+Shift+D` 永久删除。导入的会话始终只删除 Recall 索引。

配合 Skill 使用时，**Recall** 是最佳方式。

```bash
recall skill install # 自动检测 agent 并安装 skills
```

## 支持

一个索引覆盖所有 AI 编程 CLI。同步一次，处处搜索，从上次停下的地方继续。

| 适配器          | 发现 | 全量索引 | 增量同步 | 语义搜索 | 导出 | 恢复 | 用量 |
| --------------- | :--: | :------: | :------: | :------: | :--: | :--: | :--: |
| Claude Code     |  ✅  |    ✅    |    ✅    |    ✅    |  ✅  |  ✅  |  ✅  |
| OpenCode        |  ✅  |    ✅    |    ✅    |    ✅    |  ✅  |  ✅  |  ✅  |
| Codex           |  ✅  |    ✅    |    ✅    |    ✅    |  ✅  |  ✅  |  ✅  |
| Pi              |  ✅  |    ✅    |    ✅    |    ✅    |  ✅  |  ✅  |  ✅  |
| OMP             |  ✅  |    ✅    |    ✅    |    ✅    |  ✅  |  ✅  |  ✅  |
| Antigravity     |  ✅  |    ✅    |    ✅    |    ✅    |  ✅  |  ✅  |      |
| Gemini          |  ✅  |    ✅    |    ✅    |    ✅    |  ✅  |  ✅  |  ✅  |
| Kiro            |  ✅  |    ✅    |    ✅    |    ✅    |  ✅  |  —   |      |
| Copilot         |  ✅  |    ✅    |    ✅    |    ✅    |  ✅  |  ✅  |  ✅  |
| Copilot Chat    |  ✅  |    ✅    |    ✅    |    ✅    |  ✅  |  —   |      |
| Cursor          |  ✅  |    ✅    |    ✅    |    ✅    |  ✅  |  —   |  ✅  |
| Cline           |  ✅  |    ✅    |    ✅    |    ✅    |  ✅  |  —   |      |
| Roo             |  ✅  |    ✅    |    ✅    |    ✅    |  ✅  |  —   |      |
| DeepSeek Harness |  ✅  |    ✅    |    ✅    |    ✅    |  ✅  |  —   |  ✅  |
| Grok            |  ✅  |    ✅    |    ✅    |    ✅    |  ✅  |  ✅  |  ✅  |
| Kimi Code       |  ✅  |    ✅    |    ✅    |    ✅    |  ✅  |  ✅  |  ✅  |
| Qwen Code       |  ✅  |    ✅    |    ✅    |    ✅    |  ✅  |  ✅  |  ✅  |
| Kilo Code       |  ✅  |    ✅    |    ✅    |    ✅    |  ✅  |  ✅  |  ✅  |
| Crush           |  ✅  |    ✅    |    ✅    |    ✅    |  ✅  |  ✅  |  ✅  |
| MiMo Code       |  ✅  |    ✅    |    ✅    |    ✅    |  ✅  |  ✅  |  ✅  |
| ZCode           |  ✅  |    ✅    |    ✅    |    ✅    |  ✅  |  ✅  |  ✅  |
| Goose           |  ✅  |    ✅    |    ✅    |    ✅    |  ✅  |  ✅  |  ✅  |
| Droid           |  ✅  |    ✅    |    ✅    |    ✅    |  ✅  |  ✅  |  ✅  |

## 致谢

- 感谢 [tokscale](https://github.com/junhoyeo/tokscale) 提供的用量面板参考与 token 统计行为。
- 感谢 [Ratatui](https://github.com/ratatui/ratatui) 与 [Crossterm](https://github.com/crossterm-rs/crossterm) 提供的终端 UI 基础。
- 感谢 [sqlite-vec](https://github.com/asg017/sqlite-vec) 与 SQLite FTS5，让本地文本与向量搜索保持嵌入式。
- 感谢 [Candle](https://github.com/huggingface/candle)、Hugging Face 与 [intfloat/multilingual-e5-small](https://huggingface.co/intfloat/multilingual-e5-small) 提供的本地语义嵌入。
- 感谢 [kitup](https://github.com/samzong/kitup) 提供的内置 agent skill 安装器。
- 感谢 [LINUX DO](https://linux.do/) 开源分享社区。

## 许可证

本项目采用 [MIT](LICENSE) 许可证。
