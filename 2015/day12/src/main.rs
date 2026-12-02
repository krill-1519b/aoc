use std::fs;

enum Json {
    Num(i64),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
    Null,
    True,
    False,
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn new(input: &'a str) -> Self {
        Parser {
            bytes: input.as_bytes(),
            pos: 0,
        }
    }

    fn skip_ws(&mut self) {
        while let Some(&b) = self.bytes.get(self.pos) {
            if b == b' ' || b == b'\t' || b == b'\n' || b == b'\r' {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn expect(&mut self, expected: u8) -> Result<(), String> {
        match self.peek() {
            Some(b) if b == expected => {
                self.pos += 1;
                Ok(())
            }
            other => Err(format!(
                "expected '{}' at byte {}, found {:?}",
                expected as char, self.pos, other
            )),
        }
    }

    fn parse_value(&mut self) -> Result<Json, String> {
        self.skip_ws();
        match self.peek().ok_or("unexpected end of input")? {
            b'{' => self.parse_object(),
            b'[' => self.parse_array(),
            b'"' => Ok(Json::Str(self.parse_string()?)),
            b't' => {
                self.expect_literal("true")?;
                Ok(Json::True)
            }
            b'f' => {
                self.expect_literal("false")?;
                Ok(Json::False)
            }
            b'n' => {
                self.expect_literal("null")?;
                Ok(Json::Null)
            }
            b'-' | b'0'..=b'9' => self.parse_number(),
            other => Err(format!("unexpected byte {} at position {}", other, self.pos)),
        }
    }

    fn expect_literal(&mut self, literal: &str) -> Result<(), String> {
        for (i, b) in literal.bytes().enumerate() {
            match self.bytes.get(self.pos + i) {
                Some(&got) if got == b => {}
                _ => return Err(format!("invalid literal at byte {}", self.pos)),
            }
        }
        self.pos += literal.len();
        Ok(())
    }

    fn parse_string(&mut self) -> Result<String, String> {
        self.expect(b'"')?;
        let mut out = String::new();
        loop {
            match self
                .bytes
                .get(self.pos)
                .ok_or("unterminated string")?
            {
                b'"' => {
                    self.pos += 1;
                    return Ok(out);
                }
                b'\\' => {
                    self.pos += 1;
                    let escape = *self
                        .bytes
                        .get(self.pos)
                        .ok_or("unterminated escape")?;
                    self.pos += 1;
                    match escape {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000C}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let hi = self.parse_hex4()?;
                            let ch = if (0xD800..0xDC00).contains(&hi)
                                && self.peek() == Some(b'\\')
                                && self.bytes.get(self.pos + 1) == Some(&b'u')
                            {
                                self.pos += 2;
                                let lo = self.parse_hex4()?;
                                let cp =
                                    0x10000 + (((hi - 0xD800) as u32) << 10) + (lo - 0xDC00) as u32;
                                char::from_u32(cp).ok_or("bad surrogate pair")?
                            } else {
                                char::from_u32(hi as u32).ok_or("bad \\u escape")?
                            };
                            out.push(ch);
                        }
                        other => return Err(format!("bad escape \\{}", other as char)),
                    }
                }
                other => {
                    // UTF-8 pass-through: copy whole code point verbatim.
                    let len = utf8_len(*other).ok_or("bad UTF-8 byte")?;
                    let chunk = self
                        .bytes
                        .get(self.pos..self.pos + len)
                        .ok_or("truncated UTF-8 sequence")?;
                    out.push_str(std::str::from_utf8(chunk).map_err(|e| e.to_string())?);
                    self.pos += len;
                }
            }
        }
    }

    fn parse_hex4(&mut self) -> Result<u16, String> {
        let mut val: u16 = 0;
        for _ in 0..4 {
            let b = *self
                .bytes
                .get(self.pos)
                .ok_or("truncated \\u escape")?;
            let d = (b as char)
                .to_digit(16)
                .ok_or("non-hex digit in \\u escape")? as u16;
            val = val.wrapping_mul(16).wrapping_add(d);
            self.pos += 1;
        }
        Ok(val)
    }

    fn parse_number(&mut self) -> Result<Json, String> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        while let Some(b) = self.peek() {
            if b.is_ascii_digit() {
                self.pos += 1;
            } else {
                break;
            }
        }
        if self.peek() == Some(b'.')
            || self.peek() == Some(b'e')
            || self.peek() == Some(b'E')
        {
            return Err(format!("non-integer number at byte {}", start));
        }
        let text = std::str::from_utf8(&self.bytes[start..self.pos]).unwrap();
        text.parse::<i64>()
            .map(Json::Num)
            .map_err(|_| format!("number overflow at byte {}", start))
    }

    fn parse_array(&mut self) -> Result<Json, String> {
        self.expect(b'[')?;
        let mut items = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Ok(Json::Arr(items));
        }
        loop {
            items.push(self.parse_value()?);
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    return Ok(Json::Arr(items));
                }
                other => {
                    return Err(format!(
                        "expected ',' or ']]' in array, found {:?}",
                        other
                    ))
                }
            }
        }
    }

    fn parse_object(&mut self) -> Result<Json, String> {
        self.expect(b'{')?;
        let mut pairs = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Ok(Json::Obj(pairs));
        }
        loop {
            let key = self.parse_string()?;
            self.skip_ws();
            self.expect(b':')?;
            let value = self.parse_value()?;
            pairs.push((key, value));
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    return Ok(Json::Obj(pairs));
                }
                other => {
                    return Err(format!(
                        "expected ',' or '}}' in object, found {:?}",
                        other
                    ))
                }
            }
        }
    }
}

