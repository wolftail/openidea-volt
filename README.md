# Volt for OpenIDEA

**English** | [简体中文](https://github.com/wolftail/openidea-volt/blob/main/README.zh-CN.md)

[![Build plugin](https://github.com/wolftail/openidea-volt/actions/workflows/build-plugin.yml/badge.svg)](https://github.com/wolftail/openidea-volt/actions/workflows/build-plugin.yml)

Phalcon **Volt** template-language support for [OpenIDEA](https://openidea.sh). Volt is the PHP template engine used by the Phalcon framework. Volt files usually end in `.volt` and combine HTML with `{% tag %}`, `{{ expression }}` and `{# comment #}` regions.

The plugin is written in Rust and compiled to a sandboxed WebAssembly component. It uses OpenIDEA's `syntax-provider`, `completion`, `hover`, `diagnostics` and `code-actions` extension points.

## Features

### Syntax highlighting

- Volt delimiters, tag names, expressions, comments, strings, numbers, operators, variables, properties, filters and function calls.
- The surrounding HTML: tag names, attribute names, attribute values and HTML comments.
- `{% verbatim %}…{% endverbatim %}` content is not parsed as Volt (legacy `{% raw %}` is also accepted).
- Whitespace-control forms such as `{%- … -%}` and `{{- … -}}`.

### Editing aids

- Type `{%` to complete every tag, including end tags such as `endif` and `endfor`.
- Type `|` to complete Phalcon built-in filters such as `upper`, `default`, `escape`, `slice` and `striptags`.
- Complete Volt functions (`partial`, `content`, `dump`, `constant`, …), constants and variables in expressions.
- Variables are collected from `{% set %}`, `{% for %}` and `{% macro %}` arguments.
- Hover a tag, filter or function to see a short description and a link to the Phalcon Volt documentation.
- Twelve snippets are contributed through `contributes.snippets`: `vif`, `vfor`, `vblock`, `vext`, `vinc`, `vset`, `vmacro`, `vcache`, `vswitch`, `vverb`, and more.

### Structure view and folding

- The structure view lists `block` and `macro` declarations, including nesting.
- Fold paired tags (`if`/`endif`, `for`/`endfor`, `block`/`endblock`, `macro`/`endmacro`, `cache`/`endcache`, …) and multi-line comments.

### Diagnostics and quick fixes

Problems appear as editor squiggles and in the **Problems** tool window:

| Check | Severity | Description |
| --- | --- | --- |
| `volt-unclosed-tag` | Error | An `{% if %}` and similar tags are missing their `{% endif %}`; offers an “insert missing end tag” quick fix |
| `volt-unexpected-end-tag` | Error | An end tag has no matching open tag, or closes the wrong one |
| `volt-unexpected-tag` | Error / Warning | `{% else %}`, `{% elseif %}` or `{% case %}` appears in the wrong block, or an end tag has arguments; `break`/`continue` outside a compatible block are warnings |
| `volt-unterminated-delimiter` | Error | `{%`, `{{` or `{#` is never closed |
| `volt-unterminated-string` | Error | A string literal is missing its closing quote |
| `volt-unbalanced-bracket` | Error | `()`, `[]` or `{}` do not match inside a tag or expression |
| `volt-missing-argument` | Error | `if`/`elseif`/`switch` lacks an expression, `for` lacks `in` or an iterable, `include`/`extends` lacks a template name, `block`/`macro` lacks a name |
| `volt-unknown-tag` | Hint | Unknown tag; Volt extensions may register custom tags, so this is only a hint |

Put the caret on an unclosed tag and press `⌥⏎` / `Alt+Enter`, then choose **Insert {% endif %}**. The plugin inserts the missing end tag with matching indentation, before an enclosing end tag when necessary.

## Screenshots

Loaded in OpenIDEA 0.1.57:

![Volt syntax highlighting](https://raw.githubusercontent.com/wolftail/openidea-volt/main/docs/editor.png)

Content inside `{% verbatim %}` stays unparsed, while keywords such as `extends`, `else` and `block`, strings and HTML tags are colored separately.

![Volt diagnostics](https://raw.githubusercontent.com/wolftail/openidea-volt/main/docs/diagnostics.png)

Unclosed `block`/`if`, an unexpected `endfor` and an unclosed `{{` are underlined in red; the number of problems is shown at the top right.

## Download

- **Signed package (recommended):** [voltlang.volt-0.1.0.oiplugin](https://github.com/wolftail/openidea-volt/releases/download/v0.1.0/voltlang.volt-0.1.0.oiplugin)
- **GitHub Actions build (unsigned):** download the `voltlang.volt` artifact from the latest [Build plugin](https://github.com/wolftail/openidea-volt/actions/workflows/build-plugin.yml) run. Artifacts require a GitHub login; unzip it to get `voltlang.volt-<version>-unsigned.oiplugin`.

The signed package is signed by the publisher key `voltlang` and is recommended for both marketplace and manual installation. The Actions build is useful for verifying that the public source builds independently; OpenIDEA warns that the package is unsigned.

SHA-256 of the signed package:

```text
70df95c5cc9b71cb76d2c7775d0d2ce47ff682b8753d3924baab7be08991c2b6
```

## Installation

Requires **OpenIDEA 0.1.57 or newer** (Plugin API 1.20).

### Install from the plugin package

1. Open **Settings › Plugins**.
2. Open the gear menu and choose **Install from Plugin Package File…**.
3. Select `voltlang.volt-0.1.0.oiplugin`.
4. If OpenIDEA asks for permissions, accept. The plugin does not read or write project files; it only processes text passed to its editor providers, so it requests no capabilities.

You can also install an unpacked folder: gear menu › **Install Plugin from Disk…**, then choose the directory containing `plugin.toml`.

### Link a development copy

```sh
cargo test
openidea-plugin build
openidea-plugin link
```

Then open **Settings › Plugins**, find **Volt** under **Linked for Development**, click **View Permissions…** and allow it. Open any `.volt` file afterwards.

After changing the code, run `openidea-plugin build` again and click **Reload from Disk** in the plugin details.

> **macOS note:** if the project lives under a protected directory such as `~/Documents` or `~/Desktop`, OpenIDEA may be unable to read the linked folder because of macOS privacy permissions. The log will contain `plugin.toml: Operation not permitted` and the language will not activate. Install the plugin package instead, or run:
>
> ```sh
> ./scripts/dev-install.sh
> ```
>
> This copies the development build into OpenIDEA's own plugin data directory and updates `links.json`. Restart OpenIDEA, then allow **Volt** under **Linked for Development**.

## Usage

Open a `.volt` file. If it is not recognized as Volt:

1. Check that the file extension is `.volt`.
2. In **Settings › File Types**, map `*.volt` to **Volt**.
3. A user-defined language with the same id takes precedence over the plugin language.

See [`samples/index.volt`](samples/index.volt) for a working template and [`samples/broken.volt`](samples/broken.volt) for an intentionally broken example.

## Build

Requires Rust 1.85+ and the `wasm32-wasip2` target:

```sh
rustup target add wasm32-wasip2
cargo test
cargo build --release --target wasm32-wasip2
mkdir -p dist
cp target/wasm32-wasip2/release/openidea_plugin_volt.wasm dist/plugin.wasm
```

With the official tool installed:

```sh
# The tool itself currently needs Rust 1.96+; a prebuilt Linux binary is also
# available in the OpenIDEA release assets.
cargo install --locked --git https://github.com/l0ng-ai/openidea --tag v0.1.57 ide-host --bin openidea-plugin
openidea-plugin build
openidea-plugin pack . --key publisher.key --publisher voltlang --out voltlang.volt-0.1.0.oiplugin
```

`engines.openidea = "^1.20"` in `plugin.toml` corresponds to SDK tag `v0.1.57`. To support an older OpenIDEA release, lower both `engines.openidea` and the SDK tag in `Cargo.toml`.

## Project layout

```text
plugin.toml            # manifest: language, providers, snippets, icons
languages/volt.toml    # .volt detection, comments, indentation
snippets/volt.json     # live templates
src/lexer.rs           # Volt + HTML lexer and tag facts
src/checks.rs          # structural/syntax checks and quick fixes
src/complete.rs        # completion
src/hover.rs           # hover documentation
src/docs.rs            # tag/filter/function descriptions
src/lib.rs             # extension wiring, structure view, folding
samples/               # example templates
```

## Known limitations

- PHP is not executed, and custom tags or filters registered through `Phalcon\Volt` extensions are not resolved; unknown tags produce only a hint.
- Template names in `include` / `extends` are not navigable, and project files are not read.
- Expressions are checked lexically only; there is no type checking or semantic analysis. Variables introduced by `{% set %}` are visible throughout the document, without strict scoping.
- The tag set follows Phalcon 5.24. `{% cache %}` is kept as a compatible tag; Twig tags such as `{% filter %}` and `{% while %}` are not suggested.
- HTML highlighting is lightweight and does not build a DOM; `<script>` / `<style>` content is treated as ordinary HTML rather than injected JavaScript/CSS.
- Very large documents (over 256 KiB) skip syntax tokens and the structure view, and files over 1 MiB skip diagnostics, to keep editing responsive.
- Diagnostic messages, quick-fix titles and hover descriptions are currently in Chinese; rule codes and documentation links are language-neutral.

## License

MIT. See [NOTICE](NOTICE) for third-party notices.

This project is not affiliated with the Phalcon project. Volt is Phalcon's template engine; see <https://docs.phalcon.io/latest/volt/>.
