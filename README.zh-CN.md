# Volt for OpenIDEA

[English](https://github.com/wolftail/openidea-volt/blob/main/README.md) | **简体中文**

[![Build plugin](https://github.com/wolftail/openidea-volt/actions/workflows/build-plugin.yml/badge.svg)](https://github.com/wolftail/openidea-volt/actions/workflows/build-plugin.yml)

为 [OpenIDEA](https://openidea.sh) 提供 **Phalcon Volt** 模板语言支持。Volt 是 Phalcon 框架的 PHP 模板引擎，文件通常以 `.volt` 结尾，由 HTML 与 `{% 标签 %}`、`{{ 表达式 }}`、`{# 注释 #}` 组成。

这个插件用 Rust 编写、编译为沙箱化 WebAssembly 组件，通过 OpenIDEA 的 `syntax-provider`、`completion`、`hover`、`diagnostics` 和 `code-actions` 扩展点工作。

## 功能

### 语法高亮

- Volt 定界符、标签名、表达式、注释、字符串、数字、运算符、变量、属性、过滤器与函数调用。
- `<script>` 内的 JavaScript 和 `<style>` 内的 CSS 由插件自己的轻量词法器着色，包含带 Volt 表达式的脚本块。
- 周围的 HTML：标签名、属性名、属性值、HTML 注释。
- `{% verbatim %}…{% endverbatim %}` 内部不再按 Volt 解析（同时兼容旧式 `{% raw %}`）。
- 支持 `{%- … -%}` / `{{- … -}}` 空白控制写法。

### 编辑提示

- 输入 `{%` 后补全全部标签，包括结束标签（`endif`、`endfor` 等）。
- 输入 `|` 后补全 Phalcon 内置过滤器（`upper`、`default`、`escape`、`slice`、`striptags` 等）。
- 在表达式中补全 Volt 函数（`partial`、`content`、`dump`、`constant` 等）、常量与当前模板的变量。
- 变量来自 `{% set %}`、`{% for %}` 和 `{% macro %}` 参数。
- 悬停标签、过滤器和函数时显示中文说明和 Phalcon 文档链接。
- 通过 `contributes.snippets` 提供 `vif`、`vfor`、`vblock`、`vext`、`vinc`、`vset`、`vmacro`、`vcache`、`vswitch`、`vverb` 等实时模板。

### 结构视图与折叠

- 结构视图列出 `block` 与 `macro`，支持嵌套层级。
- 折叠成对标签（`if`/`endif`、`for`/`endfor`、`block`/`endblock`、`macro`/`endmacro`、`cache`/`endcache` 等）以及多行注释。

### 错误检查与快速修复

诊断会出现在编辑器的波浪线和 **问题** 工具窗口中：

| 检查 | 严重级别 | 说明 |
| --- | --- | --- |
| `volt-unclosed-tag` | Error | `{% if %}` 等标签缺少对应的 `{% endif %}`；提供“插入缺失结束标签”的快速修复 |
| `volt-unexpected-end-tag` | Error | 多余的结束标签，或结束标签与开始标签不匹配 |
| `volt-unexpected-tag` | Error / Warning | `{% else %}`、`{% elseif %}`、`{% case %}` 出现在错误的块中，或结束标签带参数（Error）；`break`/`continue` 出现在不兼容的块中（Warning） |
| `volt-unterminated-delimiter` | Error | `{%`、`{{`、`{#` 没有闭合 |
| `volt-unterminated-string` | Error | 字符串缺少结束引号 |
| `volt-unbalanced-bracket` | Error | 标签/表达式内的 `()`、`[]`、`{}` 不匹配 |
| `volt-missing-argument` | Error | `if`/`elseif`/`switch` 缺条件，`for` 缺 `in` 或遍历表达式，`include`/`extends` 缺模板名，`block`/`macro` 缺名称 |
| `volt-unknown-tag` | Hint | 未知标签；Volt 扩展可以注册自定义标签，因此只作提示 |

把光标放在未闭合标签上，按 `⌥⏎` / `Alt+Enter` 选择 **插入 {% endif %}**，插件会按缩进自动补上结束标签；如果外层还有结束标签，会插在它前面。

## 实际效果

在 OpenIDEA 0.1.57 中实际加载的效果：

![Volt 语法高亮](https://raw.githubusercontent.com/wolftail/openidea-volt/main/docs/editor.png)

`{% verbatim %}` 内的内容保持未解析的普通文本；`extends`、`else`、`block` 等关键字、字符串和 HTML 标签分别着色。

![Volt 诊断](https://raw.githubusercontent.com/wolftail/openidea-volt/main/docs/diagnostics.png)

未闭合的 `block`/`if`、多余的 `endfor` 和未闭合的 `{{` 会显示红色波浪线，右上角显示问题数量。

## 下载

- **签名安装包（推荐）**：[voltlang.volt-0.2.0.oiplugin](https://github.com/wolftail/openidea-volt/releases/download/v0.2.0/voltlang.volt-0.2.0.oiplugin)
- **GitHub 自动构建产物（未签名）**：在 [Build plugin](https://github.com/wolftail/openidea-volt/actions/workflows/build-plugin.yml) 的最近一次运行中下载 `voltlang.volt` artifact；artifacts 需要登录 GitHub，解压后得到 `voltlang.volt-<version>-unsigned.oiplugin`。

签名包由发布者密钥 `voltlang` 签名，市场安装和手动安装都推荐使用它。自动构建产物适合验证 GitHub 上的源码能否独立构建，安装时 IDE 会提示包未签名。

## 安装

要求 **OpenIDEA 0.1.57 或更新版本**（Plugin API 1.20）。

### 从插件包安装

1. 打开 **设置 › 插件**。
2. 点击齿轮菜单，选择 **从插件包文件安装…**。
3. 选择 `voltlang.volt-0.2.0.oiplugin`。
4. 如果 OpenIDEA 询问权限，按提示允许。插件本身不读写项目文件，只处理编辑器中的文本，因此不需要额外能力。

也可以直接安装解开的文件夹：齿轮菜单 › **从磁盘安装插件…**，选择包含 `plugin.toml` 的目录。

### 开发时链接

```sh
cargo test
openidea-plugin build
openidea-plugin link
```

然后打开 **设置 › 插件**，在 **为开发而链接** 分组中选中 **Volt**，点击 **查看权限…** 允许它，随后打开任意 `.volt` 文件即可。

修改代码后重新执行 `openidea-plugin build`，再在插件详情中点击 **从磁盘重新加载**。

> **macOS 提示：** 如果工程位于 `~/Documents`、`~/Desktop` 等受保护目录，OpenIDEA 可能因系统隐私权限无法读取链接目录，日志会出现 `plugin.toml: Operation not permitted`，此时语言不会激活。可以改用插件包安装，或运行：
>
> ```sh
> ./scripts/dev-install.sh
> ```
>
> 它会把开发副本复制到 OpenIDEA 自己的插件数据目录并更新 `links.json`，重启 OpenIDEA 后在 **为开发而链接** 中允许 **Volt**。

## 使用

打开一个 `.volt` 文件。如果没有被识别为 Volt：

1. 确认文件扩展名是 `.volt`；
2. 在 **设置 › 文件类型** 中把 `*.volt` 映射到 **Volt**；
3. 如果项目里用户自定义了同名语言，用户定义优先。

示例模板见 [`samples/index.volt`](samples/index.volt)，故意包含错误的示例见 [`samples/broken.volt`](samples/broken.volt)。

## 构建

需要 Rust 1.85+ 和 `wasm32-wasip2` 目标：

```sh
rustup target add wasm32-wasip2
cargo test
cargo build --release --target wasm32-wasip2
mkdir -p dist
cp target/wasm32-wasip2/release/openidea_plugin_volt.wasm dist/plugin.wasm
```

如果安装了官方工具：

```sh
cargo install --locked --git https://github.com/l0ng-ai/openidea --tag v0.1.57 ide-host --bin openidea-plugin
openidea-plugin build
openidea-plugin pack . --key publisher.key --publisher voltlang --out voltlang.volt-0.2.0.oiplugin
```

`plugin.toml` 中的 `engines.openidea = "^1.20"` 与 SDK 标签 `v0.1.57` 对应。如果面向更旧的 OpenIDEA，请同时降低 `engines.openidea` 和 `Cargo.toml` 中的 SDK 标签。

## 目录结构

```text
plugin.toml            # 清单：语言、provider、snippets、图标
languages/volt.toml    # .volt 文件识别、注释、缩进
snippets/volt.json     # 实时模板
src/lexer.rs           # Volt + HTML 词法分析、标签事实
src/checks.rs          # 结构/语法检查与快速修复
src/complete.rs        # 补全
src/hover.rs           # 悬停文档
src/docs.rs            # 标签/过滤器/函数说明
src/lib.rs             # 扩展点接线、结构视图、折叠
samples/               # 示例模板
```

## 已知限制

- 不执行 PHP，也不解析 `Phalcon\Volt` 扩展注册的自定义标签与过滤器；未知标签只给 Hint。
- `include` / `extends` 的模板名目前不做跳转，也不会去读项目文件。
- 表达式只做词法级检查，不做类型检查或语义分析；`{% set %}` 的变量在整篇文档中可见，不区分严格作用域。
- 按 Phalcon 5.24 的标签集合校验；`{% cache %}` 仍作为兼容标签保留，`{% filter %}`、`{% while %}` 等 Twig 标签不会被建议。
- HTML 高亮是轻量级的，不构建 DOM。JavaScript/CSS 高亮是词法级的（关键字、字符串、注释、数字、CSS 属性），覆盖 `<script>` / `<style>` 内容，不处理内联 `style` 或事件属性。
- 极长的文件（超过 256 KiB）会跳过语法 token/结构视图，超过 1 MiB 会跳过诊断，以保证编辑流畅。

## 许可证

MIT。第三方说明见 [NOTICE](NOTICE)。

本项目与 Phalcon 项目无隶属关系。Volt 是 Phalcon 的模板引擎，文档见 <https://docs.phalcon.io/latest/volt/>。
