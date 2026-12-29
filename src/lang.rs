// Language definitions, syntax tokenizer and colour palettes.
use crate::keywords::kw;
use eframe::egui::Color32;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Lang {
    Normal, C, Cpp, CSharp, Css, Html, Xml, Java, JavaScript, Json, Go, Lua, Markdown, Php, Python, Ruby, Rust, Sql,
    TypeScript, Yaml, Bash, Batch, Ini, Perl, MakeFile,
    PowerShell, R, Haskell, D, Fortran, COBOL, LaTeX, Diff, CMake, CoffeeScript, GDScript, TOML, Properties,
    VisualBasic, Tcl, Scheme, Vhdl, Verilog, Registry, Lisp,
}

pub const ALL_LANGS: &[Lang] = &[
    Lang::Normal, Lang::C, Lang::Cpp, Lang::CSharp, Lang::Css, Lang::Html, Lang::Xml, Lang::Java, Lang::JavaScript,
    Lang::Json, Lang::Go, Lang::Lua, Lang::Markdown, Lang::Php, Lang::Python, Lang::Ruby, Lang::Rust, Lang::Sql,
    Lang::TypeScript, Lang::Yaml, Lang::Bash, Lang::Batch, Lang::Ini, Lang::Perl, Lang::MakeFile,
    Lang::PowerShell, Lang::R, Lang::Haskell, Lang::D, Lang::Fortran, Lang::COBOL, Lang::LaTeX, Lang::Diff, Lang::CMake,
    Lang::CoffeeScript, Lang::GDScript, Lang::TOML, Lang::Properties, Lang::VisualBasic, Lang::Tcl, Lang::Scheme,
    Lang::Vhdl, Lang::Verilog, Lang::Registry, Lang::Lisp,
];

