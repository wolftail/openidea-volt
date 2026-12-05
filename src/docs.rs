//! Short, source-only documentation for Volt's built-in tags, filters and
//! functions, used by completion and hover.

pub const VOLT_DOCS: &str = "https://docs.phalcon.io/latest/volt/";

pub fn tag(name: &str) -> Option<&'static str> {
    let name = name.strip_prefix("end").unwrap_or(name);
    let name = match name {
        "elseif" | "else" => "if",
        "elsefor" => "for",
        "case" | "default" => "switch",
        other => other,
    };
    Some(match name {
        "autoescape" => "在块内自动转义输出；参数为 true/false。",
        "block" => "声明一个可被继承模板覆盖的命名区块；子模板用同名 block 覆盖。",
        "break" => "跳出当前 for 循环或 switch。",
        "cache" => "缓存块渲染结果；参数是缓存键，可附加缓存生存时间。",
        "case" => "switch 的一个分支；case 只能直接出现在 switch 块中。",
        "continue" => "跳过当前循环的剩余部分，继续下一次迭代。",
        "default" => "switch 的默认分支；在 switch 外也可以作为普通标识符出现。",
        "do" => "求值一个表达式但不输出结果，常用于调用有副作用的函数。",
        "else" => "if 或 for 的否定分支；在 for 中表示集合为空时执行。",
        "elsefor" => "for 的替代否定分支，等价于 for 中的 else。",
        "elseif" => "if 的附加条件分支。",
        "extends" => "继承另一个模板；通常放在文件第一行。",
        "for" => "遍历数组或集合：{% for item in items %}，可用 key, value 同时取键。",
        "if" => "条件判断，可配合 elseif 和 else。",
        "include" => "在当前模板中编译并渲染另一个模板，可传 with 参数。",
        "macro" => "定义可复用的宏（带参数的模板片段），用 {{ macroName(...) }} 调用。",
        "return" => "从宏中返回一个值。",
        "set" => "定义或修改模板变量：{% set name = value %}。",
        "switch" => "多分支选择，配合 case、default 和 break。",
        "verbatim" => "块内内容按原样输出，不解析 Volt 标签、表达式或注释。",
        _ => return None,
    })
}

pub fn filter(name: &str) -> Option<&'static str> {
    Some(match name {
        "abs" => "返回绝对值。",
        "capitalize" => "把每个单词的首字母转为大写（ucwords）。",
        "convert_encoding" => "在字符集之间转换字符串。",
        "default" => "值为空或未定义时使用默认值：{{ name|default('匿名') }}。",
        "e" => "用 HTML 转义器输出，等于 escape。",
        "escape" => "按 HTML 上下文转义输出。",
        "escape_attr" => "转义 HTML 属性值。",
        "escape_css" => "转义 CSS 值。",
        "escape_js" => "转义 JavaScript 字符串。",
        "format" => "用 sprintf 风格的格式串格式化值。",
        "join" => "用分隔符连接数组元素：{{ items|join(', ') }}。",
        "json_decode" => "把 JSON 字符串解码为 PHP 数组/对象。",
        "json_encode" => "把值编码为 JSON 字符串。",
        "keys" => "返回数组的键。",
        "left_trim" => "去掉字符串左侧空白（ltrim）。",
        "length" => "返回数组元素个数或字符串长度。",
        "lower" => "转为小写。",
        "nl2br" => "把换行符转换为 <br>。",
        "right_trim" => "去掉字符串右侧空白（rtrim）。",
        "slashes" => "用 addslashes 转义引号等字符。",
        "slice" => "截取数组、字符串或可遍历对象的一部分。",
        "sort" => "对数组排序（asort）。",
        "stripslashes" => "去除 addslashes 添加的反斜杠。",
        "striptags" => "移除 HTML/PHP 标签。",
        "trim" => "去掉首尾空白。",
        "upper" => "转为大写。",
        "url_encode" => "URL 编码（urlencode）。",
        _ => return None,
    })
}

pub fn function(name: &str) -> Option<&'static str> {
    Some(match name {
        "constant" => "读取 PHP 常量：{{ constant('APP_NAME') }}。",
        "content" => "输出此前渲染阶段产生的内容。",
        "date" => "调用 PHP 的 date()：{{ date('Y-m-d') }}。",
        "dump" => "调试输出变量（var_dump）。",
        "get_content" => "取得此前渲染阶段的内容，而不是直接输出。",
        "partial" => "在运行时渲染局部模板：{{ partial('partials/item') }}。",
        "static_url" => "用 url 服务生成静态资源 URL。",
        "super" => "在被覆盖的 block 中输出父模板的内容。",
        "time" => "调用 PHP 的 time()。",
        "url" => "用 url 服务生成 URL。",
        "version" => "返回 Phalcon 版本。",
        "version_id" => "返回 Phalcon 版本 id。",
        _ => return None,
    })
}

/// Markdown used by the hover provider.
pub fn markdown(kind: &str, name: &str, summary: &str) -> String {
    format!("**Volt {kind} `{name}`**\n\n{summary}\n\n[Phalcon Volt 文档]({VOLT_DOCS})")
}
