//! 读、写这个扩展用得到的那一点 JSON：核心发来的每一行是一个对象，这里只取最外层的 `id`（原样的一段，回答时照抄）、
//! `method`（字符串）和 `error`（有没有）。别的字段整段跳过，不解析。

/// 一条消息里用得到的几样。
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Message<'a> {
    /// `id` 原样的那一段 JSON（字符串带着引号）；通知没有。
    pub id: Option<&'a str>,
    /// 请求、通知的方法名。
    pub method: Option<String>,
    /// 回应里的 `error` 原样的那一段；成功的回应没有。
    pub error: Option<&'a str>,
}

/// 读一行。不是一个完整的 JSON 对象时返回 `None`。
pub fn message(line: &str) -> Option<Message<'_>> {
    let mut at = Reader { text: line, pos: 0 };
    let mut found = Message::default();
    at.space();
    at.expect(b'{')?;
    at.space();
    if at.peek() == Some(b'}') {
        at.pos += 1;
        return at.end().then_some(found);
    }
    loop {
        at.space();
        let key = at.string()?;
        at.space();
        at.expect(b':')?;
        at.space();
        let start = at.pos;
        at.value()?;
        let raw = &line[start..at.pos];
        match key.as_str() {
            "id" => found.id = Some(raw),
            "method" => found.method = Some(Reader { text: raw, pos: 0 }.string()?),
            "error" => found.error = Some(raw),
            _ => {}
        }
        at.space();
        match at.next()? {
            b',' => {}
            b'}' => return at.end().then_some(found),
            _ => return None,
        }
    }
}

/// 把 `text` 写成一个 JSON 字符串（带引号）。
pub fn string(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if u32::from(c) < 0x20 => {
                let code = u32::from(c);
                out.push_str("\\u00");
                out.push(char::from(b"0123456789abcdef"[(code >> 4) as usize]));
                out.push(char::from(b"0123456789abcdef"[(code & 0xf) as usize]));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

struct Reader<'a> {
    text: &'a str,
    pos: usize,
}

impl Reader<'_> {
    fn peek(&self) -> Option<u8> {
        self.text.as_bytes().get(self.pos).copied()
    }

    fn next(&mut self) -> Option<u8> {
        let byte = self.peek()?;
        self.pos += 1;
        Some(byte)
    }

    fn expect(&mut self, byte: u8) -> Option<()> {
        (self.next()? == byte).then_some(())
    }

    fn space(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.pos += 1;
        }
    }

    /// 后面只剩空白。
    fn end(&mut self) -> bool {
        self.space();
        self.pos == self.text.len()
    }

    /// 读一个字符串，解开转义。
    fn string(&mut self) -> Option<String> {
        self.expect(b'"')?;
        let mut out = String::new();
        loop {
            let rest = self.text.get(self.pos..)?;
            let stop = rest.find(['"', '\\'])?;
            out.push_str(&rest[..stop]);
            self.pos += stop;
            if self.next()? == b'"' {
                return Some(out);
            }
            match self.next()? {
                b'"' => out.push('"'),
                b'\\' => out.push('\\'),
                b'/' => out.push('/'),
                b'b' => out.push('\u{8}'),
                b'f' => out.push('\u{c}'),
                b'n' => out.push('\n'),
                b'r' => out.push('\r'),
                b't' => out.push('\t'),
                b'u' => {
                    let hex = self.text.get(self.pos..self.pos + 4)?;
                    self.pos += 4;
                    // 代理对拆成两半时各算一个替换字符：这里只拿方法名比较，用不到它们。
                    out.push(
                        char::from_u32(u32::from_str_radix(hex, 16).ok()?).unwrap_or('\u{fffd}'),
                    );
                }
                _ => return None,
            }
        }
    }

    /// 跳过一个值。
    fn value(&mut self) -> Option<()> {
        match self.peek()? {
            b'"' => self.string().map(drop),
            b'{' | b'[' => self.nested(),
            _ => {
                let start = self.pos;
                while matches!(self.peek(), Some(b) if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'+' | b'.'))
                {
                    self.pos += 1;
                }
                (self.pos > start).then_some(())
            }
        }
    }

    /// 跳过一个对象或数组：括号要配对，字符串里的不算。
    fn nested(&mut self) -> Option<()> {
        let mut open = Vec::new();
        loop {
            match self.peek()? {
                b'"' => {
                    self.string()?;
                    continue;
                }
                b'{' => open.push(b'}'),
                b'[' => open.push(b']'),
                close @ (b'}' | b']') => {
                    if open.pop()? != close {
                        return None;
                    }
                    if open.is_empty() {
                        self.pos += 1;
                        return Some(());
                    }
                }
                _ => {}
            }
            self.pos += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_request() {
        let line = r#"{"jsonrpc":"2.0","id":17,"method":"tool.call","params":{"tool":"x","args":{"a":["}",{"b":"\"]"}]}}}"#;
        let got = message(line).expect("a message");
        assert_eq!(got.id, Some("17"));
        assert_eq!(got.method.as_deref(), Some("tool.call"));
        assert_eq!(got.error, None);
    }

    #[test]
    fn reads_a_response_with_error_and_string_id() {
        let line = r#" {"jsonrpc":"2.0","id":"hello","error":{"code":-32000,"message":"no","data":{"reason":"x"}}} "#;
        let got = message(line).expect("a message");
        assert_eq!(got.id, Some(r#""hello""#));
        assert_eq!(got.method, None);
        assert_eq!(
            got.error,
            Some(r#"{"code":-32000,"message":"no","data":{"reason":"x"}}"#)
        );
    }

    #[test]
    fn reads_escapes_and_non_ascii() {
        let line = r#"{"method":"a.b","params":{"text":"提交 ✓ \\ \n"},"id":null}"#;
        let got = message(line).expect("a message");
        assert_eq!(got.method.as_deref(), Some("a.b"));
        assert_eq!(got.id, Some("null"));
    }

    #[test]
    fn rejects_broken_lines() {
        for line in [
            "",
            "[]",
            "{",
            r#"{"id":}"#,
            r#"{"id":1"#,
            r#"{"id":1}x"#,
            r#"{"a":"\q"}"#,
            r#"{"a":[}"#,
        ] {
            assert_eq!(message(line), None, "{line}");
        }
        assert_eq!(message("{}"), Some(Message::default()));
    }

    #[test]
    fn writes_strings() {
        assert_eq!(string("a\"b\\c\nd\u{1}提交"), r#""a\"b\\c\nd\u0001提交""#);
    }
}
