# Markdown Tools — OpenIDEA 插件

从编辑器右键菜单为 Markdown 标题添加或移除大纲编号，是 `me` 分支中 `src/features/viewers/markdown/numbering.ts` 的插件化实现。

## 安装

从本仓库 [Releases](../../releases) 下载 `markdown-tools-<版本>.oiplugin`，在 OpenIDEA 中选择 Settings › Plugins › _Install Plugin from Package File…_ 打开该文件并批准 `editor.read` / `editor.write` 权限即可（未签名包会显示提示，确认后安装）。当前版本 `0.1.0`，要求 OpenIDEA 插件 API `1.26` 及以上。

## 功能

- **Number Headings（标题编号）**：为 ATX 标题加上 `1.`、`1.1`、`1.1.1` 形式的大纲编号，从一级标题开始（可用 `number_headings(text, from_level)` 指定起始层级）。
- **Remove Heading Numbers（移除标题编号）**：移除本插件写出的大纲编号，与编号操作互为往返。

两条命令位于 `Markdown` 分类，右键菜单项仅在 `editorLangId == markdown` 时出现，可在 Search Everywhere / Keymap 中按名称搜索和绑定快捷键。

行为细节（与原实现一致）：

- **幂等**：重复执行「标题编号」不会叠加编号；已存在的旧编号会被重算后的新编号替换。
- **只动自己的编号**：识别 `1. `、`1.2 `、`1.2.3. ` 加空白这类前缀；`# 2024 plan` 这类本身就是数字的标题不会被「移除标题编号」误删。
- **跳过围栏与 front matter**：```` ``` ```` / `~~~` 代码块内部和开头的 `---` front matter 区域不处理；`#hash`、缩进 4 空格的 `# indented` 等非 ATX 标题不处理。
- **单次撤销**：把整篇文档的变化压缩为一个最小替换区间，通过 `apply_edits` 一次提交；内容未变时不提交编辑。格式化仍由 Reformat Code（Prettier）负责，本插件只改写标题前缀。

## 插件 API 映射

| 原实现（`me` 分支） | 本插件 |
| --- | --- |
| `src/features/viewers/markdown/numbering.ts` | `src/numbering.rs` |
| `registerActions` + `when: "textEditorActive && editorLangId == markdown"` | `[[contributes.commands]]` 两条 |
| `registerMenuGroup` 的两条 `editor` 菜单项 | `[[contributes.menus]] menu = "editor.context"`，`when = "editorLangId == markdown"` |
| `e.view.dispatch({ changes, ... })` | `editor.document()` + `editor.apply_edits(version, &[TextEdit])` |
| `src/platform/locales/text/zh.json` 两条中文 | `locales/zh-CN.json` |

权限只声明 `editor.read` 与 `editor.write`，没有进程、文件系统或网络访问；不需要平台相关的解释器授权，也不涉及 hash pin。

### UTF-16 坐标

OpenIDEA 的 IPC 坐标是 0-based 行 + **UTF-16 列**，而 Rust 的 `str` 是 UTF-8 字节。`src/numbering.rs` 的 `replacement()` 按 Unicode 字符对齐求公共前后缀，再换算成 UTF-16 偏移，并用 SDK 的 `openidea_plugin::text::position_utf16` 转成 `Range`，避免切在代理对中间；`text_edit()` 产生的单个 `TextEdit` 可直接交给 `apply_edits`。

### 与原实现的细微差别

- 插件 `ctx.editor()` 不暴露 `readOnly` / `virtual` 标志；在只读或虚拟文档上执行时 `apply_edits` 会返回错误，由 IDE 显示失败提示（原实现是静默跳过）。
- 原实现在 CRLF 文档上会因正则 `(.*)` 不匹配 `\r` 而丢掉行尾 `\r`；本插件保留原始行尾，不改写换行符。

## 构建与安装

```bash
cd /Users/yize/projects/markdown-tools
rustup target add wasm32-wasip2
openidea-plugin build
openidea-plugin link
```

然后在 IDE 的 Settings › Plugins 点 Reload；或在 Settings › Plugins 里从磁盘安装整个插件目录。构建通过 `openidea-plugin check` 校验清单与组件。

`Cargo.toml` 依赖与插件 API `1.26` 对应的 SDK tag：

```toml
openidea-plugin = { git = "https://github.com/yizems/openidea.git", tag = "v0.1.62.2" }
```

## 验证

```bash
cargo test
```

测试覆盖原 `numbering.test.ts` 的全部场景（多级编号、幂等、旧编号替换、普通数字标题、围栏与 front matter、起始层级、往返移除等），并额外验证非 ASCII 标题与 emoji 的 UTF-16 列、以及跨行最小替换区间。