impl Lang {
    pub fn display(self) -> &'static str {
        match self {
            Lang::Normal => "Normal",
            Lang::C => "C",
            Lang::Cpp => "C++",
            Lang::CSharp => "C#",
            Lang::Css => "CSS",
            Lang::Html => "HTML",
            Lang::Xml => "XML",
            Lang::Java => "Java",
            Lang::JavaScript => "JavaScript",
            Lang::Json => "JSON",
            Lang::Go => "Go",
            Lang::Lua => "Lua",
            Lang::Markdown => "Markdown",
            Lang::Php => "PHP",
            Lang::Python => "Python",
            Lang::Ruby => "Ruby",
            Lang::Rust => "Rust",
            Lang::Sql => "SQL",
            Lang::TypeScript => "TypeScript",
            Lang::Yaml => "YAML",
            Lang::Bash => "Bash",
            Lang::Batch => "Batch",
            Lang::Ini => "INI",
            Lang::Perl => "Perl",
            Lang::MakeFile => "Makefile",
            Lang::PowerShell => "PowerShell",
            Lang::R => "R",
            Lang::Haskell => "Haskell",
            Lang::D => "D",
            Lang::Fortran => "Fortran (free form)",
            Lang::COBOL => "COBOL",
            Lang::LaTeX => "LaTeX",
            Lang::Diff => "Diff",
            Lang::CMake => "CMake",
            Lang::CoffeeScript => "CoffeeScript",
            Lang::GDScript => "GDScript",
            Lang::TOML => "TOML",
            Lang::Properties => "Properties",
            Lang::VisualBasic => "Visual Basic",
            Lang::Tcl => "TCL",
            Lang::Scheme => "Scheme",
            Lang::Vhdl => "VHDL",
            Lang::Verilog => "Verilog",
            Lang::Registry => "Registry",
            Lang::Lisp => "LISP",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Lang::Normal => "Normal text file",
            Lang::C => "C source file",
            Lang::Cpp => "C++ source file",
            Lang::CSharp => "C# source file",
            Lang::Css => "CSS Style Sheet",
            Lang::Html => "Hyper Text Markup Language file",
            Lang::Xml => "Extensible Markup Language file",
            Lang::Java => "Java source file",
            Lang::JavaScript => "JavaScript file",
            Lang::Json => "JSON file",
            Lang::Go => "Go source file",
            Lang::Lua => "Lua source file",
            Lang::Markdown => "Markdown file",
            Lang::Php => "PHP Hypertext Preprocessor file",
            Lang::Python => "Python source file",
            Lang::Ruby => "Ruby source file",
            Lang::Rust => "Rust source file",
            Lang::Sql => "SQL file",
            Lang::TypeScript => "TypeScript file",
            Lang::Yaml => "YAML file",
            Lang::Bash => "Unix script file",
            Lang::Batch => "Windows batch file",
            Lang::Ini => "INI file",
            Lang::Perl => "Perl source file",
            Lang::MakeFile => "Makefile",
            Lang::PowerShell => "PowerShell script file",
            Lang::R => "R script file",
            Lang::Haskell => "Haskell source file",
            Lang::D => "D source file",
            Lang::Fortran => "Fortran source file",
            Lang::COBOL => "COBOL source file",
            Lang::LaTeX => "LaTeX file",
            Lang::Diff => "Diff file",
            Lang::CMake => "CMake file",
            Lang::CoffeeScript => "CoffeeScript file",
            Lang::GDScript => "GDScript file",
            Lang::TOML => "TOML file",
            Lang::Properties => "Properties file",
            Lang::VisualBasic => "Visual Basic file",
            Lang::Tcl => "TCL script file",
            Lang::Scheme => "Scheme file",
            Lang::Vhdl => "VHDL file",
            Lang::Verilog => "Verilog file",
            Lang::Registry => "Registry file",
            Lang::Lisp => "LISP source file",
        }
    }

    fn key(self) -> &'static str {
        match self {
            Lang::C => "c",
            Lang::Cpp => "cpp",
            Lang::CSharp => "cs",
            Lang::Css => "css",
            Lang::Html => "html",
            Lang::Xml => "xml",
            Lang::Java => "java",
            Lang::JavaScript => "javascript",
            Lang::Json => "json",
            Lang::Go => "go",
            Lang::Php => "php",
            Lang::Python => "python",
            Lang::Ruby => "ruby",
            Lang::Rust => "rust",
            Lang::Sql => "sql",
            Lang::TypeScript => "typescript",
            Lang::Yaml => "yaml",
            Lang::Bash => "bash",
            Lang::Batch => "batch",
            Lang::Ini => "ini",
            Lang::Perl => "perl",
            Lang::MakeFile => "makefile",
            Lang::PowerShell => "powershell",
            Lang::R => "r",
            Lang::Haskell => "haskell",
            Lang::D => "d",
            Lang::Fortran => "fortran",
            Lang::COBOL => "cobol",
            Lang::LaTeX => "latex",
            Lang::Diff => "diff",
            Lang::CMake => "cmake",
            Lang::CoffeeScript => "coffeescript",
            Lang::GDScript => "gdscript",
            Lang::TOML => "toml",
            Lang::Properties => "properties",
            Lang::VisualBasic => "visualbasic",
            Lang::Tcl => "tcl",
            Lang::Scheme => "scheme",
            Lang::Vhdl => "vhdl",
            Lang::Verilog => "verilog",
            Lang::Registry => "registry",
            Lang::Lisp => "lisp",
            _ => "",
        }
    }

    /// Line-comment token used by Edit > Comment/Uncomment (empty when the language has none).
    pub fn line_comment(self) -> &'static str {
        match self {
            Lang::Normal | Lang::Diff => "",
            Lang::Python | Lang::Bash | Lang::Yaml | Lang::Ruby | Lang::Perl | Lang::MakeFile | Lang::PowerShell
            | Lang::R | Lang::TOML | Lang::Properties | Lang::CMake | Lang::CoffeeScript | Lang::GDScript | Lang::Tcl => "#",
            Lang::Batch => "REM",
            Lang::Ini | Lang::Registry | Lang::Scheme | Lang::Lisp => ";",
            Lang::Sql | Lang::Lua | Lang::Haskell | Lang::Vhdl => "--",
            Lang::Fortran => "!",
            Lang::COBOL => "*>",
            Lang::VisualBasic => "'",
            Lang::LaTeX => "%",
            _ => "//",
        }
    }

    /// Block-comment delimiters for Edit > Comment/Uncomment > Block Comment.
    pub fn block_comment(self) -> Option<(&'static str, &'static str)> {
        match self {
            Lang::Html | Lang::Xml => Some(("<!--", "-->")),
            Lang::Lua => Some(("--[[", "]]")),
            Lang::Haskell => Some(("{-", "-}")),
            Lang::Normal | Lang::Diff => None,
            _ => Some(("/*", "*/")),
        }
    }

    pub fn from_path(path: &std::path::Path) -> Lang {
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
        let name = path.file_name().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
        if name == "makefile" || name == "gnumakefile" {
            return Lang::MakeFile;
        }
        match ext.as_str() {
            "c" | "lex" => Lang::C,
            "cpp" | "cxx" | "cc" | "h" | "hh" | "hpp" | "hxx" | "ino" => Lang::Cpp,
            "cs" => Lang::CSharp,
            "css" => Lang::Css,
            "html" | "htm" | "shtml" | "shtm" | "xhtml" | "xht" | "hta" => Lang::Html,
            "xml" | "xsd" | "xsl" | "xslt" | "svg" | "plist" | "csproj" | "xaml" => Lang::Xml,
            "java" => Lang::Java,
            "js" | "mjs" | "cjs" | "jsx" | "tsx" => Lang::JavaScript,
            "ts" => Lang::TypeScript,
            "json" | "jsonc" => Lang::Json,
            "go" => Lang::Go,
            "lua" => Lang::Lua,
            "md" | "markdown" => Lang::Markdown,
            "php" | "php3" | "php4" | "php5" | "phtml" => Lang::Php,
            "py" | "pyw" => Lang::Python,
            "rb" | "rbw" => Lang::Ruby,
            "rs" => Lang::Rust,
            "sql" => Lang::Sql,
            "yaml" | "yml" => Lang::Yaml,
            "sh" | "bash" | "bsh" | "zsh" => Lang::Bash,
            "bat" | "cmd" | "nt" => Lang::Batch,
            "ini" | "inf" | "cfg" | "conf" => Lang::Ini,
            "reg" => Lang::Registry,
            "pl" | "pm" | "t" => Lang::Perl,
            "mk" | "mak" => Lang::MakeFile,
            "ps1" | "psm1" | "psd1" => Lang::PowerShell,
            "r" | "rscript" => Lang::R,
            "hs" | "lhs" => Lang::Haskell,
            "d" | "di" => Lang::D,
            "f" | "for" | "f90" | "f95" | "f03" => Lang::Fortran,
            "cob" | "cbl" | "cpy" => Lang::COBOL,
            "tex" | "latex" | "sty" | "cls" => Lang::LaTeX,
            "diff" | "patch" => Lang::Diff,
            "cmake" => Lang::CMake,
            "coffee" => Lang::CoffeeScript,
            "gd" => Lang::GDScript,
            "toml" => Lang::TOML,
            "properties" | "props" => Lang::Properties,
            "vb" | "vbs" | "bas" => Lang::VisualBasic,
            "tcl" | "tk" => Lang::Tcl,
            "scm" | "ss" | "rkt" => Lang::Scheme,
            "vhd" | "vhdl" => Lang::Vhdl,
            "v" | "vh" | "sv" | "svh" => Lang::Verilog,
            "lisp" | "lsp" | "el" | "cl" => Lang::Lisp,
            _ => Lang::Normal,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tok {
    Default,
    Keyword,
    Type,
    Number,
    String,
    Comment,
    Operator,
    Preprocessor,
    Tag,
    Attribute,
}

#[derive(Clone, Copy, Debug)]
pub struct Span {
    pub start: usize,
    pub end: usize,
    pub kind: Tok,
}

fn is_word_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_' || b >= 0x80
}
fn is_word_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b >= 0x80
}
fn is_op(b: u8) -> bool {
    matches!(b, b'+' | b'-' | b'*' | b'/' | b'%' | b'=' | b'<' | b'>' | b'!' | b'&' | b'|' | b'^' | b'~' | b'?' | b':' | b'.')
}

fn tokenize_diff(line: &str) -> (Vec<Span>, bool) {
    let mut e = Emitter::new(line);
    let kind = if line.starts_with("+++") || line.starts_with("---") || line.starts_with("@@") || line.starts_with("diff ") || line.starts_with("index ") {
        Tok::Preprocessor
    } else if line.starts_with('+') {
        Tok::Keyword
    } else if line.starts_with('-') {
        Tok::Operator
    } else if line.starts_with('!') {
        Tok::Tag
    } else {
        Tok::Default
    };
    e.push(0, line.len(), kind);
    (e.finish(), false)
}

