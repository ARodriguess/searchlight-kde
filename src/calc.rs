//! Calculadora: `2*(3+4)`, `sqrt(2)`, `15%4`, `2^10`.
//! Segue a semântica do Python da versão anterior (inteiros exatos, `//`, `%` com o sinal do divisor).

#[derive(Clone, Copy, Debug, PartialEq)]
enum Num {
    Int(i128),
    Float(f64),
}

impl Num {
    fn f(self) -> f64 {
        match self {
            Num::Int(i) => i as f64,
            Num::Float(f) => f,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Num(Num),
    Name(String),
    Op(&'static str),
    LParen,
    RParen,
}

fn lex(s: &str) -> Option<Vec<Tok>> {
    let c: Vec<char> = s.chars().collect();
    let mut i = 0;
    let mut out = Vec::new();
    while i < c.len() {
        let ch = c[i];
        if ch.is_whitespace() {
            i += 1;
        } else if ch.is_ascii_digit() || (ch == '.' && c.get(i + 1).is_some_and(char::is_ascii_digit)) {
            let start = i;
            let mut float = false;
            while i < c.len() && c[i].is_ascii_digit() {
                i += 1;
            }
            if i < c.len() && c[i] == '.' {
                float = true;
                i += 1;
                while i < c.len() && c[i].is_ascii_digit() {
                    i += 1;
                }
            }
            if i < c.len() && c[i] == 'e' {
                let mut j = i + 1;
                if j < c.len() && (c[j] == '+' || c[j] == '-') {
                    j += 1;
                }
                if j < c.len() && c[j].is_ascii_digit() {
                    while j < c.len() && c[j].is_ascii_digit() {
                        j += 1;
                    }
                    float = true;
                    i = j;
                }
            }
            let text: String = c[start..i].iter().collect();
            if !float {
                if let Ok(v) = text.parse::<i128>() {
                    out.push(Tok::Num(Num::Int(v)));
                    continue;
                }
            }
            out.push(Tok::Num(Num::Float(text.parse().ok()?)));
            // "2e" ou "3x" colados a um número são erro de sintaxe em Python
            if i < c.len() && (c[i].is_ascii_alphanumeric() || c[i] == '_') {
                return None;
            }
        } else if ch.is_ascii_lowercase() || ch == '_' {
            let start = i;
            while i < c.len() && (c[i].is_ascii_alphanumeric() || c[i] == '_') {
                i += 1;
            }
            out.push(Tok::Name(c[start..i].iter().collect()));
        } else {
            let two: String = c[i..(i + 2).min(c.len())].iter().collect();
            let tok = match (two.as_str(), ch) {
                ("**", _) => Tok::Op("**"),
                ("//", _) => Tok::Op("//"),
                (_, '+') => Tok::Op("+"),
                (_, '-') => Tok::Op("-"),
                (_, '*') => Tok::Op("*"),
                (_, '/') => Tok::Op("/"),
                (_, '%') => Tok::Op("%"),
                (_, '(') => Tok::LParen,
                (_, ')') => Tok::RParen,
                _ => return None,
            };
            i += if matches!(tok, Tok::Op("**") | Tok::Op("//")) { 2 } else { 1 };
            out.push(tok);
        }
    }
    Some(out)
}

struct Parser {
    toks: Vec<Tok>,
    pos: usize,
}

type R = Option<Num>;

fn py_mod_f(a: f64, b: f64) -> f64 {
    let r = a % b;
    if r != 0.0 && (r < 0.0) != (b < 0.0) { r + b } else { r }
}

fn binop(op: &str, a: Num, b: Num) -> R {
    use Num::*;
    let v = match (op, a, b) {
        ("+", Int(x), Int(y)) => x.checked_add(y).map(Int).unwrap_or(Float(x as f64 + y as f64)),
        ("-", Int(x), Int(y)) => x.checked_sub(y).map(Int).unwrap_or(Float(x as f64 - y as f64)),
        ("*", Int(x), Int(y)) => x.checked_mul(y).map(Int).unwrap_or(Float(x as f64 * y as f64)),
        ("+", _, _) => Float(a.f() + b.f()),
        ("-", _, _) => Float(a.f() - b.f()),
        ("*", _, _) => Float(a.f() * b.f()),
        ("/", _, _) => {
            if b.f() == 0.0 {
                return None;
            }
            Float(a.f() / b.f())
        }
        ("//", Int(x), Int(y)) => {
            if y == 0 {
                return None;
            }
            let q = x / y;
            Int(if x % y != 0 && ((x < 0) != (y < 0)) { q - 1 } else { q })
        }
        ("//", _, _) => {
            if b.f() == 0.0 {
                return None;
            }
            Float((a.f() / b.f()).floor())
        }
        ("%", Int(x), Int(y)) => {
            if y == 0 {
                return None;
            }
            let r = x % y;
            Int(if r != 0 && ((r < 0) != (y < 0)) { r + y } else { r })
        }
        ("%", _, _) => {
            if b.f() == 0.0 {
                return None;
            }
            Float(py_mod_f(a.f(), b.f()))
        }
        ("**", _, _) => {
            if b.f().abs() > 1000.0 {
                return None;
            }
            match (a, b) {
                (Int(x), Int(y)) if y >= 0 => match x.checked_pow(y as u32) {
                    Some(v) => Int(v),
                    None => Float((x as f64).powf(y as f64)),
                },
                _ => {
                    if a.f() == 0.0 && b.f() < 0.0 {
                        return None;
                    }
                    Float(a.f().powf(b.f()))
                }
            }
        }
        _ => return None,
    };
    match v {
        Float(f) if !f.is_finite() => None,
        _ => Some(v),
    }
}

fn round_half_even(f: f64) -> f64 {
    let r = f.round();
    if (f - f.trunc()).abs() == 0.5 && r % 2.0 != 0.0 { r - f.signum() } else { r }
}

fn to_int(f: f64) -> R {
    if f.is_finite() && f.abs() < 1.7e38 { Some(Num::Int(f as i128)) } else { None }
}

fn call(name: &str, x: Num) -> R {
    let f = x.f();
    let v = match name {
        "sqrt" if f >= 0.0 => f.sqrt(),
        "sin" => f.sin(),
        "cos" => f.cos(),
        "tan" => f.tan(),
        "log" if f > 0.0 => f.ln(),
        "log10" if f > 0.0 => f.log10(),
        "log2" if f > 0.0 => f.log2(),
        "exp" => f.exp(),
        "floor" => return if let Num::Int(_) = x { Some(x) } else { to_int(f.floor()) },
        "ceil" => return if let Num::Int(_) = x { Some(x) } else { to_int(f.ceil()) },
        "round" => return if let Num::Int(_) = x { Some(x) } else { to_int(round_half_even(f)) },
        "abs" => {
            return match x {
                Num::Int(i) => i.checked_abs().map(Num::Int),
                Num::Float(f) => Some(Num::Float(f.abs())),
            }
        }
        _ => return None,
    };
    v.is_finite().then_some(Num::Float(v))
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
    fn expr(&mut self) -> R {
        let mut v = self.term()?;
        while let Some(Tok::Op(op @ ("+" | "-"))) = self.peek().cloned() {
            self.pos += 1;
            v = binop(op, v, self.term()?)?;
        }
        Some(v)
    }
    fn term(&mut self) -> R {
        let mut v = self.factor()?;
        while let Some(Tok::Op(op @ ("*" | "/" | "//" | "%"))) = self.peek().cloned() {
            self.pos += 1;
            v = binop(op, v, self.factor()?)?;
        }
        Some(v)
    }
    fn factor(&mut self) -> R {
        match self.peek() {
            Some(Tok::Op("-")) => {
                self.pos += 1;
                match self.factor()? {
                    Num::Int(i) => i.checked_neg().map(Num::Int),
                    Num::Float(f) => Some(Num::Float(-f)),
                }
            }
            Some(Tok::Op("+")) => {
                self.pos += 1;
                self.factor()
            }
            _ => self.power(),
        }
    }
    fn power(&mut self) -> R {
        let base = self.atom()?;
        if let Some(Tok::Op("**")) = self.peek() {
            self.pos += 1;
            let exp = self.factor()?; // associativo à direita, aceita "2**-1"
            return binop("**", base, exp);
        }
        Some(base)
    }
    fn atom(&mut self) -> R {
        match self.next()? {
            Tok::Num(n) => Some(n),
            Tok::LParen => {
                let v = self.expr()?;
                (self.next()? == Tok::RParen).then_some(v)
            }
            Tok::Name(n) => {
                if let Some(Tok::LParen) = self.peek() {
                    self.pos += 1;
                    let arg = self.expr()?;
                    if self.next()? != Tok::RParen {
                        return None;
                    }
                    call(&n, arg)
                } else {
                    match n.as_str() {
                        "pi" => Some(Num::Float(std::f64::consts::PI)),
                        "e" => Some(Num::Float(std::f64::consts::E)),
                        _ => None,
                    }
                }
            }
            _ => None,
        }
    }
}

/// Representação de um float como o `str()` do Python.
fn py_repr(f: f64) -> String {
    let sci = format!("{f:e}");
    let (mant, exp) = sci.split_once('e').unwrap_or((&sci, "0"));
    let exp: i32 = exp.parse().unwrap_or(0);
    if (-4..16).contains(&exp) {
        let s = format!("{f}");
        if s.contains('.') { s } else { format!("{s}.0") }
    } else {
        let sign = if exp < 0 { '-' } else { '+' };
        format!("{mant}e{sign}{:02}", exp.abs())
    }
}

/// `q` vem já sem espaços nas pontas e em minúsculas.
pub fn calculate(q: &str) -> Option<String> {
    let expr = q
        .trim_start_matches('=')
        .replace(',', ".")
        .replace('^', "**")
        .replace('×', "*")
        .replace('÷', "/");
    let allowed = |c: char| c.is_ascii_digit() || c.is_whitespace() || ".+-*/%()_".contains(c) || c.is_ascii_lowercase();
    if !expr.chars().any(|c| c.is_ascii_digit()) || expr.is_empty() || !expr.chars().all(allowed) {
        return None;
    }
    if !expr.chars().any(|c| "+-*/%()".contains(c) || c.is_ascii_lowercase()) && !q.starts_with('=') {
        return None; // só um número: não é uma conta
    }
    let mut p = Parser { toks: lex(&expr)?, pos: 0 };
    let v = p.expr()?;
    if p.pos != p.toks.len() {
        return None;
    }
    Some(match v {
        Num::Int(i) => i.to_string(),
        Num::Float(f) if f.fract() == 0.0 && f.abs() < 1e15 => (f as i64).to_string(),
        Num::Float(f) => {
            // float(f"{val:.10g}") — 10 algarismos significativos
            let rounded: f64 = format!("{f:.9e}").parse().ok()?;
            py_repr(rounded).replace('.', ",")
        }
    })
}

#[cfg(test)]
mod tests {
    use super::calculate as c;

    #[test]
    fn contas() {
        assert_eq!(c("2*(3+4)").as_deref(), Some("14"));
        assert_eq!(c("7/2").as_deref(), Some("3,5"));
        assert_eq!(c("7//2").as_deref(), Some("3"));
        assert_eq!(c("-7//2").as_deref(), Some("-4"));
        assert_eq!(c("-7%3").as_deref(), Some("2"));
        assert_eq!(c("15%4").as_deref(), Some("3"));
        assert_eq!(c("2^10").as_deref(), Some("1024"));
        assert_eq!(c("-2**2").as_deref(), Some("-4"));
        assert_eq!(c("2**-1").as_deref(), Some("0,5"));
        assert_eq!(c("2**100").as_deref(), Some("1267650600228229401496703205376"));
        assert_eq!(c("sqrt(2)").as_deref(), Some("1,414213562"));
        assert_eq!(c("0.1+0.2").as_deref(), Some("0,3"));
        assert_eq!(c("1,5*2").as_deref(), Some("3"));
        assert_eq!(c("0.1*3*10").as_deref(), Some("3,0"));
        assert_eq!(c("2e15+0.5").as_deref(), Some("2000000000000000,0"));
        assert_eq!(c("-7.5%2").as_deref(), Some("0,5"));
        assert_eq!(c("floor(-2.5)").as_deref(), Some("-3"));
        assert_eq!(c("abs(-3)").as_deref(), Some("3"));
        assert_eq!(c("log(e)"), None);
        assert_eq!(c("1/3").as_deref(), Some("0,3333333333"));
        assert_eq!(c("2**0.5*1e16").as_deref(), Some("1,414213562e+16"));
        assert_eq!(c("1/30000").as_deref(), Some("3,333333333e-05"));
        assert_eq!(c("round(2.5)").as_deref(), Some("2"));
        assert_eq!(c("pi").as_deref(), None);
        assert_eq!(c("=pi*2").as_deref(), Some("6,283185307"));
        assert_eq!(c("=42").as_deref(), Some("42"));
        assert_eq!(c("42"), None);
        assert_eq!(c("1/0"), None);
        assert_eq!(c("firefox"), None);
        assert_eq!(c("2**2000"), None);
    }
}
