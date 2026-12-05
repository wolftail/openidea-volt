# Publish Volt for OpenIDEA

**Plugin:** `voltlang.volt`
**Source:** https://github.com/wolftail/openidea-volt
**What changed:** first release, 0.1.1 with a fully bilingual README inside the package, 0.2.0 which highlights JavaScript in `<script>` and CSS in `<style>` (keywords, strings, comments, numbers and CSS properties), and 0.2.1 which fixes the UTF-8 escape panic reported in review and adds public-provider regression tests. Phalcon Volt language support: `.volt` detection, syntax highlighting for Volt and HTML, structure view, folding, tag/filter/function/variable completion, hover documentation, diagnostics for unclosed/mismatched tags, delimiters, strings and brackets, and quick fixes that insert missing end tags.

The plugin requests no capabilities. It only reads the document passed to its editor providers; it does not read project files, run processes, or use the network.

- [x] The package is built from the listed repository and signed with my publisher key.
- [x] `openidea-plugin check voltlang.volt-0.1.0.oiplugin` passes.
