//! AoC 2015 Day 7 — "Some Assembly Required"
//!
//! A bundle of wires carries 16-bit signals (values 0..=65535). The input
//! lists instructions, one per line:
//!   - `42 -> x`            wire `x` gets the constant 42,
//!   - `a AND b -> c`       `c` = a & b   (`OR`, `LSHIFT n`, `RSHIFT n` too),
//!   - `NOT a -> b`         `b` = ~a kept to 16 bits.
//! Operands may be constants or wires; every signal is masked to 16 bits.
//!
//! Part A: after evaluating the whole circuit, what signal ends up on wire
//! `a`?
//! Part B (live statement, fetched 2026-12-01): take the signal you got on
//! wire `a`, override wire `b` to that signal, reset all other wires; report
//! the new signal ultimately provided to wire `a`.

const MASK: u32 = 0xFFFF;

/// Expression producing the signal of the wire it is assigned to.
#[derive(Debug)]
enum Expr {
    Lit(u32),
    Copy(String),
    Not(String),
    And(Operand, Operand),
    Or(Operand, Operand),
    LShift(Operand, u32),
    RShift(Operand, u32),
}

#[derive(Debug, Clone)]
enum Operand {
    Const(u32),
    Wire(String),
}

impl Operand {
    /// Parse an operand token: decimal constant or wire name.
    fn parse(tok: &str) -> Self {
        match tok.parse::<u32>() {
            Ok(n) => Operand::Const(n),
            Err(_) => Operand::Wire(tok.to_string()),
        }
    }
}

type Wires = std::collections::HashMap<String, Expr>;

/// Signal finally provided to `target`; values in `override_wires` beat
/// whatever the circuit itself computes for those wires.
fn signal(wires: &Wires, target: &str, override_wires: &[(&str, u32)]) -> u32 {
    let mut memo: std::collections::HashMap<String, u32> = std::collections::HashMap::new();
    eval(target, wires, override_wires, &mut memo)
}

fn eval(
    wire: &str,
    wires: &Wires,
    ovs: &[(&str, u32)],
    memo: &mut std::collections::HashMap<String, u32>,
) -> u32 {
    if let Some(v) = memo.get(wire) {
        return *v;
    }
    let v = if let Some(ov) = ovs.iter().find_map(|(w, v)| (*w == wire).then_some(*v)) {
        ov
    } else {
        let val = match wires.get(wire) {
            Some(Expr::Lit(n)) => *n & MASK,
            Some(Expr::Copy(w)) => eval(w, wires, ovs, memo),
            Some(Expr::Not(x)) => !eval(x, wires, ovs, memo) & MASK,
            Some(Expr::And(a, b)) => op_val(a, wires, ovs, memo) & op_val(b, wires, ovs, memo) & MASK,
            Some(Expr::Or(a, b)) => op_val(a, wires, ovs, memo) | op_val(b, wires, ovs, memo) & MASK,
            Some(Expr::LShift(a, n)) => op_val(a, wires, ovs, memo).wrapping_shl(*n) & MASK,
            Some(Expr::RShift(a, n)) => op_val(a, wires, ovs, memo) >> *n & MASK,
            None => panic!("wire `{wire}` is never assigned"),
        };
        val
    };
    memo.insert(wire.to_string(), v);
    v
}

fn op_val(op: &Operand, wires: &Wires, ovs: &[(&str, u32)], memo: &mut std::collections::HashMap<String, u32>) -> u32 {
    match op {
        Operand::Const(n) => n & MASK,
        Operand::Wire(w) => eval(w, wires, ovs, memo),
    }
}

/// Parse the left-hand side of an instruction into its expression.
fn parse_expr(lhs: &str) -> Expr {
    match lhs.split_whitespace().collect::<Vec<_>>().as_slice() {
        [t] => match t.parse::<u32>() {
            Ok(n) => Expr::Lit(n),
            // Single non-numeric token: a bare wire copied through.
            Err(_) => Expr::Copy((*t).to_string()),
        },
        ["NOT", w] => Expr::Not((*w).to_string()),
        [a, op, b] => {
            let left = Operand::parse(*a);
            match (*op, (*b).parse::<u32>()) {
                ("AND", Err(_)) => Expr::And(left, Operand::parse(*b)),
                ("OR", Err(_)) => Expr::Or(left, Operand::parse(*b)),
                ("LSHIFT", Ok(n)) => Expr::LShift(left, n),
                ("RSHIFT", Ok(n)) => Expr::RShift(left, n),
                _ => panic!("unrecognized expression `{lhs}`"),
            }
        }
        _ => panic!("malformed expression `{lhs}`"),
    }
}

