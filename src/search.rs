// Search helpers: literal, extended and a small backtracking regular expression engine.
// The regex engine supports: . ^ $ [abc] [^a-z] \d \D \w \W \s \S \n \r \t \\ groups ( ) (?: )
// alternation |, quantifiers * + ? {n,m} and lazy variants *? +? ??.
use crate::doc::Document;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SearchMode {
    Normal,
    Extended,
    Regex,
}

#[derive(Clone)]
pub struct SearchOpts {
    pub query: String,
    pub match_case: bool,
    pub whole_word: bool,
    pub wrap: bool,
    pub mode: SearchMode,
    pub in_selection: bool,
}

#[derive(Clone, Debug)]
enum Node {
    Empty,
    Char(char),
    Any,
    Class { neg: bool, ranges: Vec<(char, char)>, specials: Vec<char> },
    Start,
    End,
    Seq(Vec<Node>),
    Alt(Vec<Node>),
    Repeat { node: Box<Node>, min: usize, max: Option<usize>, greedy: bool },
    /// `Group(0, ..)` is non-capturing; `Group(n, ..)` captures into slot `n` (1-based).
    Group(usize, Box<Node>),
}

struct Parser {
    chars: Vec<char>,
    pos: usize,
    groups: usize,
}

impl Parser {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }
    fn next(&mut self) -> Option<char> {
        let c = self.peek();
        if c.is_some() {
            self.pos += 1;
        }
        c
    }
    fn parse_alt(&mut self) -> Result<Node, String> {
        let mut alts = vec![self.parse_seq()?];
        while self.peek() == Some('|') {
            self.next();
            alts.push(self.parse_seq()?);
        }
        if alts.len() == 1 {
            Ok(alts.pop().unwrap())
        } else {
            Ok(Node::Alt(alts))
        }
    }
    fn parse_seq(&mut self) -> Result<Node, String> {
        let mut seq: Vec<Node> = Vec::new();
        while let Some(c) = self.peek() {
            if c == ')' || c == '|' {
                break;
            }
            let atom = self.parse_atom()?;
            let atom = self.parse_quant(atom)?;
            seq.push(atom);
        }
        if seq.len() == 1 {
            Ok(seq.pop().unwrap())
        } else {
            Ok(Node::Seq(seq))
        }
    }
    fn parse_quant(&mut self, atom: Node) -> Result<Node, String> {
        let (min, max) = match self.peek() {
            Some('*') => {
                self.next();
                (0, None)
            }
            Some('+') => {
                self.next();
                (1, None)
            }
            Some('?') => {
                self.next();
                (0, Some(1))
            }
            Some('{') => {
                let save = self.pos;
                self.next();
                let mut n1 = String::new();
                while let Some(c) = self.peek() {
                    if c.is_ascii_digit() {
                        n1.push(c);
                        self.next();
                    } else {
                        break;
                    }
                }
                if n1.is_empty() {
                    self.pos = save;
                    return Ok(atom);
                }
                let min: usize = n1.parse().unwrap_or(0);
                let max = if self.peek() == Some(',') {
                    self.next();
                    let mut n2 = String::new();
                    while let Some(c) = self.peek() {
                        if c.is_ascii_digit() {
                            n2.push(c);
                            self.next();
                        } else {
                            break;
                        }
                    }
                    if n2.is_empty() {
                        None
                    } else {
                        Some(n2.parse().unwrap_or(min))
                    }
                } else {
                    Some(min)
                };
                if self.peek() == Some('}') {
                    self.next();
                } else {
                    self.pos = save;
                    return Ok(atom);
                }
                (min, max)
            }
            _ => return Ok(atom),
        };
        let greedy = if self.peek() == Some('?') {
            self.next();
            false
        } else {
            true
        };
        Ok(Node::Repeat { node: Box::new(atom), min, max, greedy })
    }
    fn parse_atom(&mut self) -> Result<Node, String> {
        let c = self.next().ok_or_else(|| "unexpected end".to_string())?;
        match c {
            '.' => Ok(Node::Any),
            '^' => Ok(Node::Start),
            '$' => Ok(Node::End),
            '(' => {
                let mut capturing = true;
                if self.peek() == Some('?') {
                    self.next();
                    if self.peek() == Some(':') {
                        self.next();
                        capturing = false;
                    }
                }
                let inner = self.parse_alt()?;
                if self.next() != Some(')') {
                    return Err("missing )".into());
                }
                if capturing {
                    self.groups += 1;
                    Ok(Node::Group(self.groups, Box::new(inner)))
                } else {
                    Ok(Node::Group(0, Box::new(inner)))
                }
            }
            '[' => self.parse_class(),
            '\\' => self.parse_escape(),
            ')' => Err("unmatched )".into()),
            '*' | '+' | '?' => Err(format!("nothing to repeat before '{}'", c)),
            _ => Ok(Node::Char(c)),
        }
    }
    fn parse_escape(&mut self) -> Result<Node, String> {
        let c = self.next().ok_or_else(|| "trailing backslash".to_string())?;
        Ok(match c {
            'd' => Node::Class { neg: false, ranges: vec![('0', '9')], specials: vec![] },
            'D' => Node::Class { neg: true, ranges: vec![('0', '9')], specials: vec![] },
            'w' => Node::Class { neg: false, ranges: vec![('a', 'z'), ('A', 'Z'), ('0', '9'), ('_', '_')], specials: vec![] },
            'W' => Node::Class { neg: true, ranges: vec![('a', 'z'), ('A', 'Z'), ('0', '9'), ('_', '_')], specials: vec![] },
            's' => Node::Class { neg: false, ranges: vec![(' ', ' '), ('\t', '\t')], specials: vec!['\n', '\r'] },
            'S' => Node::Class { neg: true, ranges: vec![(' ', ' '), ('\t', '\t')], specials: vec!['\n', '\r'] },
            'n' => Node::Char('\n'),
            'r' => Node::Char('\r'),
            't' => Node::Char('\t'),
            '0' => Node::Char('\0'),
            'x' => {
                let mut hex = String::new();
                for _ in 0..2 {
                    if let Some(h) = self.peek() {
                        if h.is_ascii_hexdigit() {
                            hex.push(h);
                            self.next();
                        }
                    }
                }
                let v = u32::from_str_radix(&hex, 16).unwrap_or(0);
                Node::Char(char::from_u32(v).unwrap_or('\0'))
            }
            'b' => Node::Char('\u{0008}'),
            other => Node::Char(other),
        })
    }
    fn parse_class(&mut self) -> Result<Node, String> {
        let mut neg = false;
        if self.peek() == Some('^') {
            neg = true;
            self.next();
        }
        let mut ranges = Vec::new();
        let mut specials = Vec::new();
        let mut first = true;
        loop {
            let c = self.next().ok_or_else(|| "missing ]".to_string())?;
            if c == ']' && !first {
                break;
            }
            first = false;
            let ch = if c == '\\' {
                let e = self.next().ok_or_else(|| "missing ]".to_string())?;
                match e {
                    'd' => {
                        ranges.push(('0', '9'));
                        continue;
                    }
                    'w' => {
                        ranges.extend([('a', 'z'), ('A', 'Z'), ('0', '9'), ('_', '_')]);
                        continue;
                    }
                    's' => {
                        ranges.extend([(' ', ' '), ('\t', '\t')]);
                        specials.extend(['\n', '\r']);
                        continue;
                    }
                    'n' => '\n',
                    'r' => '\r',
                    't' => '\t',
                    other => other,
                }
            } else {
                c
            };
            if self.peek() == Some('-') && self.chars.get(self.pos + 1).copied() != Some(']') {
                self.next();
                let c2 = self.next().ok_or_else(|| "missing ]".to_string())?;
                ranges.push((ch, c2));
            } else {
                ranges.push((ch, ch));
            }
        }
        Ok(Node::Class { neg, ranges, specials })
    }
}

