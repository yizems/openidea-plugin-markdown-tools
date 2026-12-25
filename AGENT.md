# Markdown Tools 插件发版流程

用户说「发布新版本」时，按以下顺序完成全部步骤（GitHub Release 与安装包上传都不可省略）。

仓库：`yizems/openidea-plugin-markdown-tools`（public）；插件 id：`markdown-tools`；安装包名固定为 `markdown-tools-X.Y.Z.oiplugin`（按插件 id 而非仓库名）。当前版本 `0.1.0`。

## 1. 升级版本

假设新版本为 `X.Y.Z`：

- `Cargo.toml`：`[package].version`
- `plugin.toml`：顶层 `version`
- `README.md`：「安装」一节中的 `当前版本`
- `Cargo.lock` 已在 `.gitignore` 中，不入库

若同步升级了插件 API，还要一起改 `plugin.toml` 的 `engines.openidea` 与 `Cargo.toml` 中 `openidea-plugin` 的 git tag（当前 `v0.1.62.2`，对应 API `1.26`）。

## 2. 中英文与清单自查

英文直接使用 `plugin.toml` / `settings.json` 中的源文本（不需要 `en-US.json`），`locales/zh-CN.json` 负责「英文源文本 → 中文」映射；专有名词（如 `Markdown`、IDE 名称）保持原文即可。发版前确认：

- 所有新增命令、菜单、设置、权限说明的英文源串都有对应中文条目，且 `zh-CN.json` 无多余 key
- `openidea-plugin check .` 通过

## 3. 校验与构建

需要 Rust 目标 `wasm32-wasip2`；`openidea-plugin` CLI 来自同级的 OpenIDEA 仓库（在 OpenIDEA 仓库目录下执行 `cargo build --bin openidea-plugin`）：

```bash
cargo fmt --check
cargo test
cargo build --release --target wasm32-wasip2
cp target/wasm32-wasip2/release/openidea_plugin_markdown_tools.wasm dist/plugin.wasm
openidea-plugin check .
```

## 4. 打包插件

`dist/`、`*.oiplugin`、`Cargo.lock` 在 `.gitignore` 中，只作为本地产物与发布附件。用官方 CLI 打包，产物文件名由 `plugin.toml` 的 id 与版本号决定：

```bash
openidea-plugin pack .
openidea-plugin check markdown-tools-X.Y.Z.oiplugin
```

包内应包含 `README.md`、`dist/plugin.wasm`、`locales/zh-CN.json`、`plugin.toml` 四项。未签名包可直接从磁盘安装（安装页会提示未签名）；若要进官方市场或免提示，需 `keygen` 后带 `--key --publisher` 打包并注册 publisher key。

## 5. 提交与推送

代码改动与版本升级分两个提交（若没有待提交的代码改动则只做发布提交）：

```bash
git add <改动文件>
git commit -m "<改动说明>"
git add Cargo.toml plugin.toml README.md
git commit -m "Release vX.Y.Z"
git push origin main
```

macOS / Windows 上若网络需要代理，先按本机环境设置 `HTTP_PROXY` / `HTTPS_PROXY` 环境变量，再执行 `git push origin main`（`gh` 同理）。

## 6. 创建 GitHub Release

标题 `Markdown Tools vX.Y.Z`，标签 `vX.Y.Z`，release notes 用中文写「改动内容 + 安装说明」，附件为 `markdown-tools-X.Y.Z.oiplugin`：

```bash
gh release create vX.Y.Z --title "Markdown Tools vX.Y.Z" --notes "<中文说明>" \
  markdown-tools-X.Y.Z.oiplugin
```

发布后验证直链可下载且包体有效：

```bash
curl -sL -o /tmp/check.oiplugin \
  https://github.com/yizems/openidea-plugin-markdown-tools/releases/download/vX.Y.Z/markdown-tools-X.Y.Z.oiplugin
openidea-plugin check /tmp/check.oiplugin
```

用户安装方式：下载 `.oiplugin` → Settings › Plugins › _Install Plugin from Package File…_ → 打开并批准 `editor.read` / `editor.write`。