/// Build the wiring map from raw puzzle text.
fn build_wires(input: &str) -> Wires {
    let mut wires = Wires::new();
    for line in input.lines() {
        let (lhs, out) = line
            .split_once(" -> ")
            .expect("instruction must contain ' -> '");
        wires.insert(out.trim().to_string(), parse_expr(lhs));
    }
    wires
}

/// Signal ultimately provided to `wire` by the given circuit.
pub fn signal_on(input: &str, wire: &str) -> u32 {
    let wires = build_wires(input);
    signal(&wires, wire, &[])
}

/// Part A: evaluate the circuit as-is and read wire `a`.
pub fn part_a(input: &str) -> u32 {
    signal_on(input, "a")
}

/// Part B: same circuit, but wire `b` forced to the Part A value.
pub fn part_b(input: &str) -> u32 {
    let first = part_a(input);
    let wires = build_wires(input);
    signal(&wires, "a", &[("b", first)])
}

fn read_input() -> String {
    std::fs::read_to_string("input.txt")
        .or_else(|_| std::fs::read_to_string(format!("{}/input.txt", env!("CARGO_MANIFEST_DIR"))))
        .expect("input.txt not found in cwd or crate dir")
}

fn main() {
    let input = read_input();
    println!("Part A (signal on wire a): {}", part_a(&input));
    println!("Part B (signal on wire a with b overridden): {}", part_b(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
123 -> x
456 -> y
x AND y -> d
x OR y -> e
x LSHIFT 2 -> f
y RSHIFT 2 -> g
NOT x -> h
NOT y -> i";

    #[test]
    fn statement_example_circuit() {
        // Every resulting signal shown in the live puzzle statement
        // (fetched 2026-12-01).
        assert_eq!(signal_on(EXAMPLE, "d"), 72);
        assert_eq!(signal_on(EXAMPLE, "e"), 507);
        assert_eq!(signal_on(EXAMPLE, "f"), 492);
        assert_eq!(signal_on(EXAMPLE, "g"), 114);
        assert_eq!(signal_on(EXAMPLE, "h"), 65412);
        assert_eq!(signal_on(EXAMPLE, "i"), 65079);
        assert_eq!(signal_on(EXAMPLE, "x"), 123);
        assert_eq!(signal_on(EXAMPLE, "y"), 456);
    }

    #[test]
    fn signals_are_16_bit() {
        // 65535 shifted left by one must wrap within 16 bits, not become 0x800FE.
        assert_eq!(signal_on("65535 -> t\nt LSHIFT 1 -> s\n", "s"), 65534);
        // NOT of 0 gives all sixteen ones.
        assert_eq!(signal_on("0 -> z\nNOT z -> q\n", "q"), 65535);
    }

    #[test]
    fn constant_first_operands_are_not_dropped() {
        // `1 AND r -> s` style lines (present in the real input) must keep the
        // operator; a leading-constant shortcut used to swallow it.
        assert_eq!(signal_on("42 -> r\n1 AND r -> s\n", "s"), 0);
        assert_eq!(signal_on("43 -> r\n1 AND r -> s\n", "s"), 1);
        assert_eq!(signal_on("43 -> r\n5 AND r -> s\n", "s"), 1);
        assert_eq!(signal_on("3 -> m\nm LSHIFT 2 -> f\n", "f"), 12);
        assert_eq!(signal_on("40 -> m\nm RSHIFT 2 -> f\n", "f"), 10);
    }

    #[test]
    fn override_wins_over_computed_value() {
        // If x would normally be 123, forcing x=7 must change downstream wires.
        assert_eq!(signal(&build_wires(EXAMPLE), "d", &[("x", 7)]), 7 & 456);
    }

    #[test]
    fn bare_wire_copies_through() {
        // The real input contains three copy instructions (`lx -> a`, …).
        let text = "65534 -> lx\nlx -> a\nNOT a -> n\n";
        assert_eq!(signal_on(text, "a"), 65534);
        assert_eq!(signal_on(text, "n"), 1);
        // Part B semantics: overriding b feeds into downstream wires.
        assert_eq!(part_b("65534 -> x\nx -> a\n"), 65534);
        // Part A here gives a = 42 >> 1 = 21; forcing b to 21 yields 21 >> 1 = 10.
        let small = "42 -> b\nb RSHIFT 1 -> p\np -> a\n";
        assert_eq!(part_a(small), 21);
        assert_eq!(part_b(small), 10);
    }
}