pub struct Regex {
    root: Node,
    ngroups: usize,
}

impl Regex {
    pub fn compile(pattern: &str) -> Result<Regex, String> {
        let mut p = Parser { chars: pattern.chars().collect(), pos: 0, groups: 0 };
        let root = p.parse_alt()?;
        if p.pos < p.chars.len() {
            return Err("unexpected )".into());
        }
        Ok(Regex { root, ngroups: p.groups })
    }

    fn class_match(neg: bool, ranges: &[(char, char)], specials: &[char], c: char) -> bool {
        let mut hit = specials.contains(&c);
        if !hit {
            for &(a, b) in ranges {
                if c >= a && c <= b {
                    hit = true;
                    break;
                }
            }
        }
        hit != neg
    }

    fn m(
        &self,
        node: &Node,
        chars: &[char],
        pos: usize,
        caps: &std::cell::RefCell<Vec<Option<(usize, usize)>>>,
        k: &mut dyn FnMut(usize) -> bool,
    ) -> bool {
        match node {
            Node::Empty => k(pos),
            Node::Char(c) => pos < chars.len() && chars[pos] == *c && k(pos + 1),
            Node::Any => pos < chars.len() && chars[pos] != '\n' && k(pos + 1),
            Node::Class { neg, ranges, specials } => {
                pos < chars.len() && Self::class_match(*neg, ranges, specials, chars[pos]) && k(pos + 1)
            }
            Node::Start => {
                let ok = pos == 0 || chars[pos - 1] == '\n';
                ok && k(pos)
            }
            Node::End => {
                let ok = pos == chars.len() || chars[pos] == '\n';
                ok && k(pos)
            }
            Node::Group(idx, inner) => {
                if *idx == 0 {
                    return self.m(inner, chars, pos, caps, k);
                }
                let start = pos;
                let mut cont = |p: usize| {
                    let prev = caps.borrow()[*idx];
                    caps.borrow_mut()[*idx] = Some((start, p));
                    if k(p) {
                        true
                    } else {
                        caps.borrow_mut()[*idx] = prev;
                        false
                    }
                };
                self.m(inner, chars, pos, caps, &mut cont)
            }
            Node::Seq(seq) => self.m_seq(seq, 0, chars, pos, caps, k),
            Node::Alt(alts) => {
                for a in alts {
                    if self.m(a, chars, pos, caps, k) {
                        return true;
                    }
                }
                false
            }
            Node::Repeat { node, min, max, greedy } => self.m_repeat(node, *min, *max, *greedy, 0, chars, pos, caps, k),
        }
    }

