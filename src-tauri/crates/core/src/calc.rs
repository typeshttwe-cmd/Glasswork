//! The Spotlight calculator: a small recursive-descent evaluator.
//!
//! Grammar: expr = term (('+'|'-') term)* ; term = unary (('*'|'/'|'%'|'×'|'÷') unary)* ;
//! unary = ('-'|'+') unary | power ; power = atom ('^' unary)? ;
//! atom = number | constant | func '(' expr ')' | '(' expr ')'.
//! Supports implicit "50% of 80" style percentages via `x% of y`.

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Num(f64),
    Ident(String),
    Op(char),
    LParen,
    RParen,
}

fn lex(src: &str) -> Option<Vec<Tok>> {
    let mut out = Vec::new();
    let cs: Vec<char> = src.chars().collect();
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        if c.is_whitespace() {
            i += 1;
        } else if c.is_ascii_digit() || c == '.' {
            let start = i;
            while i < cs.len() && (cs[i].is_ascii_digit() || cs[i] == '.' || cs[i] == '_') {
                i += 1;
            }
            // scientific notation
            if i < cs.len() && (cs[i] == 'e' || cs[i] == 'E') {
                let save = i;
                i += 1;
                if i < cs.len() && (cs[i] == '+' || cs[i] == '-') {
                    i += 1;
                }
                if i < cs.len() && cs[i].is_ascii_digit() {
                    while i < cs.len() && cs[i].is_ascii_digit() {
                        i += 1;
                    }
                } else {
                    i = save;
                }
            }
            let s: String = cs[start..i].iter().filter(|c| **c != '_').collect();
            out.push(Tok::Num(s.parse().ok()?));
        } else if c.is_alphabetic() {
            let start = i;
            while i < cs.len() && cs[i].is_alphanumeric() {
                i += 1;
            }
            let word = cs[start..i].iter().collect::<String>().to_lowercase();
            if word == "x" {
                out.push(Tok::Op('*'));
            } else {
                out.push(Tok::Ident(word));
            }
        } else {
            match c {
                '+' | '-' | '*' | '/' | '^' | '%' => out.push(Tok::Op(c)),
                '\u{d7}' => out.push(Tok::Op('*')),
                '\u{f7}' => out.push(Tok::Op('/')),
                '(' => out.push(Tok::LParen),
                ')' => out.push(Tok::RParen),
                _ => return None,
            }
            i += 1;
        }
    }
    Some(out)
}

struct Parser {
    toks: Vec<Tok>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos)
    }
    fn next(&mut self) -> Option<Tok> {
        let t = self.toks.get(self.pos).cloned();
        self.pos += 1;
        t
    }
    fn expr(&mut self) -> Option<f64> {
        let mut v = self.term()?;
        while let Some(Tok::Op(c @ ('+' | '-'))) = self.peek().cloned() {
            self.pos += 1;
            let r = self.term()?;
            v = if c == '+' { v + r } else { v - r };
        }
        Some(v)
    }
    fn term(&mut self) -> Option<f64> {
        let mut v = self.unary()?;
        loop {
            match self.peek().cloned() {
                Some(Tok::Op(c @ ('*' | '/'))) => {
                    self.pos += 1;
                    let r = self.unary()?;
                    v = if c == '*' { v * r } else { v / r };
                }
                Some(Tok::Op('%')) => {
                    self.pos += 1;
                    // "50 % of 80" / "50% 80" => percentage; "7 % 3" => modulo
                    if let Some(Tok::Ident(w)) = self.peek().cloned() {
                        if w == "of" {
                            self.pos += 1;
                            let r = self.unary()?;
                            v = v / 100.0 * r;
                            continue;
                        }
                    }
                    match self.peek() {
                        None | Some(Tok::RParen) | Some(Tok::Op(_)) => v /= 100.0,
                        _ => {
                            let r = self.unary()?;
                            v %= r;
                        }
                    }
                }
                Some(Tok::LParen) | Some(Tok::Ident(_)) => {
                    // implicit multiplication: 2(3+4), 2pi
                    let r = self.unary()?;
                    v *= r;
                }
                _ => break,
            }
        }
        Some(v)
    }
    fn unary(&mut self) -> Option<f64> {
        match self.peek() {
            Some(Tok::Op('-')) => {
                self.pos += 1;
                Some(-self.unary()?)
            }
            Some(Tok::Op('+')) => {
                self.pos += 1;
                self.unary()
            }
            _ => self.power(),
        }
    }
    fn power(&mut self) -> Option<f64> {
        let base = self.atom()?;
        if let Some(Tok::Op('^')) = self.peek() {
            self.pos += 1;
            let e = self.unary()?;
            return Some(base.powf(e));
        }
        Some(base)
    }
    fn atom(&mut self) -> Option<f64> {
        match self.next()? {
            Tok::Num(n) => Some(n),
            Tok::LParen => {
                let v = self.expr()?;
                if self.next()? != Tok::RParen {
                    return None;
                }
                Some(v)
            }
            Tok::Ident(name) => match name.as_str() {
                "pi" => Some(std::f64::consts::PI),
                "e" => Some(std::f64::consts::E),
                "tau" => Some(std::f64::consts::TAU),
                _ => {
                    let f: fn(f64) -> f64 = match name.as_str() {
                        "sqrt" => f64::sqrt,
                        "cbrt" => f64::cbrt,
                        "sin" => f64::sin,
                        "cos" => f64::cos,
                        "tan" => f64::tan,
                        "asin" => f64::asin,
                        "acos" => f64::acos,
                        "atan" => f64::atan,
                        "ln" => f64::ln,
                        "log" => f64::log10,
                        "log2" => f64::log2,
                        "abs" => f64::abs,
                        "round" => f64::round,
                        "floor" => f64::floor,
                        "ceil" => f64::ceil,
                        "exp" => f64::exp,
                        _ => return None,
                    };
                    if self.next()? != Tok::LParen {
                        return None;
                    }
                    let v = self.expr()?;
                    if self.next()? != Tok::RParen {
                        return None;
                    }
                    Some(f(v))
                }
            },
            _ => None,
        }
    }
}