/// Generic tokenizer for languages with line comments (and optionally block comments):
/// Fortran, COBOL, LaTeX, Visual Basic, Tcl/Scheme/Lisp, VHDL, Haskell.
fn tokenize_generic(
    lang: Lang,
    line: &str,
    in_block: bool,
    comment_prefixes: &[&str],
    block: Option<(&str, &str)>,
    _percent_comment: bool,
) -> (Vec<Span>, bool) {
    let bytes = line.as_bytes();
    let k = kw(lang.key());
    let ci = matches!(lang, Lang::Fortran | Lang::COBOL | Lang::VisualBasic);
    let mut e = Emitter::new(line);
    let mut i = 0usize;
    let trimmed = line.trim_start();
    let lead = line.len() - trimmed.len();
    if let Some((bs, be)) = block {
        if in_block {
            if let Some(p) = line.find(be) {
                e.push(0, p + be.len(), Tok::Comment);
                i = p + be.len();
            } else {
                e.push(0, line.len(), Tok::Comment);
                return (e.finish(), true);
            }
        } else if trimmed.len() >= bs.len() {
            let _ = bs;
        }
    }
    let lower = trimmed.to_ascii_lowercase();
    for p in comment_prefixes {
        let hit = if ci && *p == "REM " { lower.starts_with("rem ") } else { trimmed.starts_with(p) };
        if hit {
            e.push(lead, line.len(), Tok::Comment);
            return (e.finish(), false);
        }
    }
    while i < bytes.len() {
        let b = bytes[i];
        if b == b' ' || b == b'\t' {
            i += 1;
            continue;
        }
        if let Some((bs, be)) = block {
            if line[i..].starts_with(bs) {
                if let Some(p) = line[i + bs.len()..].find(be) {
                    let end = i + bs.len() + p + be.len();
                    e.push(i, end, Tok::Comment);
                    i = end;
                    continue;
                }
                e.push(i, line.len(), Tok::Comment);
                return (e.finish(), true);
            }
        }
        let mut line_comment = false;
        for p in comment_prefixes {
            if p.len() > 1 && line[i..].starts_with(p) {
                line_comment = true;
                break;
            }
        }
        if line_comment || (matches!(lang, Lang::LaTeX) && b == b'%') {
            e.push(i, line.len(), Tok::Comment);
            return (e.finish(), false);
        }
        if b == b'"' || b == b'\'' {
            let j = consume_string(bytes, i, b, true);
            e.push(i, j, Tok::String);
            i = j;
            continue;
        }
        if b.is_ascii_digit() {
            let j = consume_number(bytes, i);
            e.push(i, j, Tok::Number);
            i = j;
            continue;
        }
        if is_word_start(b) {
            let j = consume_word(bytes, i);
            let w = &line[i..j];
            let kind = if ci {
                if k.words.iter().any(|x| x.eq_ignore_ascii_case(w)) {
                    Tok::Keyword
                } else if k.types.iter().any(|x| x.eq_ignore_ascii_case(w)) {
                    Tok::Type
                } else {
                    Tok::Default
                }
            } else {
                classify_word(lang, w, &k)
            };
            e.push(i, j, kind);
            i = j;
            continue;
        }
        if is_op(b) {
            e.push(i, i + 1, Tok::Operator);
        }
        i += 1;
    }
    (e.finish(), false)
}

/// Tokenize one line. Returns the spans (covering the whole line, contiguous) and whether a
/// multi-line comment is still open at the end of the line.
pub fn tokenize(lang: Lang, line: &str, in_block: bool) -> (Vec<Span>, bool) {
    if lang == Lang::Normal || line.is_empty() {
        return (vec![Span { start: 0, end: line.len(), kind: Tok::Default }], false);
    }
    match lang {
        Lang::Python => tokenize_python(line, in_block),
        Lang::Bash | Lang::Yaml | Lang::Ruby | Lang::Perl | Lang::MakeFile | Lang::PowerShell | Lang::R | Lang::TOML
        | Lang::Properties | Lang::CMake | Lang::CoffeeScript | Lang::GDScript | Lang::Tcl => tokenize_hash(lang, line, in_block),
        Lang::Batch => tokenize_batch(line),
        Lang::Ini | Lang::Registry => tokenize_ini(line),
        Lang::Diff => tokenize_diff(line),
        Lang::Fortran => tokenize_generic(lang, line, in_block, &["!"], None, false),
        Lang::COBOL => tokenize_generic(lang, line, in_block, &["*>", "*"], None, false),
        Lang::LaTeX => tokenize_generic(lang, line, in_block, &["%"], None, true),
        Lang::VisualBasic => tokenize_generic(lang, line, in_block, &["'", "REM "], None, false),
        Lang::Scheme | Lang::Lisp => tokenize_generic(lang, line, in_block, &[";"], None, false),
        Lang::Vhdl | Lang::Haskell => {
            if lang == Lang::Haskell {
                tokenize_generic(lang, line, in_block, &["--"], Some(("{-", "-}")), false)
            } else {
                tokenize_generic(lang, line, in_block, &["--"], None, false)
            }
        }
        Lang::Html | Lang::Xml => tokenize_markup(lang, line, in_block),
        Lang::Css => tokenize_css(line, in_block),
        Lang::Json => tokenize_json(line, in_block),
        Lang::Markdown => tokenize_markdown(line),
        Lang::Sql => tokenize_sql(line, in_block),
        Lang::Lua => tokenize_lua(line, in_block),
        _ => tokenize_clike(lang, line, in_block),
    }
}

struct Emitter<'a> {
    line: &'a str,
    spans: Vec<Span>,
}
impl<'a> Emitter<'a> {
    fn new(line: &'a str) -> Self {
        Emitter { line, spans: Vec::new() }
    }
    fn push(&mut self, start: usize, end: usize, kind: Tok) {
        if end <= start {
            return;
        }
        if let Some(last) = self.spans.last_mut() {
            if last.kind == kind && last.end == start {
                last.end = end;
                return;
            }
        }
        self.spans.push(Span { start, end, kind });
    }
    fn finish(self) -> Vec<Span> {
        // Return spans that cover the whole line, filling any gaps (whitespace skipped by the
        // tokenizer, unusual characters) with Default spans so no text is ever lost.
        let len = self.line.len();
        let mut out: Vec<Span> = Vec::with_capacity(self.spans.len() + 4);
        let mut pos = 0usize;
        let mut push = |out: &mut Vec<Span>, start: usize, end: usize, kind: Tok| {
            if end <= start {
                return;
            }
            if let Some(last) = out.last_mut() {
                if last.kind == kind && last.end == start {
                    last.end = end;
                    return;
                }
            }
            out.push(Span { start, end, kind });
        };
        for sp in self.spans {
            let s = sp.start.min(len);
            let e = sp.end.min(len).max(s);
            if s > pos {
                push(&mut out, pos, s, Tok::Default);
            }
            let st = s.max(pos);
            if e > st {
                push(&mut out, st, e, sp.kind);
                pos = e;
            }
        }
        if pos < len {
            push(&mut out, pos, len, Tok::Default);
        }
        if out.is_empty() && len > 0 {
            out.push(Span { start: 0, end: len, kind: Tok::Default });
        }
        out
    }
}

fn classify_word(lang: Lang, word: &str, k: &crate::keywords::Kw) -> Tok {
    let ci = matches!(lang, Lang::Sql);
    if ci {
        let lw = word.to_ascii_lowercase();
        if k.words.iter().any(|w| w.eq_ignore_ascii_case(&lw)) {
            return Tok::Keyword;
        }
        if k.types.iter().any(|w| w.eq_ignore_ascii_case(&lw)) {
            return Tok::Type;
        }
        return Tok::Default;
    }
    if k.words.iter().any(|&w| w == word) {
        return Tok::Keyword;
    }
    if k.types.iter().any(|&w| w == word) {
        return Tok::Type;
    }
    // a few extra literals common to most languages
    match word {
        "true" | "false" | "null" | "nil" | "True" | "False" | "None" | "NULL" | "nullptr" | "self" | "this" | "super" => Tok::Keyword,
        _ => Tok::Default,
    }
}

