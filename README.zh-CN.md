<p align="center">
  <img src="docs/assets/header.zh-CN.svg" alt="Claudock：一眼看清所有 Claude Code 会话，会话完成或需要你时立即通知" width="100%">
</p>

<h1 align="center">Claudock</h1>

<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.pt-BR.md">Português</a> ·
  <b>简体中文</b>
</p>

<p align="center">
  <b>电脑上的所有 Claude Code 会话，一目了然。</b><br>
  一款小巧的 Windows 托盘应用，列出你在各个终端中运行的 Claude Code 会话，覆盖所有账号和配置文件夹，Windows 与 WSL 均支持，并在会话完成或停下来向你提问时第一时间提醒你。
</p>

<p align="center">
  <a href="https://github.com/mathis-emaille/claudock/releases/latest">下载</a> ·
  <a href="#功能">功能</a> ·
  <a href="#从源码构建">构建</a> ·
  <a href="docs/">文档</a> ·
  <a href="#支持">支持</a>
</p>

<p align="center">
  <a href="https://github.com/mathis-emaille/claudock/releases/latest"><img src="https://img.shields.io/github/v/release/mathis-emaille/claudock?label=release" alt="Latest release"></a>
  <a href="https://github.com/mathis-emaille/claudock/releases"><img src="https://img.shields.io/github/downloads/mathis-emaille/claudock/total" alt="Downloads"></a>
  <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078D6?logo=windows&logoColor=white" alt="Windows 10 and 11">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-blue" alt="License AGPL-3.0"></a>
  <a href="https://paypal.me/MathisEma"><img src="https://img.shields.io/badge/PayPal-%E6%94%AF%E6%8C%81%E9%A1%B9%E7%9B%AE-00457C?logo=paypal&logoColor=white" alt="通过 PayPal 支持"></a>
</p>

---

## 功能

- **所有会话集中在一个列表**：运行中、等待你处理或已完成，显示会话标题、所在文件夹、处于该状态的时长，以及 Claude 最后一条回复的预览。
- **该提醒时才提醒**：会话完成时弹出系统原生通知（附带工作时长）；当 Claude 停下来提问、请求权限或等待计划批准时，通知会一直停留在屏幕上。提示音短促柔和，可以关闭。
- **Windows 与 WSL**：无论 Claude Code 运行在 Windows 还是任意 WSL 发行版中，都能自动找到会话，无需任何配置。
- **一键跳转终端**：点击会话即可将其 Windows Terminal 标签页切到前台。右键查看更多：复制恢复命令、打开文件夹或 VS Code、重命名、置顶、静音或隐藏。
- **任务栏小组件**：一条可放在任务栏上方、始终置顶的细条，或一张小卡片，鼠标悬停时展开显示详情。大小、位置、颜色和内容均可调整。
- **轻量且私密**：仅几 MB，无需账号，不上云。只读取 Claude Code 本来就写在你磁盘上的文件。自动更新。

## 安装

从[最新版本](https://github.com/mathis-emaille/claudock/releases/latest)下载 `Claudock_x.y.z_x64-setup.exe` 并运行。

系统要求：Windows 10 或 11，以及安装在 Windows 或 WSL 中的 [Claude Code](https://docs.claude.com/en/docs/claude-code)。应用会自动更新。支持英语、法语、西班牙语、德语、葡萄牙语和中文。

## 工作原理

Claude Code 为每个会话保存一个小型 JSON 文件，记录其状态（`busy`、`idle`、`waiting`...）。Claudock 读取它找到的每个配置文件夹中的这些文件，剔除进程已退出的会话，并监视状态变化以发送通知。不会向 Claude 发送任何内容，也从不修改 Claude Code 本身。

更多内容见 [`docs/architecture.md`](docs/architecture.md)。

## 从源码构建

```
src/          Interface (HTML, CSS and JavaScript, no build step)
src-tauri/    Desktop app (Tauri 2, Rust)
docs/         Technical documentation
```

系统要求（Windows）：Rust（MSVC 工具链）、Node 20+ 以及 Visual Studio C++ 生成工具。

```powershell
npm install
npm run dev       # development
npm run build     # NSIS installer
```

代码检查与项目结构：参见 [`docs/building.md`](docs/building.md) 和 [`docs/architecture.md`](docs/architecture.md)。

## 平台

| 系统 | 状态 |
|---|---|
| Windows 10 / 11，Windows 与 WSL 中的会话 | 已支持 |
| Linux | 会话列表和通知应可正常工作，尚未测试 |
| macOS | 暂不支持 |

## 常见问题

### Claudock 免费吗？

是的。Claudock 免费且开源（AGPL-3.0），无需账号，无需订阅。

### 它是 Anthropic 的官方工具吗？

不是。Claudock 是一个独立项目，与 Anthropic 无关。它只读取 Claude Code 写在你磁盘上的文件。

### 它能看到我输入的内容或 Claude 写的内容吗？

它会读取每个会话本地记录的末尾，用于显示标题和 Claude 最后一条回复的预览，且仅在你的电脑上进行。这些内容都不会离开你的 PC。

### 它能把哪些终端切到前台？

Windows Terminal，可精确到标签页。对于其他终端或 VS Code 集成终端中的会话，Claudock 会把对应的窗口切到前台。

### 会收集我的数据吗？

只有一个很小的使用统计请求，可以关闭。它只是让我知道这个应用是否真的有人在用。Claudock 每天发送两次应用版本、界面语言和安装时生成的随机 ID。不涉及你的会话、代码或账号，也不会存储任何 IP 地址。关闭方法：设置 > 系统 > 发送使用统计。

## 参与贡献

欢迎提交 issue 和 pull request。可以先阅读 [`docs/architecture.md`](docs/architecture.md) 了解代码结构。

## 支持

Claudock 免费且开源。如果它为你节省了时间，可以通过 [PayPal](https://paypal.me/MathisEma) 支持开发，或者给仓库点个 star。谢谢！

## 致谢

[Tauri](https://tauri.app) · [Claude Code](https://docs.claude.com/en/docs/claude-code)

## 许可证

Claudock 采用 [GNU AGPL-3.0](LICENSE) 许可证。你可以使用、修改和分享它。你分发的或作为网络服务运行的任何修改版本，都必须以相同许可证连同源代码一起发布。

Claudock 的名称和标志不在此许可证范围内。Claude 是 Anthropic 的商标。