fn utf8_len(first: u8) -> Option<usize> {
    if first < 0x80 {
        Some(1)
    } else if first >> 5 == 0b110 {
        Some(2)
    } else if first >> 4 == 0b1110 {
        Some(3)
    } else if first >> 3 == 0b11110 {
        Some(4)
    } else {
        None
    }
}

fn parse_json(input: &str) -> Result<Json, String> {
    let mut p = Parser::new(input);
    let v = p.parse_value()?;
    p.skip_ws();
    if p.pos != p.bytes.len() {
        return Err(format!("trailing data at byte {}", p.pos));
    }
    Ok(v)
}

/// Sum of every number in the document.
fn sum_all(json: &Json) -> i64 {
    match json {
        Json::Num(n) => *n,
        Json::Arr(items) => items.iter().map(sum_all).sum(),
        Json::Obj(pairs) => pairs.iter().map(|(_, v)| sum_all(v)).sum(),
        _ => 0,
    }
}

/// An object is ignored iff one of its direct properties carries the value `"red"`.
fn has_red_property(obj: &[(String, Json)]) -> bool {
    obj.iter()
        .any(|(_, v)| matches!(v, Json::Str(s) if s == "red"))
}

/// Sum of numbers, ignoring everything inside objects that carry a `"red"` key.
fn sum_skipping_red(json: &Json) -> i64 {
    match json {
        Json::Num(n) => *n,
        Json::Arr(items) => items.iter().map(sum_skipping_red).sum(),
        Json::Obj(pairs) => {
            if has_red_property(pairs) {
                0
            } else {
                pairs.iter().map(|(_, v)| sum_skipping_red(v)).sum()
            }
        }
        _ => 0,
    }
}

fn load_input() -> String {
    let candidates = [
        std::path::PathBuf::from("input.txt"),
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("input.txt"),
    ];
    for path in candidates {
        if path.is_file() {
            return fs::read_to_string(path).expect("failed to read input.txt");
        }
    }
    panic!("input.txt not found next to cwd or crate root");
}

fn main() {
    let input = load_input();
    let doc = parse_json(&input).expect("invalid JSON in input.txt");
    println!("Part A (sum of all numbers) : {}", sum_all(&doc));
    println!(
        "Part B (sum, ignoring objects with a \"red\" property) : {}",
        sum_skipping_red(&doc)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn part_a(text: &str) -> i64 {
        sum_all(&parse_json(text).unwrap())
    }

    // Examples straight from the live puzzle statement, Part One.
    #[test]
    fn part_one_examples() {
        assert_eq!(part_a("[1,2,3]"), 6);
        assert_eq!(part_a("{\"a\":2,\"b\":4}"), 6);
        assert_eq!(part_a("[[[3]]]"), 3);
        assert_eq!(part_a("{\"a\":{\"b\":4},\"c\":-1}"), 3);
        assert_eq!(part_a("{\"a\":[-1,1]}"), 0);
        assert_eq!(part_a("[-1,{\"a\":1}]"), 0);
        assert_eq!(part_a("[]"), 0);
        assert_eq!(part_a("{}"), 0);
    }

    #[test]
    fn strings_are_not_numbers() {
        // Statement guarantees no strings containing numbers; still, a string
        // must never contribute to the sum.
        assert_eq!(part_a(r#"["12", "abc"]"#), 0);
        assert_eq!(part_a(r#"[{"a":"-7"}, 5]"#), 5);
    }

    #[test]
    fn part_two_examples() {
        // Examples straight from the live puzzle statement, Part Two: ignore any
        // object (and all of its children) which has any property with the value "red".
        let part_b = |text: &str| sum_skipping_red(&parse_json(text).unwrap());
        assert_eq!(part_b("[1,2,3]"), 6);
        assert_eq!(part_b(r#"[1,{"c":"red","b":2},3]"#), 4);
        assert_eq!(part_b(r#"{"d":"red","e":[1,2,3,4],"f":5}"#), 0);
        assert_eq!(part_b(r#"[1,"red",5]"#), 6);
    }

    #[test]
    fn red_value_anywhere_in_object_counts_but_not_key_name() {
        // The rule keys off values, so {"x":"red"} is ignored even though no key
        // is literally "red"; arrays are unaffected by "red" elements.
        let part_b = |text: &str| sum_skipping_red(&parse_json(text).unwrap());
        assert_eq!(part_b(r#"{"a":{"x":"red"},"b":7}"#), 7);
        assert_eq!(part_b(r#"[["red"], 9]"#), 9);
    }

    #[test]
    fn escaped_strings_parse() {
        assert_eq!(part_a(r#"[1,"he said \"hi\"" ]"#), 1);
        assert_eq!(part_a(r#"[2,"\u00e9\n\t\ufdef"]"#), 2);
    }
}