fn consume_string(bytes: &[u8], mut i: usize, quote: u8, escape: bool) -> usize {
    i += 1;
    while i < bytes.len() {
        let b = bytes[i];
        if escape && b == b'\\' {
            i += 2;
            continue;
        }
        if b == quote {
            return i + 1;
        }
        i += 1;
    }
    bytes.len().min(i)
}

fn consume_number(bytes: &[u8], mut i: usize) -> usize {
    while i < bytes.len() {
        let b = bytes[i];
        if b.is_ascii_alphanumeric() || b == b'_' || b == b'.' {
            i += 1;
        } else if (b == b'+' || b == b'-') && i > 0 && matches!(bytes[i - 1], b'e' | b'E') {
            i += 1;
        } else {
            break;
        }
    }
    i
}

fn consume_word(bytes: &[u8], mut i: usize) -> usize {
    while i < bytes.len() && is_word_char(bytes[i]) {
        i += 1;
    }
    i
}

fn tokenize_clike(lang: Lang, line: &str, in_block: bool) -> (Vec<Span>, bool) {
    let bytes = line.as_bytes();
    let k = kw(lang.key());
    let mut e = Emitter::new(line);
    let mut i = 0usize;
    let mut block = in_block;
    let (lstart, lend): (&[u8], &[u8]) = (&b"/*"[..], &b"*/"[..]);
    let has_line_comment = true;
    if block {
        if let Some(p) = find_sub(bytes, 0, lend) {
            e.push(0, p + 2, Tok::Comment);
            i = p + 2;
            block = false;
        } else {
            e.push(0, line.len(), Tok::Comment);
            return (e.finish(), true);
        }
    }
    // preprocessor line
    let trimmed = line.trim_start();
    let ws_len = line.len() - trimmed.len();
    if lang != Lang::Rust && trimmed.starts_with('#') && ws_len == i {
        // tokenize the directive word, rest as preprocessor unless comment
        let mut j = ws_len + 1;
        while j < bytes.len() && (bytes[j] == b' ' || bytes[j] == b'\t') {
            j += 1;
        }
        let ws = consume_word(bytes, j);
        e.push(i, ws, Tok::Preprocessor);
        i = ws;
        while i < bytes.len() {
            if bytes[i] == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
                e.push(i, line.len(), Tok::Comment);
                i = line.len();
                break;
            }
            if bytes[i] == b'"' || bytes[i] == b'\'' {
                let q = bytes[i];
                let end = consume_string(bytes, i, q, true);
                e.push(i, end, Tok::String);
                i = end;
                continue;
            }
            if bytes[i] == b'<' && i + 1 < bytes.len() && (bytes[i + 1].is_ascii_alphabetic() || bytes[i + 1] == b'.') {
                // #include <...>
                let mut j = i + 1;
                while j < bytes.len() && bytes[j] != b'>' {
                    j += 1;
                }
                let end = (j + 1).min(bytes.len());
                e.push(i, end, Tok::String);
                i = end;
                continue;
            }
            i += 1;
        }
        if e.spans.last().map(|s| s.end).unwrap_or(0) < line.len() {
            let last = e.spans.last().map(|s| s.end).unwrap_or(0);
            e.push(last, line.len(), Tok::Preprocessor);
        }
        return (e.finish(), false);
    }
    while i < bytes.len() {
        let b = bytes[i];
        if b == b' ' || b == b'\t' {
            i += 1;
            continue;
        }
        // comments
        if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'/' && has_line_comment {
            e.push(i, line.len(), Tok::Comment);
            i = line.len();
            break;
        }
        if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
            if let Some(p) = find_sub(bytes, i + 2, lend) {
                e.push(i, p + 2, Tok::Comment);
                i = p + 2;
                continue;
            } else {
                e.push(i, line.len(), Tok::Comment);
                return (e.finish(), true);
            }
        }
        // Rust attributes / macros
        if lang == Lang::Rust && b == b'#' && i + 1 < bytes.len() && (bytes[i + 1] == b'[' || bytes[i + 1] == b'!') {
            e.push(i, i + 1, Tok::Preprocessor);
            i += 1;
            continue;
        }
        if lang == Lang::CSharp && b == b'#' && i == 0 {
            let end = consume_word(bytes, i);
            e.push(i, end, Tok::Preprocessor);
            i = end;
            continue;
        }
        if b == b'"' {
            // Rust raw strings r"..." handled by word scanner for r; normal strings here
            let end = consume_string(bytes, i, b'"', true);
            e.push(i, end, Tok::String);
            i = end;
            continue;
        }
        if b == b'\'' {
            // char literal or lifetime
            if lang == Lang::Rust {
                // char literal only if closing quote within 3 bytes
                if i + 2 < bytes.len() && (bytes[i + 2] == b'\'' || (bytes[i + 1] == b'\\' && i + 3 < bytes.len())) {
                    let end = consume_string(bytes, i, b'\'', true);
                    e.push(i, end, Tok::String);
                    i = end;
                    continue;
                }
                e.push(i, i + 1, Tok::Default);
                i += 1;
                continue;
            }
            let end = consume_string(bytes, i, b'\'', true);
            e.push(i, end, Tok::String);
            i = end;
            continue;
        }
        if b.is_ascii_digit() {
            let end = consume_number(bytes, i);
            e.push(i, end, Tok::Number);
            i = end;
            continue;
        }
        if is_word_start(b) {
            let end = consume_word(bytes, i);
            let word = &line[i..end];
            let kind = classify_word(lang, word, &k);
            e.push(i, end, kind);
            i = end;
            continue;
        }
        if is_op(b) {
            let mut j = i + 1;
            while j < bytes.len() && is_op(bytes[j]) {
                j += 1;
            }
            e.push(i, j, Tok::Operator);
            i = j;
            continue;
        }
        i += 1;
    }
    (e.finish(), block)
}

fn find_sub(bytes: &[u8], from: usize, needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || from >= bytes.len() {
        return None;
    }
    let first = needle[0];
    let mut i = from;
    while i + needle.len() <= bytes.len() {
        if bytes[i] == first && &bytes[i..i + needle.len()] == needle {
            return Some(i);
        }
        i += 1;
    }
    None
}

