use std::fs;
use std::path::Path;

struct Parser<'a> {
    chars: Vec<char>,
    pos: usize,
    /// true: '+' binds tighter than '*' (part two); false: left-to-right.
    add_precedence: bool,
    _marker: std::marker::PhantomData<&'a ()>,
}

impl<'a> Parser<'a> {
    fn new(s: &str, add_precedence: bool) -> Self {
        Parser {
            chars: s.chars().collect(),
            pos: 0,
            add_precedence,
            _marker: std::marker::PhantomData,
        }
    }

    fn skip_ws(&mut self) {
        while self.pos < self.chars.len() && self.chars[self.pos].is_whitespace() {
            self.pos += 1;
        }
    }

    fn peek(&mut self) -> Option<char> {
        self.skip_ws();
        self.chars.get(self.pos).copied()
    }

    /// expr := product-of-sums when addition binds tighter (part two),
    /// otherwise a flat left-to-right chain.
    fn expr(&mut self) -> i64 {
        if self.add_precedence {
            return self.product_expr();
        }
        // Left-to-right: flat chain of + and * at the same precedence.
        let mut acc = self.atom();
        while matches!(self.peek(), Some('+') | Some('*')) {
            let op = self.chars[self.pos];
            self.pos += 1;
            let rhs = self.atom();
            acc = if op == '+' { acc + rhs } else { acc * rhs };
        }
        acc
    }

    fn product_expr(&mut self) -> i64 {
        let mut acc = self.sum_expr();
        while self.peek() == Some('*') {
            self.pos += 1;
            acc *= self.sum_expr();
        }
        acc
    }

    fn sum_expr(&mut self) -> i64 {
        let mut acc = self.atom();
        while self.peek() == Some('+') {
            self.pos += 1;
            acc += self.atom();
        }
        acc
    }

    fn atom(&mut self) -> i64 {
        match self.peek() {
            Some('(') => {
                self.pos += 1;
                let v = self.expr();
                assert_eq!(self.peek(), Some(')'));
                self.pos += 1;
                v
            }
            Some(c) if c.is_ascii_digit() => {
                let mut n = 0;
                while let Some(c) = self.peek() {
                    if c.is_ascii_digit() {
                        n = n * 10 + (c as i64 - '0' as i64);
                        self.pos += 1;
                    } else {
                        break;
                    }
                }
                n
            }
            other => panic!("unexpected char {other:?} at {}", self.pos),
        }
    }
}

fn evaluate(line: &str, add_precedence: bool) -> i64 {
    let mut p = Parser::new(line, add_precedence);
    let v = p.expr();
    assert_eq!(p.peek(), None, "trailing input in {line}");
    v
}

fn main() {
    let path = ["input.txt", concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt")]
        .iter()
        .map(|p| Path::new(p))
        .find(|p| p.exists())
        .expect("input.txt not found");
    let input = fs::read_to_string(path).unwrap();
    let lines: Vec<&str> = input.lines().filter(|l| !l.trim().is_empty()).collect();
    let sum_a: i64 = lines.iter().map(|l| evaluate(l, false)).sum();
    let sum_b: i64 = lines.iter().map(|l| evaluate(l, true)).sum();
    println!("Part A (sum, left-to-right) : {}", sum_a);
    println!("Part B (sum, addition first) : {}", sum_b);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_a_examples() {
        assert_eq!(evaluate("1 + 2 * 3 + 4 * 5 + 6", false), 71);
        assert_eq!(evaluate("1 + (2 * 3) + (4 * (5 + 6))", false), 51);
        assert_eq!(evaluate("2 * 3 + (4 * 5)", false), 26);
        assert_eq!(evaluate("5 + (8 * 3 + 9 + 3 * 4 * 3)", false), 437);
        assert_eq!(evaluate("5 * 9 * (7 * 3 * 3 + 9 * 3 + (8 + 6 * 4))", false), 12240);
        assert_eq!(evaluate("((2 + 4 * 9) * (6 + 9 * 8 + 6) + 6) + 2 + 4 * 2", false), 13632);
    }

    #[test]
    fn part_b_examples() {
        // All examples printed in the part-two statement.
        assert_eq!(evaluate("1 + 2 * 3 + 4 * 5 + 6", true), 231);
        assert_eq!(evaluate("1 + (2 * 3) + (4 * (5 + 6))", true), 51);
        assert_eq!(evaluate("2 * 3 + (4 * 5)", true), 46);
        assert_eq!(evaluate("5 + (8 * 3 + 9 + 3 * 4 * 3)", true), 1445);
        assert_eq!(evaluate("5 * 9 * (7 * 3 * 3 + 9 * 3 + (8 + 6 * 4))", true), 669060);
        assert_eq!(evaluate("((2 + 4 * 9) * (6 + 9 * 8 + 6) + 6) + 2 + 4 * 2", true), 23340);
    }
}