/// Evaluates `src`. Returns `None` for anything that is not a complete
/// arithmetic expression, and for bare numbers (nothing to calculate).
pub fn evaluate(src: &str) -> Option<f64> {
    let src = src.trim().trim_start_matches('=').trim();
    if src.is_empty() {
        return None;
    }
    let toks = lex(src)?;
    let interesting = toks
        .iter()
        .any(|t| matches!(t, Tok::Op(_) | Tok::LParen | Tok::Ident(_)));
    if !interesting {
        return None;
    }
    // Avoid treating ordinary words ("excel", "explorer") as expressions.
    if toks.iter().all(|t| matches!(t, Tok::Ident(_))) {
        return None;
    }
    let mut p = Parser { toks, pos: 0 };
    let v = p.expr()?;
    if p.pos != p.toks.len() || !v.is_finite() {
        return None;
    }
    Some(v)
}

/// Formats a result the way a calculator shows it: no trailing zeros, at
/// most 10 significant decimals, thousands separators for large integers.
pub fn format(v: f64) -> String {
    if v == 0.0 {
        return "0".into();
    }
    if v.abs() >= 1e15 || v.abs() < 1e-9 {
        return format!("{v:e}");
    }
    let s = format!("{:.10}", v);
    let s = s.trim_end_matches('0').trim_end_matches('.').to_string();
    let (int, frac) = match s.split_once('.') {
        Some((i, f)) => (i.to_string(), Some(f.to_string())),
        None => (s.clone(), None),
    };
    let neg = int.starts_with('-');
    let digits = int.trim_start_matches('-');
    let mut grouped = String::new();
    for (n, ch) in digits.chars().enumerate() {
        if n > 0 && (digits.len() - n) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(ch);
    }
    let mut out = if neg { format!("-{grouped}") } else { grouped };
    if let Some(f) = frac {
        out.push('.');
        out.push_str(&f);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ev(s: &str) -> f64 {
        evaluate(s).unwrap_or_else(|| panic!("{s} did not evaluate"))
    }

    #[test]
    fn arithmetic() {
        assert_eq!(ev("1+2*3"), 7.0);
        assert_eq!(ev("(1+2)*3"), 9.0);
        assert_eq!(ev("2^3^2"), 512.0);
        assert_eq!(ev("-2^2"), -4.0);
        assert_eq!(ev("10/4"), 2.5);
        assert_eq!(ev("7 % 3"), 1.0);
        assert_eq!(ev("50% of 80"), 40.0);
        assert_eq!(ev("200*15%"), 30.0);
        assert_eq!(ev("2(3+4)"), 14.0);
        assert_eq!(ev("12 x 3"), 36.0);
        assert_eq!(ev("= 1_000 + 1"), 1001.0);
        assert!((ev("sqrt(2)") - 2f64.sqrt()).abs() < 1e-12);
        assert!((ev("2pi") - std::f64::consts::TAU).abs() < 1e-12);
        assert_eq!(ev("1e3+1"), 1001.0);
    }

    #[test]
    fn rejects_non_math() {
        for s in [
            "",
            "42",
            "excel",
            "notepad++",
            "1+",
            "(1",
            "foo(2)",
            "1/0",
            "hello world",
        ] {
            assert_eq!(evaluate(s), None, "{s}");
        }
    }

    #[test]
    fn formatting() {
        assert_eq!(format(1234567.0), "1,234,567");
        assert_eq!(format(-1234.5), "-1,234.5");
        assert_eq!(format(0.1 + 0.2), "0.3");
        assert_eq!(format(2.0 / 3.0), "0.6666666667");
    }
}