    fn m_seq(
        &self,
        seq: &[Node],
        i: usize,
        chars: &[char],
        pos: usize,
        caps: &std::cell::RefCell<Vec<Option<(usize, usize)>>>,
        k: &mut dyn FnMut(usize) -> bool,
    ) -> bool {
        if i >= seq.len() {
            return k(pos);
        }
        let mut cont = |p: usize| self.m_seq(seq, i + 1, chars, p, caps, k);
        self.m(&seq[i], chars, pos, caps, &mut cont)
    }

    #[allow(clippy::too_many_arguments)]
    fn m_repeat(
        &self,
        node: &Node,
        min: usize,
        max: Option<usize>,
        greedy: bool,
        count: usize,
        chars: &[char],
        pos: usize,
        caps: &std::cell::RefCell<Vec<Option<(usize, usize)>>>,
        k: &mut dyn FnMut(usize) -> bool,
    ) -> bool {
        let can_more = max.map(|m| count < m).unwrap_or(true);
        if count < min {
            let mut cont = |p: usize| {
                if p == pos {
                    return false;
                }
                self.m_repeat(node, min, max, greedy, count + 1, chars, p, caps, k)
            };
            return self.m(node, chars, pos, caps, &mut cont);
        }
        if greedy {
            if can_more {
                let mut cont = |p: usize| {
                    if p == pos {
                        return false;
                    }
                    self.m_repeat(node, min, max, greedy, count + 1, chars, p, caps, k)
                };
                if self.m(node, chars, pos, caps, &mut cont) {
                    return true;
                }
            }
            k(pos)
        } else {
            if k(pos) {
                return true;
            }
            if can_more {
                let mut cont = |p: usize| {
                    if p == pos {
                        return false;
                    }
                    self.m_repeat(node, min, max, greedy, count + 1, chars, p, caps, k)
                };
                return self.m(node, chars, pos, caps, &mut cont);
            }
            false
        }
    }

