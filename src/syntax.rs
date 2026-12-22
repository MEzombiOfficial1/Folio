use eframe::egui::{Color32, FontId, TextFormat, text::LayoutJob};
use regex::Regex;
use std::{path::Path, sync::LazyLock};
static TYPES: LazyLock<std::collections::HashMap<&'static str, &'static str>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../assets/languages.json")).unwrap());
pub static MODES: LazyLock<Vec<&'static str>> = LazyLock::new(|| {
    let mut modes = TYPES.values().copied().collect::<Vec<_>>();
    modes.sort_unstable();
    modes.dedup();
    modes
});
pub fn detect(path: Option<&Path>) -> &'static str {
    let Some(file) = path.and_then(Path::file_name).and_then(|n| n.to_str()) else {
        return "Plain Text";
    };
    let file = file.to_lowercase();
    if let Some(mode) = TYPES.get(format!("={file}").as_str()) {
        return mode;
    }
    for (i, _) in file.match_indices('.') {
        if let Some(mode) = TYPES.get(&file[i..]) {
            return mode;
        }
    }
    "Plain Text"
}
pub fn identify(path: Option<&Path>, s: &str) -> &'static str {
    let mode = detect(path);
    if mode != "Plain Text" {
        return mode;
    }
    if let Some(line) = s.strip_prefix("#!") {
        for word in line.lines().next().unwrap_or("").split_whitespace().take(3) {
            let name = word
                .rsplit('/')
                .next()
                .unwrap_or("")
                .trim_end_matches(|c: char| c.is_ascii_digit() || c == '.');
            if name == "env" {
                continue;
            }
            if let Some(lang) = TYPES.get(format!("!{name}").as_str()) {
                return lang;
            }
        }
    }
    if s.starts_with("<?xml") {
        return "XML";
    }
    if s.get(..14)
        .is_some_and(|x| x.eq_ignore_ascii_case("<!doctype html"))
    {
        return "HTML";
    }
    mode
}
pub fn checked(lang: &str) -> bool {
    matches!(
        lang,
        "Lua"
            | "HTML"
            | "XML"
            | "JSON"
            | "JSON Lines"
            | "C"
            | "C++"
            | "C#"
            | "Rust"
            | "Java"
            | "Go"
            | "JavaScript"
            | "TypeScript"
            | "CSS"
            | "Python"
            | "Kotlin"
            | "Swift"
            | "Dart"
            | "Ruby"
            | "PHP"
            | "Scala"
            | "Shell"
            | "PowerShell"
            | "SQL"
            | "TOML"
            | "Luau"
            | "Julia"
            | "R"
            | "Zig"
            | "SCSS"
            | "Less"
            | "Haskell"
            | "Perl"
            | "Groovy"
            | "Elixir"
            | "Clojure"
            | "F#"
            | "D"
            | "Objective-C"
            | "GraphQL"
            | "Solidity"
            | "JSON with Comments"
    )
}
static TAG: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?s)<!--.*?-->|<![^>]*>|<\?.*?\?>|<(/?)([a-zA-Z][\w:.-]*)(?:[^>"']|"[^"]*"|'[^']*')*>"#,
    )
    .unwrap()
});
static LEX: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    [r"//[^\n]*|(?s:/\*.*?\*/)",r"(?s:--\[\[.*?\]\])|--[^\n]*",r"#[^\n]*",r"(?s:<!--.*?-->)",r"(?s:/\*.*?\*/)",r"\x00"].into_iter().map(|comment|
 Regex::new(&format!(r#"({comment})|("(?:\\.|[^"\\\n])*"|'(?:\\.|[^'\\\n])*'|\x60(?:\\.|[^\x60\\])*\x60)|(\b\d[\w.]*|[a-zA-Z_]\w*)|([()\[\]{{}}])"#)).unwrap()).collect()
});
fn lex(lang: &str) -> &'static Regex {
    &LEX[match lang {
        "Lua" | "Luau" | "Haskell" | "SQL" => 1,
        "Python" | "Ruby" | "Perl" | "R" | "Julia" | "Dockerfile" | "Makefile" | "Environment"
        | "PowerShell" | "Shell" | "TOML" | "YAML" | "Markdown" => 2,
        "HTML" | "XML" => 3,
        "CSS" => 4,
        "JSON" => 5,
        _ => 0,
    }]
}
fn is_keyword(word: &str) -> bool {
    matches!(
        word,
        "local"
            | "function"
            | "end"
            | "then"
            | "do"
            | "if"
            | "else"
            | "elseif"
            | "for"
            | "while"
            | "repeat"
            | "until"
            | "in"
            | "and"
            | "or"
            | "not"
            | "return"
            | "break"
            | "goto"
            | "true"
            | "false"
            | "nil"
            | "null"
            | "const"
            | "let"
            | "var"
            | "export"
            | "import"
            | "from"
            | "as"
            | "class"
            | "async"
            | "await"
            | "new"
            | "try"
            | "catch"
            | "throw"
            | "switch"
            | "case"
            | "default"
            | "fn"
            | "pub"
            | "mut"
            | "impl"
            | "mod"
            | "use"
            | "enum"
            | "struct"
            | "self"
            | "match"
            | "trait"
            | "type"
            | "def"
            | "elif"
            | "pass"
            | "None"
            | "True"
            | "False"
            | "print"
            | "void"
            | "int"
            | "bool"
            | "float"
            | "string"
            | "public"
            | "private"
            | "static"
            | "package"
            | "select"
            | "where"
            | "insert"
            | "into"
            | "update"
            | "delete"
    )
}
pub fn layout(s: &str, lang: &str, size: f32, light: bool, fg: Color32) -> LayoutJob {
    let mut job = LayoutJob::default();
    let colors = if light {
        [0x687486, 0x087254, 0x7331bd, 0xac460c, 0x005fad]
    } else {
        [0x85899a, 0x92d6b1, 0xc0a1ff, 0xffb781, 0x82c9ff]
    };
    let mut add = |part: &str, i: usize| {
        if part.is_empty() && !s.is_empty() {
            return;
        }
        let color = if i == 5 {
            fg
        } else {
            let [_, r, g, b] = u32::to_be_bytes(colors[i]);
            Color32::from_rgb(r, g, b)
        };
        job.append(
            part,
            0.,
            TextFormat {
                font_id: FontId::monospace(size),
                line_height: Some((size * 1.55).round()),
                color,
                ..Default::default()
            },
        );
    };
    let mut last = 0;
    if !matches!(lang, "Plain Text" | "Log" | "CSV" | "TSV" | "Text") && s.len() < 1_000_000 {
        for caps in lex(lang).captures_iter(s) {
            let m = caps.get(0).unwrap();
            let word = m.as_str();
            let i = if caps.get(1).is_some() {
                0
            } else if caps.get(2).is_some() {
                1
            } else if word.starts_with(|c: char| c.is_ascii_digit()) {
                3
            } else if (matches!(lang, "HTML" | "XML") && s[..m.start()].ends_with(['<', '/']))
                || is_keyword(word)
            {
                2
            } else if s[m.end()..].starts_with(['(', '=']) || word.starts_with(char::is_uppercase) {
                4
            } else {
                continue;
            };
            add(&s[last..m.start()], 5);
            add(word, i);
            last = m.end();
        }
    }
    add(&s[last..], 5);
    job
}
fn line(s: &str, pos: usize) -> usize {
    s.as_bytes()[..pos].iter().filter(|&&b| b == b'\n').count() + 1
}
type Issue = Option<(usize, String)>;
fn optional(tag: &str) -> bool {
    matches!(
        tag,
        "html"
            | "head"
            | "body"
            | "li"
            | "dt"
            | "dd"
            | "p"
            | "rt"
            | "rp"
            | "option"
            | "optgroup"
            | "colgroup"
            | "thead"
            | "tbody"
            | "tfoot"
            | "tr"
            | "td"
            | "th"
    )
}
fn markup(s: &str, html: bool) -> Issue {
    let mut stack: Vec<(String, usize)> = vec![];
    let mut end = 0;
    for cap in TAG.captures_iter(s) {
        let m = cap.get(0).unwrap();
        let raw = html
            && stack.last().is_some_and(|(t, _)| {
                matches!(t.as_str(), "script" | "style" | "textarea" | "title")
            });
        if !raw && let Some(p) = s[end..m.start()].find('<') {
            return Some((line(s, end + p), "Incomplete tag".into()));
        }
        end = m.end();
        let Some(tag) = cap.get(2) else { continue };
        let name = if html {
            tag.as_str().to_ascii_lowercase()
        } else {
            tag.as_str().into()
        };
        let close = &cap[1] == "/";
        if raw && (!close || stack.last().unwrap().0 != name) {
            continue;
        }
        if html {
            while stack.last().is_some_and(|(t, _)| {
                if close {
                    return t != &name && optional(t);
                }
                match t.as_str() {
                    "head" => name == "body",
                    "li" | "option" | "tr" => *t == name,
                    "td" | "th" => matches!(name.as_str(), "th" | "td" | "tr"),
                    "p" => matches!(
                        name.as_str(),
                        "p" | "article"
                            | "aside"
                            | "div"
                            | "footer"
                            | "form"
                            | "h1"
                            | "h2"
                            | "h3"
                            | "h4"
                            | "h5"
                            | "h6"
                            | "header"
                            | "hr"
                            | "main"
                            | "nav"
                            | "ol"
                            | "pre"
                            | "section"
                            | "table"
                            | "ul"
                    ),
                    _ => false,
                }
            }) {
                stack.pop();
            }
        }
        if close {
            if stack.pop().is_none_or(|(t, _)| t != name) {
                return Some((
                    line(s, m.start()),
                    format!("Unexpected closing tag </{name}>"),
                ));
            }
        } else if !(m.as_str().ends_with("/>")
            || html
                && "area base br col embed hr img input link meta param source track wbr"
                    .split_whitespace()
                    .any(|x| x == name))
        {
            stack.push((name, m.start()))
        }
    }
    if let Some(p) = s[end..].find('<') {
        return Some((line(s, end + p), "Incomplete tag".into()));
    }
    while html && stack.last().is_some_and(|(t, _)| optional(t)) {
        stack.pop();
    }
    stack
        .pop()
        .map(|(t, p)| (line(s, p), format!("Missing </{t}>")))
}
pub fn check(s: &str, lang: &str) -> Issue {
    if s.trim().is_empty() {
        return None;
    }
    match lang {
        "Lua" => full_moon::parse(s)
            .err()?
            .into_iter()
            .next()
            .map(|e| (e.range().0.line(), e.error_message().into_owned())),
        "JSON Lines" => s.lines().enumerate().find_map(|(i, l)| {
            serde_json::from_str::<serde_json::Value>(l)
                .err()
                .map(|e| (i + 1, e.to_string()))
        }),
        "JSON" => serde_json::from_str::<serde_json::Value>(s)
            .err()
            .map(|e| (e.line(), e.to_string())),
        "HTML" | "XML" => markup(s, lang == "HTML"),
        "Plain Text" | "Markdown" => None,
        _ => {
            let mut stack = vec![];
            for cap in lex(lang).captures_iter(s) {
                let Some(m) = cap.get(4) else { continue };
                let c = m.as_str();
                match c {
                    "(" | "[" | "{" => stack.push((c, m.start())),
                    _ => {
                        if !matches!(
                            (stack.pop().map(|x| x.0), c),
                            (Some("("), ")") | (Some("["), "]") | (Some("{"), "}")
                        ) {
                            return Some((line(s, m.start()), format!("Unexpected {c}")));
                        }
                    }
                }
            }
            stack
                .pop()
                .map(|(c, p)| (line(s, p), format!("Unclosed {c}")))
        }
    }
}
#[test]
fn languages() {
    assert!(MODES.len() > 750);
    for (name, mode) in [
        ("Dockerfile", "Dockerfile"),
        ("x.cs", "C#"),
        ("x.csv", "CSV"),
        ("foo.rb", "Ruby"),
        ("no.unknownext", "Plain Text"),
    ] {
        assert_eq!(detect(Some(Path::new(name))), mode)
    }
    assert_eq!(identify(None, "#!/usr/bin/env python3\nprint(0)"), "Python");
    assert_eq!(check("<body><p>Hi</body>", "HTML"), None);
    assert!(check("<body><p>Hi</body>", "XML").is_some());
    assert_eq!(detect(Some(Path::new("x.HTML"))), "HTML");
    for (lang, ok, bad) in [
        ("Lua", "local x = 1", "local = 1"),
        ("HTML", "<div><br><!-- a --></div>", "<div></span>"),
        ("JSON", "[1]", "[1,]"),
        ("Rust", "fn x(){ let a = \"[\"; }", "fn x(]"),
    ] {
        assert_eq!(check(ok, lang), None);
        assert!(check(bad, lang).is_some());
        assert_eq!(layout(ok, lang, 16., false, Color32::WHITE).text, ok)
    }
}