fn tokenize_python(line: &str, in_block: bool) -> (Vec<Span>, bool) {
    let bytes = line.as_bytes();
    let k = kw("python");
    let mut e = Emitter::new(line);
    let mut i = 0usize;
    let mut block = in_block;
    if block {
        if let Some(p) = line.find("\"\"\"") {
            e.push(0, p + 3, Tok::String);
            i = p + 3;
            block = false;
        } else {
            e.push(0, line.len(), Tok::String);
            return (e.finish(), true);
        }
    }
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'#' {
            e.push(i, line.len(), Tok::Comment);
            break;
        }
        if b == b'"' || b == b'\'' {
            if i + 2 < bytes.len() && bytes[i + 1] == b && bytes[i + 2] == b {
                if let Some(p) = line[i + 3..].find(if b == b'"' { "\"\"\"" } else { "'''" }) {
                    let end = i + 3 + p + 3;
                    e.push(i, end, Tok::String);
                    i = end;
                    continue;
                } else {
                    e.push(i, line.len(), Tok::String);
                    return (e.finish(), true);
                }
            }
            let end = consume_string(bytes, i, b, true);
            e.push(i, end, Tok::String);
            i = end;
            continue;
        }
        if b == b'@' && i == 0 {
            let end = consume_word(bytes, i + 1);
            e.push(i, end, Tok::Preprocessor);
            i = end;
            continue;
        }
        if b.is_ascii_digit() {
            let end = consume_number(bytes, i);
            e.push(i, end, Tok::Number);
            i = end;
            continue;
        }
        if is_word_start(b) {
            let end = consume_word(bytes, i);
            let word = &line[i..end];
            let kind = if k.words.iter().any(|&w| w == word) {
                Tok::Keyword
            } else if k.types.iter().any(|&w| w == word) {
                Tok::Type
            } else if matches!(word, "True" | "False" | "None" | "self") {
                Tok::Keyword
            } else {
                Tok::Default
            };
            e.push(i, end, kind);
            i = end;
            continue;
        }
        if is_op(b) {
            let mut j = i + 1;
            while j < bytes.len() && is_op(bytes[j]) {
                j += 1;
            }
            e.push(i, j, Tok::Operator);
            i = j;
            continue;
        }
        i += 1;
    }
    (e.finish(), block)
}

fn tokenize_hash(lang: Lang, line: &str, in_block: bool) -> (Vec<Span>, bool) {
    let bytes = line.as_bytes();
    let k = kw(lang.key());
    let mut e = Emitter::new(line);
    let mut i = 0usize;
    let mut block = in_block;
    // block comment (perl POD-like / =begin not handled); use /* */ for none
    let trimmed = line.trim_start();
    let lead = line.len() - trimmed.len();
    if lang == Lang::MakeFile {
        if trimmed.starts_with('#') {
            e.push(lead, line.len(), Tok::Comment);
            return (e.finish(), false);
        }
        if let Some(colon) = line.find(':') {
            if !trimmed.starts_with('\t') && colon > 0 {
                e.push(0, colon, Tok::Keyword);
                i = colon;
            }
        }
    }
    if lang == Lang::Yaml {
        // key: value
        if !trimmed.starts_with('#') && !trimmed.starts_with('-') {
            if let Some(colon) = line.find(':') {
                let after = bytes.get(colon + 1).copied();
                if after.is_none() || after == Some(b' ') || after == Some(b'\t') {
                    e.push(lead, colon, Tok::Keyword);
                    i = colon;
                }
            }
        }
    }
    if block {
        if let Some(p) = line[i..].find("*/") {
            e.push(i, i + p + 2, Tok::Comment);
            i = i + p + 2;
            block = false;
        } else {
            e.push(i, line.len(), Tok::Comment);
            return (e.finish(), true);
        }
    }
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'#' && !(lang == Lang::Ruby && i > 0 && bytes[i - 1] == b'#') {
            e.push(i, line.len(), Tok::Comment);
            break;
        }
        if lang == Lang::Perl && b == b'/' && i > 0 && matches!(bytes[i - 1], b' ' | b'(' | b'=') {
            // regex-ish
            let end = consume_string(bytes, i, b'/', true);
            e.push(i, end, Tok::String);
            i = end;
            continue;
        }
        if lang == Lang::Ruby && b == b'/' && i == 0 {
            let end = consume_string(bytes, i, b'/', true);
            e.push(i, end, Tok::String);
            i = end;
            continue;
        }
        if b == b'"' || b == b'\'' || (b == b'`' && lang == Lang::Bash) {
            if b == b'\'' && lang == Lang::Bash {
                // single-quoted: no escapes
                let end = consume_string(bytes, i, b'\'', false);
                e.push(i, end, Tok::String);
                i = end;
            } else {
                let end = consume_string(bytes, i, b, true);
                e.push(i, end, Tok::String);
                i = end;
            }
            continue;
        }
        if lang == Lang::Bash && b == b'$' {
            if i + 1 < bytes.len() && bytes[i + 1] == b'{' {
                let end = line[i..].find('}').map(|p| i + p + 1).unwrap_or(line.len());
                e.push(i, end, Tok::Type);
                i = end;
                continue;
            }
            let end = consume_word(bytes, i + 1);
            e.push(i, end.max(i + 1), Tok::Type);
            i = end.max(i + 1);
            continue;
        }
        if lang == Lang::Bash && i == lead {
            // command position: first word is a command
            let end = consume_word(bytes, i);
            let word = &line[i..end];
            if k.words.iter().any(|&w| w == word) {
                e.push(i, end, Tok::Keyword);
            } else {
                e.push(i, end, Tok::Default);
            }
            i = end;
            continue;
        }
        if b.is_ascii_digit() {
            let end = consume_number(bytes, i);
            e.push(i, end, Tok::Number);
            i = end;
            continue;
        }
        if is_word_start(b) {
            let end = consume_word(bytes, i);
            let word = &line[i..end];
            let kind = classify_word(lang, word, &k);
            e.push(i, end, kind);
            i = end;
            continue;
        }
        if is_op(b) && lang != Lang::Yaml {
            let mut j = i + 1;
            while j < bytes.len() && is_op(bytes[j]) {
                j += 1;
            }
            e.push(i, j, Tok::Operator);
            i = j;
            continue;
        }
        i += 1;
    }
    (e.finish(), block)
}

fn tokenize_batch(line: &str) -> (Vec<Span>, bool) {
    let bytes = line.as_bytes();
    let k = kw("batch");
    let mut e = Emitter::new(line);
    let trimmed = line.trim_start();
    let lead = line.len() - trimmed.len();
    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("rem ") || lower == "rem" || trimmed.starts_with("::") {
        e.push(lead, line.len(), Tok::Comment);
        return (e.finish(), false);
    }
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b' ' || b == b'\t' {
            i += 1;
            continue;
        }
        if b == b':' && i == lead {
            // label
            let end = consume_word(bytes, i + 1);
            e.push(i, end, Tok::Preprocessor);
            i = end;
            continue;
        }
        if b == b'%' {
            let end = line[i + 1..].find('%').map(|p| i + p + 2).unwrap_or(line.len());
            e.push(i, end, Tok::Type);
            i = end;
            continue;
        }
        if b == b'"' {
            let end = consume_string(bytes, i, b'"', false);
            e.push(i, end, Tok::String);
            i = end;
            continue;
        }
        if b == b'@' || b == b'/' {
            e.push(i, i + 1, Tok::Operator);
            i += 1;
            continue;
        }
        if is_word_start(b) {
            let end = consume_word(bytes, i);
            let word = line[i..end].to_ascii_lowercase();
            let kind = if k.words.iter().any(|&w| w == word) { Tok::Keyword } else { Tok::Default };
            e.push(i, end, kind);
            i = end;
            continue;
        }
        if b.is_ascii_digit() {
            let end = consume_number(bytes, i);
            e.push(i, end, Tok::Number);
            i = end;
            continue;
        }
        i += 1;
    }
    (e.finish(), false)
}