    /// Find the first match at or after `from` (byte offset). Returns the match byte range and
    /// the byte ranges of every capturing group (relative to the start of the match).
    pub fn find_from_caps(&self, text: &str, from: usize) -> Option<(usize, usize, Vec<Option<(usize, usize)>>)> {
        let from = text.floor_char_boundary_safe(from);
        let chars: Vec<char> = text[from..].chars().collect();
        let mut byte_at: Vec<usize> = text[from..].char_indices().map(|(i, _)| from + i).collect();
        byte_at.push(text.len());
        for start in 0..=chars.len() {
            let caps = std::cell::RefCell::new(vec![None; self.ngroups + 1]);
            let mut end_pos: Option<usize> = None;
            {
                let mut k = |p: usize| {
                    end_pos = Some(p);
                    true
                };
                if self.m(&self.root, &chars, start, &caps, &mut k) {
                    let s = byte_at[start];
                    let e = byte_at[end_pos.unwrap_or(start)];
                    let mut out = Vec::with_capacity(self.ngroups);
                    for slot in caps.borrow().iter().skip(1) {
                        out.push(slot.map(|(a, b)| (byte_at[a] - s, byte_at[b] - s)));
                    }
                    return Some((s, e, out));
                }
            }
        }
        None
    }

    /// Find the first match at or after `from` (byte offset). Returns byte range.
    pub fn find_from(&self, text: &str, from: usize) -> Option<(usize, usize)> {
        self.find_from_caps(text, from).map(|(s, e, _)| (s, e))
    }
}

trait FloorBoundary {
    fn floor_char_boundary_safe(&self, i: usize) -> usize;
}
impl FloorBoundary for str {
    fn floor_char_boundary_safe(&self, i: usize) -> usize {
        let mut p = i.min(self.len());
        while p > 0 && !self.is_char_boundary(p) {
            p -= 1;
        }
        p
    }
}