fn tokenize_ini(line: &str) -> (Vec<Span>, bool) {
    let bytes = line.as_bytes();
    let mut e = Emitter::new(line);
    let trimmed = line.trim_start();
    let lead = line.len() - trimmed.len();
    if trimmed.starts_with(';') || trimmed.starts_with('#') {
        e.push(lead, line.len(), Tok::Comment);
        return (e.finish(), false);
    }
    if trimmed.starts_with('[') {
        e.push(lead, line.len(), Tok::Keyword);
        return (e.finish(), false);
    }
    let mut i = 0usize;
    let mut in_value = false;
    while i < bytes.len() {
        let b = bytes[i];
        if !in_value && b == b'=' {
            e.push(i, i + 1, Tok::Operator);
            in_value = true;
            i += 1;
            continue;
        }
        if b == b'"' {
            let end = consume_string(bytes, i, b'"', false);
            e.push(i, end, Tok::String);
            i = end;
            continue;
        }
        if !in_value && b.is_ascii_digit() {
            let end = consume_number(bytes, i);
            e.push(i, end, Tok::Number);
            i = end;
            continue;
        }
        if is_word_start(b) {
            let end = consume_word(bytes, i);
            e.push(i, end, if in_value { Tok::Default } else { Tok::Preprocessor });
            i = end;
            continue;
        }
        i += 1;
    }
    (e.finish(), false)
}

fn tokenize_markup(lang: Lang, line: &str, in_block: bool) -> (Vec<Span>, bool) {
    let bytes = line.as_bytes();
    let mut e = Emitter::new(line);
    let mut i = 0usize;
    let mut block = in_block;
    if block {
        if let Some(p) = line.find("-->") {
            e.push(0, p + 3, Tok::Comment);
            i = p + 3;
            block = false;
        } else {
            e.push(0, line.len(), Tok::Comment);
            return (e.finish(), true);
        }
    }
    while i < bytes.len() {
        if bytes[i..].starts_with(b"<!--") {
            if let Some(p) = line[i + 4..].find("-->") {
                e.push(i, i + 4 + p + 3, Tok::Comment);
                i = i + 4 + p + 3;
                continue;
            } else {
                e.push(i, line.len(), Tok::Comment);
                return (e.finish(), true);
            }
        }
        if bytes[i] == b'<' && i + 1 < bytes.len() && (bytes[i + 1].is_ascii_alphabetic() || bytes[i + 1] == b'/' || bytes[i + 1] == b'!' || bytes[i + 1] == b'?') {
            // tag
            let mut j = i + 1;
            if j < bytes.len() && (bytes[j] == b'/' || bytes[j] == b'!' || bytes[j] == b'?') {
                j += 1;
            }
            let name_end = consume_word(bytes, j);
            e.push(i, name_end.max(i + 1), Tok::Tag);
            i = name_end.max(i + 1);
            // attributes until '>'
            while i < bytes.len() && bytes[i] != b'>' {
                let b = bytes[i];
                if b == b'"' || b == b'\'' {
                    let end = consume_string(bytes, i, b, false);
                    e.push(i, end, Tok::String);
                    i = end;
                } else if is_word_start(b) || b == b'-' || b == b':' {
                    let mut j = i + 1;
                    while j < bytes.len() && (is_word_char(bytes[j]) || bytes[j] == b'-' || bytes[j] == b':') {
                        j += 1;
                    }
                    e.push(i, j, Tok::Attribute);
                    i = j;
                } else if b == b'=' {
                    e.push(i, i + 1, Tok::Operator);
                    i += 1;
                } else {
                    i += 1;
                }
            }
            if i < bytes.len() && bytes[i] == b'>' {
                e.push(i, i + 1, Tok::Tag);
                i += 1;
            }
            continue;
        }
        if lang == Lang::Xml && bytes[i] == b'&' {
            if let Some(p) = line[i..].find(';') {
                if p < 12 {
                    e.push(i, i + p + 1, Tok::Preprocessor);
                    i = i + p + 1;
                    continue;
                }
            }
        }
        i += 1;
    }
    (e.finish(), block)
}

fn tokenize_css(line: &str, in_block: bool) -> (Vec<Span>, bool) {
    let bytes = line.as_bytes();
    let mut e = Emitter::new(line);
    let mut i = 0usize;
    let mut block = in_block;
    if block {
        if let Some(p) = line.find("*/") {
            e.push(0, p + 2, Tok::Comment);
            i = p + 2;
            block = false;
        } else {
            e.push(0, line.len(), Tok::Comment);
            return (e.finish(), true);
        }
    }
    let mut after_colon = false;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
            if let Some(p) = line[i + 2..].find("*/") {
                e.push(i, i + 2 + p + 2, Tok::Comment);
                i = i + 2 + p + 2;
                continue;
            } else {
                e.push(i, line.len(), Tok::Comment);
                return (e.finish(), true);
            }
        }
        if b == b'"' || b == b'\'' {
            let end = consume_string(bytes, i, b, true);
            e.push(i, end, Tok::String);
            i = end;
            continue;
        }
        if b == b'#' && i + 1 < bytes.len() && bytes[i + 1].is_ascii_hexdigit() {
            let end = consume_number(bytes, i);
            e.push(i, end, Tok::Number);
            i = end;
            continue;
        }
        if b == b'@' {
            let end = consume_word(bytes, i + 1);
            e.push(i, end, Tok::Preprocessor);
            i = end;
            continue;
        }
        if b == b'-' && i + 1 < bytes.len() && (bytes[i + 1] == b'-' || bytes[i + 1].is_ascii_alphabetic()) && !after_colon {
            let end = consume_word(bytes, i + 1);
            e.push(i, end, Tok::Keyword);
            i = end;
            continue;
        }
        if b == b'{' {
            after_colon = false;
            e.push(i, i + 1, Tok::Operator);
            i += 1;
            continue;
        }
        if b == b':' {
            after_colon = true;
            e.push(i, i + 1, Tok::Operator);
            i += 1;
            continue;
        }
        if b == b';' || b == b'}' {
            after_colon = false;
            e.push(i, i + 1, Tok::Operator);
            i += 1;
            continue;
        }
        if b.is_ascii_digit() {
            let end = consume_number(bytes, i);
            e.push(i, end, Tok::Number);
            i = end;
            continue;
        }
        if is_word_start(b) {
            let end = consume_word(bytes, i);
            let kind = if after_colon { Tok::Default } else { Tok::Keyword };
            e.push(i, end, kind);
            i = end;
            continue;
        }
        i += 1;
    }
    (e.finish(), block)
}

fn tokenize_json(line: &str, in_block: bool) -> (Vec<Span>, bool) {
    let bytes = line.as_bytes();
    let mut e = Emitter::new(line);
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
            e.push(i, line.len(), Tok::Comment);
            break;
        }
        if b == b'"' {
            let end = consume_string(bytes, i, b'"', true);
            // key if followed by ':'
            let mut j = end;
            while j < bytes.len() && (bytes[j] == b' ' || bytes[j] == b'\t') {
                j += 1;
            }
            let kind = if j < bytes.len() && bytes[j] == b':' { Tok::Keyword } else { Tok::String };
            e.push(i, end, kind);
            i = end;
            continue;
        }
        if b == b'-' || b.is_ascii_digit() {
            let end = consume_number(bytes, i);
            e.push(i, end, Tok::Number);
            i = end;
            continue;
        }
        if is_word_start(b) {
            let end = consume_word(bytes, i);
            let word = &line[i..end];
            let kind = if matches!(word, "true" | "false" | "null") { Tok::Keyword } else { Tok::Default };
            e.push(i, end, kind);
            i = end;
            continue;
        }
        if matches!(b, b'{' | b'}' | b'[' | b']' | b':' | b',') {
            e.push(i, i + 1, Tok::Operator);
            i += 1;
            continue;
        }
        i += 1;
    }
    (e.finish(), in_block)
}

fn tokenize_markdown(line: &str) -> (Vec<Span>, bool) {
    let bytes = line.as_bytes();
    let mut e = Emitter::new(line);
    let trimmed = line.trim_start();
    let lead = line.len() - trimmed.len();
    if trimmed.starts_with('#') {
        e.push(lead, line.len(), Tok::Keyword);
        return (e.finish(), false);
    }
    if trimmed.starts_with('>') {
        e.push(lead, line.len(), Tok::Comment);
        return (e.finish(), false);
    }
    if trimmed.starts_with("```") {
        e.push(lead, line.len(), Tok::String);
        return (e.finish(), false);
    }
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'`' {
            let end = line[i + 1..].find('`').map(|p| i + p + 2).unwrap_or(line.len());
            e.push(i, end, Tok::String);
            i = end;
            continue;
        }
        if b == b'*' || b == b'_' {
            let end = line[i + 1..].find(b as char).map(|p| i + p + 2).unwrap_or(i + 1);
            e.push(i, end, Tok::Operator);
            i = end;
            continue;
        }
        if b == b'[' {
            let end = line[i..].find(']').map(|p| i + p + 1).unwrap_or(i + 1);
            e.push(i, end, Tok::Type);
            i = end;
            continue;
        }
        if (i == lead || bytes[i - 1] == b' ') && (b == b'-' || b == b'*' || b == b'+') && bytes.get(i + 1) == Some(&b' ') {
            e.push(i, i + 1, Tok::Keyword);
            i += 1;
            continue;
        }
        i += 1;
    }
    (e.finish(), false)
}

fn tokenize_sql(line: &str, in_block: bool) -> (Vec<Span>, bool) {
    // treat like C-like but with -- line comments and case-insensitive keywords
    let bytes = line.as_bytes();
    let k = kw("sql");
    let mut e = Emitter::new(line);
    let mut i = 0usize;
    let mut block = in_block;
    if block {
        if let Some(p) = line.find("*/") {
            e.push(0, p + 2, Tok::Comment);
            i = p + 2;
            block = false;
        } else {
            e.push(0, line.len(), Tok::Comment);
            return (e.finish(), true);
        }
    }
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'-' && i + 1 < bytes.len() && bytes[i + 1] == b'-' {
            e.push(i, line.len(), Tok::Comment);
            break;
        }
        if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
            if let Some(p) = line[i + 2..].find("*/") {
                e.push(i, i + 2 + p + 2, Tok::Comment);
                i = i + 2 + p + 2;
                continue;
            } else {
                e.push(i, line.len(), Tok::Comment);
                return (e.finish(), true);
            }
        }
        if b == b'\'' || b == b'"' || b == b'`' {
            let end = consume_string(bytes, i, b, b != b'`');
            e.push(i, end, Tok::String);
            i = end;
            continue;
        }
        if b.is_ascii_digit() {
            let end = consume_number(bytes, i);
            e.push(i, end, Tok::Number);
            i = end;
            continue;
        }
        if is_word_start(b) {
            let end = consume_word(bytes, i);
            let word = &line[i..end];
            let kind = classify_word(Lang::Sql, word, &k);
            e.push(i, end, kind);
            i = end;
            continue;
        }
        if is_op(b) {
            e.push(i, i + 1, Tok::Operator);
            i += 1;
            continue;
        }
        i += 1;
    }
    (e.finish(), block)
}

fn tokenize_lua(line: &str, in_block: bool) -> (Vec<Span>, bool) {
    let bytes = line.as_bytes();
    let mut e = Emitter::new(line);
    let mut i = 0usize;
    let mut block = in_block;
    if block {
        if let Some(p) = line.find("]]") {
            e.push(0, p + 2, Tok::Comment);
            i = p + 2;
            block = false;
        } else {
            e.push(0, line.len(), Tok::Comment);
            return (e.finish(), true);
        }
    }
    const KW: &[&str] = &[
        "and", "break", "do", "else", "elseif", "end", "false", "for", "function", "goto", "if", "in", "local", "nil", "not",
        "or", "repeat", "return", "then", "true", "until", "while", "self",
    ];
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'-' && i + 1 < bytes.len() && bytes[i + 1] == b'-' {
            if bytes[i..].starts_with(b"--[[") {
                if let Some(p) = line[i + 4..].find("]]") {
                    e.push(i, i + 4 + p + 2, Tok::Comment);
                    i = i + 4 + p + 2;
                    continue;
                } else {
                    e.push(i, line.len(), Tok::Comment);
                    return (e.finish(), true);
                }
            }
            e.push(i, line.len(), Tok::Comment);
            break;
        }
        if b == b'"' || b == b'\'' {
            let end = consume_string(bytes, i, b, true);
            e.push(i, end, Tok::String);
            i = end;
            continue;
        }
        if b == b'[' && i + 1 < bytes.len() && (bytes[i + 1] == b'[' || bytes[i + 1] == b'=') {
            if let Some(p) = line[i..].find("]]") {
                e.push(i, i + p + 2, Tok::String);
                i = i + p + 2;
                continue;
            }
        }
        if b.is_ascii_digit() {
            let end = consume_number(bytes, i);
            e.push(i, end, Tok::Number);
            i = end;
            continue;
        }
        if is_word_start(b) {
            let end = consume_word(bytes, i);
            let word = &line[i..end];
            let kind = if KW.contains(&word) { Tok::Keyword } else { Tok::Default };
            e.push(i, end, kind);
            i = end;
            continue;
        }
        if is_op(b) {
            let mut j = i + 1;
            while j < bytes.len() && is_op(bytes[j]) {
                j += 1;
            }
            e.push(i, j, Tok::Operator);
            i = j;
            continue;
        }
        i += 1;
    }
    (e.finish(), block)
}