pub fn expand_extended(q: &str) -> String {
    let chars: Vec<char> = q.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '\\' && i + 1 < chars.len() {
            let c = chars[i + 1];
            match c {
                'n' => {
                    out.push('\n');
                    i += 2;
                    continue;
                }
                'r' => {
                    out.push('\r');
                    i += 2;
                    continue;
                }
                't' => {
                    out.push('\t');
                    i += 2;
                    continue;
                }
                '0' => {
                    out.push('\0');
                    i += 2;
                    continue;
                }
                '\\' => {
                    out.push('\\');
                    i += 2;
                    continue;
                }
                'x' if i + 3 < chars.len() => {
                    let hex: String = chars[i + 2..i + 4].iter().collect();
                    if let Ok(v) = u32::from_str_radix(&hex, 16) {
                        if let Some(ch) = char::from_u32(v) {
                            out.push(ch);
                            i += 4;
                            continue;
                        }
                    }
                }
                _ => {}
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn whole_word_ok(text: &str, s: usize, e: usize) -> bool {
    if s == e {
        return true;
    }
    let before = text[..s].chars().next_back();
    let after = text[e..].chars().next();
    let first = text[s..e].chars().next().unwrap_or(' ');
    let last = text[s..e].chars().next_back().unwrap_or(' ');
    let ok_before = !(before.map(|c| is_word_char(c) && is_word_char(first)).unwrap_or(false));
    let ok_after = !(after.map(|c| is_word_char(c) && is_word_char(last)).unwrap_or(false));
    ok_before && ok_after
}

fn find_literal_from(text: &str, needle: &str, from: usize, match_case: bool) -> Option<usize> {
    if needle.is_empty() {
        return None;
    }
    let hay = &text[from..];
    if match_case {
        return hay.find(needle).map(|p| from + p);
    }
    let nb = needle.as_bytes();
    let hb = hay.as_bytes();
    if nb.len() > hb.len() {
        return None;
    }
    let first = nb[0].to_ascii_lowercase();
    let mut i = 0usize;
    while i + nb.len() <= hb.len() {
        if hb[i].to_ascii_lowercase() == first {
            let mut ok = true;
            for j in 1..nb.len() {
                if hb[i + j].to_ascii_lowercase() != nb[j].to_ascii_lowercase() {
                    ok = false;
                    break;
                }
            }
            if ok {
                return Some(from + i);
            }
        }
        i += 1;
    }
    None
}

/// Find the next match at or after `from`, also returning capturing group ranges (relative to
/// the start of the match; empty for non-regex modes).
pub fn find_next_caps(text: &str, opts: &SearchOpts, from: usize) -> Result<Option<(usize, usize, Caps)>, String> {
    let from = text.floor_char_boundary_safe(from);
    let one = |start: usize| -> Result<Option<(usize, usize, Caps)>, String> {
        match opts.mode {
            SearchMode::Regex => {
                let re = Regex::compile(&opts.query)?;
                let mut cur = start;
                loop {
                    let m = re.find_from_caps(text, cur);
                    match m {
                        Some((s, e, caps)) if s == e && !opts.query.is_empty() && e <= text.len() => {
                            if !opts.whole_word || whole_word_ok(text, s, e) {
                                return Ok(Some((s, e, caps)));
                            }
                            let nc = text[e..].chars().next();
                            cur = e + nc.map(|c| c.len_utf8()).unwrap_or(1);
                            if cur > text.len() {
                                return Ok(None);
                            }
                        }
                        Some((s, e, caps)) => {
                            if opts.whole_word && !whole_word_ok(text, s, e) {
                                cur = e;
                                if cur > text.len() {
                                    return Ok(None);
                                }
                                continue;
                            }
                            return Ok(Some((s, e, caps)));
                        }
                        None => return Ok(None),
                    }
                }
            }
            SearchMode::Extended => {
                let needle = expand_extended(&opts.query);
                if needle.is_empty() {
                    return Ok(None);
                }
                let mut cur = start;
                while cur <= text.len() {
                    match find_literal_from(text, &needle, cur, opts.match_case) {
                        Some(p) => {
                            let e = p + needle.len();
                            if !opts.whole_word || whole_word_ok(text, p, e) {
                                return Ok(Some((p, e, Vec::new())));
                            }
                            cur = e;
                        }
                        None => return Ok(None),
                    }
                }
                Ok(None)
            }
            SearchMode::Normal => {
                if opts.query.is_empty() {
                    return Ok(None);
                }
                let mut cur = start;
                while cur <= text.len() {
                    match find_literal_from(text, &opts.query, cur, opts.match_case) {
                        Some(p) => {
                            let e = p + opts.query.len();
                            if !opts.whole_word || whole_word_ok(text, p, e) {
                                return Ok(Some((p, e, Vec::new())));
                            }
                            let nc = text[e..].chars().next();
                            cur = e + nc.map(|c| c.len_utf8()).unwrap_or(1);
                            if cur > text.len() {
                                return Ok(None);
                            }
                        }
                        None => return Ok(None),
                    }
                }
                Ok(None)
            }
        }
    };
    if let Some(m) = one(from)? {
        return Ok(Some(m));
    }
    if opts.wrap && from > 0 {
        return one(0);
    }
    Ok(None)
}

/// Find the next match at or after `from`. If `wrap` is set, search from the beginning when
/// nothing is found after `from`.
pub fn find_next(text: &str, opts: &SearchOpts, from: usize) -> Result<Option<(usize, usize)>, String> {
    Ok(find_next_caps(text, opts, from)?.map(|(s, e, _)| (s, e)))
}

/// Find all matches inside `range` (byte range). Capped at `limit`.
pub fn find_all_range(text: &str, opts: &SearchOpts, range: (usize, usize), limit: usize) -> Result<Vec<(usize, usize)>, String> {
    let mut out: Vec<(usize, usize)> = Vec::new();
    let sub = &text[range.0..range.1];
    let mut opts2 = opts.clone();
    opts2.wrap = false;
    let mut from = 0usize;
    let mut guard = 0usize;
    while out.len() < limit && guard < limit * 4 + 16 {
        guard += 1;
        match find_next(sub, &opts2, from)? {
            Some((s, e)) => {
                out.push((range.0 + s, range.0 + e));
                if e == s {
                    let nc = sub[e..].chars().next();
                    from = e + nc.map(|c| c.len_utf8()).unwrap_or(1);
                    if from > sub.len() {
                        break;
                    }
                } else {
                    from = e;
                }
            }
            None => break,
        }
    }
    Ok(out)
}

pub fn find_all_in_doc(doc: &Document, opts: &SearchOpts, limit: usize) -> Result<Vec<(usize, usize)>, String> {
    find_all_range(&doc.text, opts, (0, doc.text.len()), limit)
}

/// Capturing group byte ranges, relative to the start of the matched text.
pub type Caps = Vec<Option<(usize, usize)>>;

/// Compute the replacement text for one match.
/// - Normal: literal replacement.
/// - Extended: `\n`, `\r`, `\t`, `\0`, `\xHH`, `\\`.
/// - Regex: `$1`..`$9`, `${1}`, `\1`..`\9` expand to captured groups, `$0` to the whole match;
///   `$$` is a literal `$` and `\n`, `\r`, `\t`, `\\` are also understood.
pub fn expand_replacement(opts: &SearchOpts, replace_with: &str, matched: &str, caps: &[Option<(usize, usize)>]) -> String {
    match opts.mode {
        SearchMode::Extended => expand_extended(replace_with),
        SearchMode::Normal => replace_with.to_string(),
        SearchMode::Regex => {
            let chars: Vec<char> = replace_with.chars().collect();
            let mut out = String::new();
            let mut i = 0usize;
            while i < chars.len() {
                let c = chars[i];
                if c == '$' && i + 1 < chars.len() {
                    let n = chars[i + 1];
                    if n == '$' {
                        out.push('$');
                        i += 2;
                        continue;
                    }
                    if n == '{' {
                        let mut j = i + 2;
                        let mut num = String::new();
                        while j < chars.len() && chars[j].is_ascii_digit() {
                            num.push(chars[j]);
                            j += 1;
                        }
                        if !num.is_empty() && j < chars.len() && chars[j] == '}' {
                            let idx: usize = num.parse().unwrap_or(usize::MAX);
                            push_group(&mut out, idx, matched, caps);
                            i = j + 1;
                            continue;
                        }
                    } else if let Some(d) = n.to_digit(10) {
                        push_group(&mut out, d as usize, matched, caps);
                        i += 2;
                        continue;
                    }
                } else if c == '\\' && i + 1 < chars.len() {
                    let n = chars[i + 1];
                    match n {
                        '\\' => {
                            out.push('\\');
                            i += 2;
                            continue;
                        }
                        '$' => {
                            out.push('$');
                            i += 2;
                            continue;
                        }
                        'n' => {
                            out.push('\n');
                            i += 2;
                            continue;
                        }
                        'r' => {
                            out.push('\r');
                            i += 2;
                            continue;
                        }
                        't' => {
                            out.push('\t');
                            i += 2;
                            continue;
                        }
                        _ => {
                            if let Some(d) = n.to_digit(10) {
                                push_group(&mut out, d as usize, matched, caps);
                                i += 2;
                                continue;
                            }
                        }
                    }
                }
                out.push(c);
                i += 1;
            }
            out
        }
    }
}

fn push_group(out: &mut String, idx: usize, matched: &str, caps: &[Option<(usize, usize)>]) {
    if idx == 0 {
        out.push_str(matched);
        return;
    }
    // `caps` is zero-based (caps[0] is group 1), while references like $1 / \1 are one-based.
    if let Some(Some((s, e))) = idx.checked_sub(1).and_then(|i| caps.get(i)) {
        if s <= e && *e <= matched.len() && matched.is_char_boundary(*s) && matched.is_char_boundary(*e) {
            out.push_str(&matched[*s..*e]);
        }
    }
}

/// Compute the replace text for a match when no capture information is available.
pub fn replacement_text(opts: &SearchOpts, replace_with: &str) -> String {
    expand_replacement(opts, replace_with, "", &[])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opts(q: &str, mode: SearchMode) -> SearchOpts {
        SearchOpts { query: q.to_string(), match_case: false, whole_word: false, wrap: false, mode, in_selection: false }
    }

    #[test]
    fn literal_search_and_replace() {
        let o = opts("score", SearchMode::Normal);
        let text = "score = 1; my_score = 2; SCORE = 3;";
        let all = find_all_range(text, &o, (0, text.len()), 100).unwrap();
        assert_eq!(all, vec![(0, 5), (14, 19), (25, 30)]);
        let mut o2 = o.clone();
        o2.match_case = true;
        let all2 = find_all_range(text, &o2, (0, text.len()), 100).unwrap();
        assert_eq!(all2, vec![(0, 5), (14, 19)]);
    }

    #[test]
    fn whole_word() {
        let mut o = opts("cat", SearchMode::Normal);
        o.whole_word = true;
        let text = "cat catalog concatenate cat.";
        let all = find_all_range(text, &o, (0, text.len()), 100).unwrap();
        assert_eq!(all, vec![(0, 3), (24, 27)]);
    }

    #[test]
    fn extended_search() {
        let o = opts("a\\nb", SearchMode::Extended);
        let text = "xx a\nb yy";
        assert_eq!(find_next(text, &o, 0).unwrap(), Some((3, 6)));
        assert_eq!(expand_extended("\\x41\\t\\n"), "A\t\n");
    }

    #[test]
    fn regex_captures_and_replacement() {
        let o = opts("(\\w+)\\s*=\\s*(\\d+)", SearchMode::Regex);
        let text = "alpha = 10, beta=20, gamma = 30";
        let all = find_all_range(text, &o, (0, text.len()), 100).unwrap();
        assert_eq!(all.len(), 3);
        let (s, e, caps) = find_next_caps(text, &o, 0).unwrap().unwrap();
        assert_eq!(&text[s..e], "alpha = 10");
        let repl = expand_replacement(&o, "$2 <- $1", &text[s..e], &caps);
        assert_eq!(repl, "10 <- alpha");
        let repl2 = expand_replacement(&o, "\\2:$1", &text[s..e], &caps);
        assert_eq!(repl2, "10:alpha");
        let repl3 = expand_replacement(&o, "[$0]", &text[s..e], &caps);
        assert_eq!(repl3, "[alpha = 10]");
    }

    #[test]
    fn regex_features() {
        assert_eq!(find_next("abc123def", &opts("\\d+", SearchMode::Regex), 0).unwrap(), Some((3, 6)));
        assert_eq!(find_next("foo bar baz", &opts("ba[rz]", SearchMode::Regex), 0).unwrap(), Some((4, 7)));
        assert_eq!(find_next("aaaaab", &opts("a+?b", SearchMode::Regex), 0).unwrap(), Some((0, 6)));
        assert_eq!(find_next("x = 1\ny = 2", &opts("^y", SearchMode::Regex), 0).unwrap(), Some((6, 7)));
        assert!(find_next("abc", &opts("(", SearchMode::Regex), 0).is_err());
    }

    #[test]
    fn non_capturing_group_has_no_slot() {
        let o = opts("(?:ab)(c)", SearchMode::Regex);
        let text = "abc";
        let (s, e, caps) = find_next_caps(text, &o, 0).unwrap().unwrap();
        assert_eq!((s, e), (0, 3));
        assert_eq!(caps.len(), 1);
        assert_eq!(caps[0], Some((2, 3)));
    }
}