// ---------------------------------------------------------------------------
// Colour palettes (values taken from the original editor's default and dark
// style definitions, GlobalStyles section).
// ---------------------------------------------------------------------------

#[derive(Clone)]
pub struct Palette {
    pub bg: Color32,
    pub fg: Color32,
    pub keyword: Color32,
    pub typ: Color32,
    pub number: Color32,
    pub string: Color32,
    pub comment: Color32,
    pub operator: Color32,
    pub preproc: Color32,
    pub tag: Color32,
    pub attr: Color32,
    pub line_bg: Color32,
    pub sel_bg: Color32,
    pub sel_fg: Option<Color32>,
    pub caret: Color32,
    pub gutter_bg: Color32,
    pub gutter_fg: Color32,
    pub gutter_line_fg: Color32,
    pub fold_bg: Color32,
    pub fold_margin_bg: Color32,
    pub fold_fg: Color32,
    pub mark_bg: Color32,
    pub mark_cur_bg: Color32,
    pub ws_fg: Color32,
    pub eol_fg: Color32,
    pub indent_guide: Color32,
    pub bookmark: Color32,
    pub bold_keywords: bool,
}

impl Palette {
    pub fn color(&self, t: Tok) -> Color32 {
        match t {
            Tok::Default => self.fg,
            Tok::Keyword => self.keyword,
            Tok::Type => self.typ,
            Tok::Number => self.number,
            Tok::String => self.string,
            Tok::Comment => self.comment,
            Tok::Operator => self.operator,
            Tok::Preprocessor => self.preproc,
            Tok::Tag => self.tag,
            Tok::Attribute => self.attr,
        }
    }
}

pub fn palette(dark: bool) -> Palette {
    if dark {
        Palette {
            bg: Color32::from_rgb(0x3F, 0x3F, 0x3F),
            fg: Color32::from_rgb(0xDC, 0xDC, 0xCC),
            keyword: Color32::from_rgb(0xDF, 0xC4, 0x7D),
            typ: Color32::from_rgb(0xCE, 0xDF, 0x99),
            number: Color32::from_rgb(0x8C, 0xD0, 0xD3),
            string: Color32::from_rgb(0xC8, 0x91, 0x91),
            comment: Color32::from_rgb(0x7F, 0x9F, 0x7F),
            operator: Color32::from_rgb(0xDC, 0xA3, 0xA3),
            preproc: Color32::from_rgb(0xFF, 0xCF, 0xAF),
            tag: Color32::from_rgb(0xDF, 0xC4, 0x7D),
            attr: Color32::from_rgb(0xCE, 0xDF, 0x99),
            line_bg: Color32::from_rgb(0x10, 0x10, 0x10),
            sel_bg: Color32::from_rgb(0x58, 0x58, 0x58),
            sel_fg: None,
            caret: Color32::from_rgb(0x8F, 0xAF, 0x9F),
            gutter_bg: Color32::from_rgb(0x0C, 0x0C, 0x0C),
            gutter_fg: Color32::from_rgb(0x8A, 0x8A, 0x8A),
            gutter_line_fg: Color32::from_rgb(0xC8, 0xC8, 0xC8),
            fold_bg: Color32::from_rgb(0x10, 0x10, 0x10),
            fold_margin_bg: Color32::from_rgb(0x10, 0x10, 0x10),
            fold_fg: Color32::from_rgb(0x70, 0x70, 0x70),
            mark_bg: Color32::from_rgb(0x5A, 0x5A, 0x2E),
            mark_cur_bg: Color32::from_rgb(0x9A, 0x6A, 0x1E),
            ws_fg: Color32::from_rgb(0x88, 0x88, 0x88),
            eol_fg: Color32::from_rgb(0xC8, 0x91, 0x91),
            indent_guide: Color32::from_rgb(0x4F, 0x5F, 0x5F),
            bookmark: Color32::from_rgb(0x3A, 0x8A, 0xD0),
            bold_keywords: true,
        }
    } else {
        Palette {
            bg: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            fg: Color32::from_rgb(0x00, 0x00, 0x00),
            keyword: Color32::from_rgb(0x00, 0x00, 0xFF),
            typ: Color32::from_rgb(0x80, 0x00, 0xFF),
            number: Color32::from_rgb(0xFF, 0x80, 0x00),
            string: Color32::from_rgb(0x80, 0x80, 0x80),
            comment: Color32::from_rgb(0x00, 0x80, 0x00),
            operator: Color32::from_rgb(0x00, 0x00, 0x80),
            preproc: Color32::from_rgb(0x80, 0x40, 0x00),
            tag: Color32::from_rgb(0x00, 0x00, 0xFF),
            attr: Color32::from_rgb(0xFF, 0x00, 0x00),
            line_bg: Color32::from_rgb(0xE8, 0xE8, 0xFF),
            sel_bg: Color32::from_rgb(0xC0, 0xC0, 0xC0),
            sel_fg: Some(Color32::from_rgb(0x00, 0x00, 0x00)),
            caret: Color32::from_rgb(0x80, 0x00, 0xFF),
            gutter_bg: Color32::from_rgb(0xE4, 0xE4, 0xE4),
            gutter_fg: Color32::from_rgb(0x80, 0x80, 0x80),
            gutter_line_fg: Color32::from_rgb(0x40, 0x40, 0x40),
            fold_bg: Color32::from_rgb(0xF3, 0xF3, 0xF3),
            fold_margin_bg: Color32::from_rgb(0xE9, 0xE9, 0xE9),
            fold_fg: Color32::from_rgb(0x80, 0x80, 0x80),
            mark_bg: Color32::from_rgb(0xFF, 0xE8, 0xA0),
            mark_cur_bg: Color32::from_rgb(0xFF, 0x96, 0x32),
            ws_fg: Color32::from_rgb(0xB0, 0xB0, 0xB0),
            eol_fg: Color32::from_rgb(0xFF, 0x80, 0x00),
            indent_guide: Color32::from_rgb(0xC0, 0xC0, 0xC0),
            bookmark: Color32::from_rgb(0x20, 0x70, 0xC0),
            bold_keywords: true,
        }
    }
}
