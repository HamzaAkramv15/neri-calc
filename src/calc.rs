// Разбор и вычисление выражений. Приоритеты: скобки, ! и %, степень (вправо), унарный минус, × ÷ mod,
// + −, сдвиги, and, xor, or (последние — только в режиме «математика»). Процент: 50% = 0,5, а
// «200 + 10%» = 220 (процент от левой части). Числа считаются как f64, а в ответе округляются
// (по умолчанию до 12 знаков после запятой и до 15 значащих): 0.1 + 0.2 = 0.3, 1 ÷ 3 × 3 = 1.
// Режим «обычный» знает только + − × ÷ ^ % √ pi e; «математика» — функции, переменные, свои функции.

use crate::tf;
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub enum CalcErr {
    Empty,
    DivZero,
    Unfinished,
    ExtraClose,
    BadChar(char),
    BadName(String),
    Unexpected(String),
    NegRoot,
    TooBig,
    NotReal,
    BelowZero,
    LogDomain,
    TrigDomain,
    TanUndef,
    FactDomain,
    NeedWhole,
    CombDomain,
    EvenRoot,
    /// имя функции, сколько чисел нужно
    Args(String, usize),
    TooDeep,
    Reserved(String),
    BadDef,
}

impl CalcErr {
    /// понятная фраза для человека
    pub fn message(&self) -> String {
        use crate::i18n::tr;
        match self {
            CalcErr::Empty => tr("нечего считать").to_string(),
            CalcErr::DivZero => tr("на ноль делить нельзя").to_string(),
            CalcErr::Unfinished => tr("выражение не дописано").to_string(),
            CalcErr::ExtraClose => tr("лишняя закрывающая скобка").to_string(),
            CalcErr::BadChar(c) => tf!("не понимаю знак «{}»", "I do not understand the sign \"{}\"", "não entendo o sinal \"{}\"", c),
            CalcErr::BadName(s) => tf!("не знаю слово «{}»", "I do not know the word \"{}\"", "não conheço a palavra \"{}\"", s),
            CalcErr::Unexpected(s) => tf!("здесь не должно быть «{}»", "\"{}\" does not belong here", "\"{}\" não cabe aqui", s),
            CalcErr::NegRoot => tr("у отрицательного числа нет корня").to_string(),
            CalcErr::TooBig => tr("число слишком большое").to_string(),
            CalcErr::NotReal => tr("такого числа не существует").to_string(),
            CalcErr::BelowZero => tr("ниже абсолютного нуля").to_string(),
            CalcErr::LogDomain => tr("логарифм есть только у числа больше нуля").to_string(),
            CalcErr::TrigDomain => tr("asin и acos работают с числами от −1 до 1").to_string(),
            CalcErr::TanUndef => tr("у тангенса в этом угле нет значения").to_string(),
            CalcErr::FactDomain => tr("факториал нужен целому числу не меньше 0").to_string(),
            CalcErr::NeedWhole => tr("здесь нужны целые числа").to_string(),
            CalcErr::CombDomain => tr("nCr и nPr: целые числа, r не больше n").to_string(),
            CalcErr::EvenRoot => tr("корень чётной степени из отрицательного числа не существует").to_string(),
            CalcErr::Args(n, k) => tf!("{} ждёт чисел: {}", "{} needs {} number(s)", "{} precisa de {} número(s)", n, k),
            CalcErr::TooDeep => tr("функция слишком глубоко вызывает сама себя").to_string(),
            CalcErr::Reserved(s) => tf!("имя «{}» занято", "the name \"{}\" is taken", "o nome \"{}\" já está em uso", s),
            CalcErr::BadDef => tr("не могу прочитать определение").to_string(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Angle {
    Deg,
    Rad,
    Grad,
}

impl Angle {
    pub fn label(self) -> &'static str {
        match self {
            Angle::Deg => "DEG",
            Angle::Rad => "RAD",
            Angle::Grad => "GRAD",
        }
    }
    pub fn next(self) -> Angle {
        match self {
            Angle::Deg => Angle::Rad,
            Angle::Rad => Angle::Grad,
            Angle::Grad => Angle::Deg,
        }
    }
    fn to_rad(self, x: f64) -> f64 {
        match self {
            Angle::Deg => x.to_radians(),
            Angle::Rad => x,
            Angle::Grad => x * std::f64::consts::PI / 200.0,
        }
    }
    fn rad_to_unit(self, x: f64) -> f64 {
        match self {
            Angle::Deg => x.to_degrees(),
            Angle::Rad => x,
            Angle::Grad => x * 200.0 / std::f64::consts::PI,
        }
    }
}

/// всё, что калькулятор помнит между «=»: режим, угол, переменные, свои функции, ans, память
#[derive(Clone, Debug)]
pub struct Ctx {
    pub math: bool,
    pub angle: Angle,
    pub vars: BTreeMap<String, f64>,
    /// имя → (параметр, тело)
    pub funcs: BTreeMap<String, (String, String)>,
    pub ans: f64,
    pub mem: f64,
}

impl Default for Ctx {
    fn default() -> Ctx {
        Ctx { math: false, angle: Angle::Deg, vars: BTreeMap::new(), funcs: BTreeMap::new(), ans: 0.0, mem: 0.0 }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Out {
    Value(f64),
    /// переменной присвоили значение
    Set(String, f64),
    /// определили функцию: подпись вида f(x)
    Func(String),
}

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Num(f64),
    Plus,
    Minus,
    Mul,
    Div,
    Pow,
    Pct,
    Bang,
    Comma,
    LP,
    RP,
    Sqrt,
    Name(String),
}

impl Tok {
    fn show(&self) -> String {
        match self {
            Tok::Num(n) => fmt_num(*n),
            Tok::Plus => "+".into(),
            Tok::Minus => "−".into(),
            Tok::Mul => "×".into(),
            Tok::Div => "÷".into(),
            Tok::Pow => "^".into(),
            Tok::Pct => "%".into(),
            Tok::Bang => "!".into(),
            Tok::Comma => ",".into(),
            Tok::LP => "(".into(),
            Tok::RP => ")".into(),
            Tok::Sqrt => "√".into(),
            Tok::Name(s) => s.clone(),
        }
    }
}

const WORD_OPS: [&str; 6] = ["mod", "and", "or", "xor", "shl", "shr"];

/// функции режима «математика»: имя и сколько чисел берёт (0 — одно или два: round)
pub const FUNCS: [(&str, usize); 28] = [
    ("sin", 1), ("cos", 1), ("tan", 1), ("asin", 1), ("acos", 1), ("atan", 1), ("sinh", 1), ("cosh", 1), ("tanh", 1),
    ("ln", 1), ("log", 1), ("log2", 1), ("logb", 2), ("exp", 1), ("sqrt", 1), ("cbrt", 1), ("nthroot", 2), ("abs", 1),
    ("floor", 1), ("ceil", 1), ("round", 0), ("gcd", 2), ("lcm", 2), ("ncr", 2), ("npr", 2), ("not", 1), ("fact", 1), ("sign", 1),
];

fn func_arity(name: &str) -> Option<usize> {
    FUNCS.iter().find(|f| f.0 == name).map(|f| f.1)
}

const CONSTS: [&str; 5] = ["pi", "e", "tau", "phi", "ans"];

pub fn is_reserved(name: &str) -> bool {
    CONSTS.contains(&name) || func_arity(name).is_some() || WORD_OPS.contains(&name)
}

fn lex(s: &str, math: bool) -> Result<Vec<Tok>, CalcErr> {
    let cs: Vec<char> = s.chars().collect();
    let mut out = vec![];
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        match c {
            ' ' | '\t' | '\u{a0}' | '\u{202f}' => i += 1,
            '0'..='9' | '.' | ',' if c != ',' || !math => {
                // 0x1F, 0b101, 0o17
                if math && c == '0' && i + 1 < cs.len() && matches!(cs[i + 1], 'x' | 'X' | 'b' | 'B' | 'o' | 'O') {
                    let radix = match cs[i + 1].to_ascii_lowercase() {
                        'x' => 16,
                        'b' => 2,
                        _ => 8,
                    };
                    let st = i + 2;
                    let mut j = st;
                    while j < cs.len() && cs[j].is_digit(radix) {
                        j += 1;
                    }
                    if j == st {
                        return Err(CalcErr::Unexpected(cs[i + 1].to_string()));
                    }
                    let txt: String = cs[st..j].iter().collect();
                    let n = u64::from_str_radix(&txt, radix).map_err(|_| CalcErr::TooBig)?;
                    out.push(Tok::Num(n as f64));
                    i = j;
                    continue;
                }
                let st = i;
                let mut dots = 0;
                while i < cs.len() && (cs[i].is_ascii_digit() || cs[i] == '.' || (cs[i] == ',' && !math)) {
                    if cs[i] == '.' || cs[i] == ',' {
                        dots += 1;
                    }
                    i += 1;
                }
                let mut txt: String = cs[st..i].iter().map(|&c| if c == ',' { '.' } else { c }).collect();
                if dots > 1 || txt == "." {
                    return Err(CalcErr::Unexpected(".".into()));
                }
                if txt.starts_with('.') {
                    txt = format!("0{txt}");
                }
                // порядок: 1.5e-3 (только когда после e идёт число)
                if i < cs.len() && (cs[i] == 'e' || cs[i] == 'E') {
                    let mut j = i + 1;
                    if j < cs.len() && (cs[j] == '+' || cs[j] == '-' || cs[j] == '−') {
                        j += 1;
                    }
                    if j < cs.len() && cs[j].is_ascii_digit() {
                        let sign = if i + 1 < j && cs[i + 1] != '+' { "-" } else { "" };
                        let ds = j;
                        while j < cs.len() && cs[j].is_ascii_digit() {
                            j += 1;
                        }
                        let ex: String = cs[ds..j].iter().collect();
                        txt = format!("{txt}e{sign}{ex}");
                        i = j;
                    }
                }
                out.push(Tok::Num(txt.parse::<f64>().map_err(|_| CalcErr::Unexpected(txt.clone()))?));
            }
            '+' => {
                out.push(Tok::Plus);
                i += 1
            }
            '-' | '−' | '–' | '—' => {
                out.push(Tok::Minus);
                i += 1
            }
            '*' | '×' | '·' | '⋅' => {
                out.push(Tok::Mul);
                i += 1
            }
            '/' | '÷' | ':' => {
                out.push(Tok::Div);
                i += 1
            }
            '^' => {
                out.push(Tok::Pow);
                i += 1
            }
            '%' => {
                out.push(Tok::Pct);
                i += 1
            }
            '!' if math => {
                out.push(Tok::Bang);
                i += 1
            }
            ',' | ';' if math => {
                out.push(Tok::Comma);
                i += 1
            }
            '(' => {
                out.push(Tok::LP);
                i += 1
            }
            ')' => {
                out.push(Tok::RP);
                i += 1
            }
            '√' => {
                out.push(Tok::Sqrt);
                i += 1
            }
            'π' => {
                out.push(Tok::Name("pi".into()));
                i += 1
            }
            'τ' if math => {
                out.push(Tok::Name("tau".into()));
                i += 1
            }
            'φ' if math => {
                out.push(Tok::Name("phi".into()));
                i += 1
            }
            c if c.is_ascii_alphabetic() => {
                let st = i;
                while i < cs.len() && (cs[i].is_ascii_alphabetic() || (math && (cs[i].is_ascii_digit() || cs[i] == '_'))) {
                    i += 1;
                }
                let w: String = cs[st..i].iter().collect::<String>().to_ascii_lowercase();
                if math {
                    out.push(Tok::Name(w));
                } else {
                    match w.as_str() {
                        "pi" | "e" => out.push(Tok::Name(w)),
                        "sqrt" => out.push(Tok::Sqrt),
                        _ => return Err(CalcErr::BadName(w)),
                    }
                }
            }
            c => return Err(CalcErr::BadChar(c)),
        }
    }
    Ok(out)
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Op {
    Add,
    Sub,
    Mul,
    Div,
    Pow,
    Mod,
    And,
    Or,
    Xor,
    Shl,
    Shr,
}

#[derive(Debug)]
enum N {
    Num(f64),
    Var(String),
    Neg(Box<N>),
    Pct(Box<N>),
    Fact(Box<N>),
    Call(String, Vec<N>),
    Bin(Op, Box<N>, Box<N>),
}

struct P<'a> {
    t: Vec<Tok>,
    i: usize,
    ctx: &'a Ctx,
}

fn bin(op: Op, l: N, r: N) -> N {
    N::Bin(op, Box::new(l), Box::new(r))
}

impl P<'_> {
    fn peek(&self) -> Option<&Tok> {
        self.t.get(self.i)
    }
    fn next(&mut self) -> Option<Tok> {
        let t = self.t.get(self.i).cloned();
        self.i += 1;
        t
    }
    fn peek_word(&self, ws: &[&str]) -> Option<String> {
        match self.peek() {
            Some(Tok::Name(n)) if self.ctx.math && ws.contains(&n.as_str()) => Some(n.clone()),
            _ => None,
        }
    }
    fn is_func(&self, n: &str) -> bool {
        func_arity(n).is_some() || self.ctx.funcs.contains_key(n)
    }
    /// побитовые: or < xor < and < сдвиги < + −
    fn bits(&mut self, level: usize) -> Result<N, CalcErr> {
        const LV: [(&str, Op); 5] = [("or", Op::Or), ("xor", Op::Xor), ("and", Op::And), ("shl", Op::Shl), ("shr", Op::Shr)];
        if level >= 4 {
            return self.expr();
        }
        let ops: Vec<(&str, Op)> = match level {
            0 => vec![LV[0]],
            1 => vec![LV[1]],
            2 => vec![LV[2]],
            _ => vec![LV[3], LV[4]],
        };
        let names: Vec<&str> = ops.iter().map(|o| o.0).collect();
        let mut l = self.bits(level + 1)?;
        while let Some(w) = self.peek_word(&names) {
            self.i += 1;
            let r = self.bits(level + 1)?;
            l = bin(ops.iter().find(|o| o.0 == w).map(|o| o.1).unwrap_or(Op::Or), l, r);
        }
        Ok(l)
    }
    fn expr(&mut self) -> Result<N, CalcErr> {
        let mut l = self.term()?;
        loop {
            let op = match self.peek() {
                Some(Tok::Plus) => Op::Add,
                Some(Tok::Minus) => Op::Sub,
                _ => break,
            };
            self.i += 1;
            let r = self.term()?;
            l = bin(op, l, r);
        }
        Ok(l)
    }
    fn term(&mut self) -> Result<N, CalcErr> {
        let mut l = self.unary()?;
        loop {
            let (op, implicit) = match self.peek() {
                Some(Tok::Mul) => (Op::Mul, false),
                Some(Tok::Div) => (Op::Div, false),
                Some(Tok::Name(n)) if self.ctx.math && n == "mod" => (Op::Mod, false),
                Some(Tok::Name(n)) if self.ctx.math && WORD_OPS.contains(&n.as_str()) => break,
                // 2(3+1), 2π, (1+2)(3), 2x: знак умножения можно не писать, но два числа подряд — нельзя
                Some(Tok::LP) | Some(Tok::Name(_)) | Some(Tok::Sqrt) => (Op::Mul, true),
                _ => break,
            };
            if !implicit {
                self.i += 1;
            }
            let r = if implicit { self.power()? } else { self.unary()? };
            l = bin(op, l, r);
        }
        Ok(l)
    }
    fn unary(&mut self) -> Result<N, CalcErr> {
        match self.peek() {
            Some(Tok::Minus) => {
                self.i += 1;
                Ok(N::Neg(Box::new(self.unary()?)))
            }
            Some(Tok::Plus) => {
                self.i += 1;
                self.unary()
            }
            _ => self.power(),
        }
    }
    fn power(&mut self) -> Result<N, CalcErr> {
        let b = self.postfix()?;
        if self.peek() == Some(&Tok::Pow) {
            self.i += 1;
            // справа налево, показатель может быть с минусом: 2^3^2 = 2^9, 2^-1 = 0,5
            let e = self.unary()?;
            return Ok(bin(Op::Pow, b, e));
        }
        Ok(b)
    }
    fn postfix(&mut self) -> Result<N, CalcErr> {
        let mut p = self.primary()?;
        loop {
            match self.peek() {
                Some(Tok::Pct) => {
                    self.i += 1;
                    p = N::Pct(Box::new(p));
                }
                Some(Tok::Bang) => {
                    self.i += 1;
                    p = N::Fact(Box::new(p));
                }
                _ => break,
            }
        }
        Ok(p)
    }
    /// скобки с аргументами через запятую; не закрытая в конце скобка закрывается сама
    fn args(&mut self) -> Result<Vec<N>, CalcErr> {
        // текущий токен — уже «(»
        self.i += 1;
        if self.peek().is_none() {
            return Err(CalcErr::Unfinished);
        }
        let mut v = vec![self.expr_top()?];
        while self.peek() == Some(&Tok::Comma) {
            self.i += 1;
            v.push(self.expr_top()?);
        }
        match self.peek() {
            Some(Tok::RP) => self.i += 1,
            None => {}
            Some(t) => return Err(CalcErr::Unexpected(t.show())),
        }
        Ok(v)
    }
    fn expr_top(&mut self) -> Result<N, CalcErr> {
        self.bits(0)
    }
    fn primary(&mut self) -> Result<N, CalcErr> {
        match self.next() {
            None => Err(CalcErr::Unfinished),
            Some(Tok::Num(n)) => Ok(N::Num(n)),
            Some(Tok::LP) => {
                self.i -= 1;
                let mut a = self.args()?;
                if a.len() != 1 {
                    return Err(CalcErr::Unexpected(",".into()));
                }
                Ok(a.remove(0))
            }
            Some(Tok::Name(n)) => {
                if !self.ctx.math {
                    return Ok(N::Num(if n == "e" { std::f64::consts::E } else { std::f64::consts::PI }));
                }
                if self.is_func(&n) {
                    let args = if self.peek() == Some(&Tok::LP) {
                        self.args()?
                    } else if func_arity(&n).is_some() {
                        // sin 30, sqrt 9: число без скобок
                        vec![self.postfix()?]
                    } else {
                        return Err(CalcErr::Unfinished);
                    };
                    return Ok(N::Call(n, args));
                }
                Ok(N::Var(n))
            }
            Some(Tok::Sqrt) => {
                let a = if self.peek() == Some(&Tok::LP) { self.args()? } else { vec![self.primary()?] };
                Ok(N::Call("sqrt".into(), a))
            }
            Some(t) => Err(CalcErr::Unexpected(t.show())),
        }
    }
}

fn fin(z: f64) -> Result<f64, CalcErr> {
    if z.is_nan() {
        Err(CalcErr::NotReal)
    } else if z.is_infinite() {
        Err(CalcErr::TooBig)
    } else {
        Ok(z)
    }
}

const MAX_INT: f64 = 9_007_199_254_740_992.0;

fn whole(x: f64) -> Result<i64, CalcErr> {
    if x.fract() != 0.0 || x.abs() > MAX_INT {
        Err(CalcErr::NeedWhole)
    } else {
        Ok(x as i64)
    }
}

fn gcd(a: i64, b: i64) -> i64 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

fn factorial(x: f64) -> Result<f64, CalcErr> {
    if x < 0.0 || x.fract() != 0.0 {
        return Err(CalcErr::FactDomain);
    }
    if x > 170.0 {
        return Err(CalcErr::TooBig);
    }
    Ok((2..=x as u64).fold(1.0, |a, k| a * k as f64))
}

fn comb(n: f64, r: f64, perm: bool) -> Result<f64, CalcErr> {
    if n < 0.0 || r < 0.0 || n.fract() != 0.0 || r.fract() != 0.0 || r > n {
        return Err(CalcErr::CombDomain);
    }
    if n > 1000.0 {
        return Err(CalcErr::TooBig);
    }
    let (n, r) = (n as u64, r as u64);
    let r = if perm { r } else { r.min(n - r) };
    let mut acc = 1.0f64;
    for k in 0..r {
        acc *= (n - k) as f64;
        if !perm {
            acc /= (k + 1) as f64;
        }
        if acc.is_infinite() {
            return Err(CalcErr::TooBig);
        }
    }
    Ok(acc)
}

struct Env<'a> {
    ctx: &'a Ctx,
    local: Vec<(String, f64)>,
    depth: usize,
}

impl Env<'_> {
    fn var(&self, n: &str) -> Result<f64, CalcErr> {
        if let Some(v) = self.local.iter().rev().find(|v| v.0 == n) {
            return Ok(v.1);
        }
        if let Some(v) = self.ctx.vars.get(n) {
            return Ok(*v);
        }
        match n {
            "pi" => Ok(std::f64::consts::PI),
            "e" => Ok(std::f64::consts::E),
            "tau" => Ok(std::f64::consts::TAU),
            "phi" => Ok((1.0 + 5f64.sqrt()) / 2.0),
            "ans" => Ok(self.ctx.ans),
            "c" => Ok(299_792_458.0),
            "g" => Ok(9.80665),
            _ => Err(CalcErr::BadName(n.to_string())),
        }
    }

    fn ev(&mut self, n: &N) -> Result<f64, CalcErr> {
        match n {
            N::Num(x) => Ok(*x),
            N::Var(v) => self.var(v),
            N::Neg(a) => Ok(-self.ev(a)?),
            N::Pct(a) => Ok(self.ev(a)? / 100.0),
            N::Fact(a) => factorial(self.ev(a)?),
            N::Call(name, args) => self.call(name, args),
            N::Bin(op, l, r) => {
                let a = self.ev(l)?;
                // «200 + 10%» — десять процентов от 200
                if let (true, N::Pct(p)) = (matches!(op, Op::Add | Op::Sub), &**r) {
                    let b = a * self.ev(p)? / 100.0;
                    return fin(if *op == Op::Add { a + b } else { a - b });
                }
                let b = self.ev(r)?;
                match op {
                    Op::Add => fin(a + b),
                    Op::Sub => fin(a - b),
                    Op::Mul => fin(a * b),
                    Op::Div => {
                        if b == 0.0 {
                            Err(CalcErr::DivZero)
                        } else {
                            fin(a / b)
                        }
                    }
                    Op::Mod => {
                        if b == 0.0 {
                            Err(CalcErr::DivZero)
                        } else {
                            fin(a - b * (a / b).floor())
                        }
                    }
                    Op::Pow => {
                        if a == 0.0 && b < 0.0 {
                            return Err(CalcErr::DivZero);
                        }
                        fin(a.powf(b))
                    }
                    Op::And | Op::Or | Op::Xor | Op::Shl | Op::Shr => {
                        let (x, y) = (whole(a)?, whole(b)?);
                        let r = match op {
                            Op::And => x & y,
                            Op::Or => x | y,
                            Op::Xor => x ^ y,
                            Op::Shl => {
                                if !(0..=52).contains(&y) {
                                    return Err(CalcErr::TooBig);
                                }
                                x.checked_shl(y as u32).filter(|v| (*v as f64).abs() <= MAX_INT).ok_or(CalcErr::TooBig)?
                            }
                            _ => {
                                if !(0..=63).contains(&y) {
                                    return Err(CalcErr::TooBig);
                                }
                                x >> y
                            }
                        };
                        Ok(r as f64)
                    }
                }
            }
        }
    }

    fn call(&mut self, name: &str, args: &[N]) -> Result<f64, CalcErr> {
        if let Some((param, body)) = self.ctx.funcs.get(name).cloned() {
            if args.len() != 1 {
                return Err(CalcErr::Args(name.to_string(), 1));
            }
            if self.depth >= 40 {
                return Err(CalcErr::TooDeep);
            }
            let x = self.ev(&args[0])?;
            let tree = parse(&body, self.ctx)?;
            self.local.push((param, x));
            self.depth += 1;
            let r = self.ev(&tree);
            self.depth -= 1;
            self.local.pop();
            return r;
        }
        let want = func_arity(name).ok_or_else(|| CalcErr::BadName(name.to_string()))?;
        if (want != 0 && args.len() != want) || (want == 0 && !(1..=2).contains(&args.len())) {
            return Err(CalcErr::Args(name.to_string(), if want == 0 { 1 } else { want }));
        }
        let mut v = vec![];
        for a in args {
            v.push(self.ev(a)?);
        }
        let ang = self.ctx.angle;
        let x = v[0];
        match name {
            "sin" => fin(ang.to_rad(x).sin()),
            "cos" => fin(ang.to_rad(x).cos()),
            "tan" => {
                let r = ang.to_rad(x);
                if r.cos().abs() < 1e-12 {
                    return Err(CalcErr::TanUndef);
                }
                fin(r.tan())
            }
            "asin" | "acos" => {
                if !(-1.0..=1.0).contains(&x) {
                    return Err(CalcErr::TrigDomain);
                }
                fin(ang.rad_to_unit(if name == "asin" { x.asin() } else { x.acos() }))
            }
            "atan" => fin(ang.rad_to_unit(x.atan())),
            "sinh" => fin(x.sinh()),
            "cosh" => fin(x.cosh()),
            "tanh" => fin(x.tanh()),
            "ln" | "log" | "log2" => {
                if x <= 0.0 {
                    return Err(CalcErr::LogDomain);
                }
                fin(match name {
                    "ln" => x.ln(),
                    "log" => x.log10(),
                    _ => x.log2(),
                })
            }
            "logb" => {
                let b = v[1];
                if x <= 0.0 || b <= 0.0 || b == 1.0 {
                    return Err(CalcErr::LogDomain);
                }
                fin(x.ln() / b.ln())
            }
            "exp" => fin(x.exp()),
            "sqrt" => {
                if x < 0.0 {
                    return Err(CalcErr::NegRoot);
                }
                fin(x.sqrt())
            }
            "cbrt" => fin(x.cbrt()),
            "nthroot" => {
                let n = v[1];
                if n == 0.0 {
                    return Err(CalcErr::DivZero);
                }
                if x < 0.0 {
                    // нечётная целая степень корень из минуса берёт, чётная и дробная — нет
                    if n.fract() == 0.0 && (n as i64) % 2 != 0 {
                        return fin(-(-x).powf(1.0 / n));
                    }
                    return Err(CalcErr::EvenRoot);
                }
                // 27 корень 3: точно, без хвоста 3.0000000000000004
                let r = x.powf(1.0 / n);
                let rr = r.round();
                fin(if (rr.powf(n) - x).abs() <= x.abs() * 1e-15 { rr } else { r })
            }
            "abs" => Ok(x.abs()),
            "sign" => Ok(if x == 0.0 { 0.0 } else { x.signum() }),
            "floor" => Ok(x.floor()),
            "ceil" => Ok(x.ceil()),
            "round" => {
                if v.len() == 2 {
                    let k = whole(v[1])?;
                    if !(-15..=15).contains(&k) {
                        return Err(CalcErr::NeedWhole);
                    }
                    let m = 10f64.powi(k as i32);
                    return fin((x * m).round() / m);
                }
                Ok(x.round())
            }
            "gcd" | "lcm" => {
                let (a, b) = (whole(x)?, whole(v[1])?);
                let g = gcd(a, b);
                if name == "gcd" {
                    Ok(g as f64)
                } else if g == 0 {
                    Ok(0.0)
                } else {
                    fin((a / g * b).abs() as f64)
                }
            }
            "ncr" => comb(x, v[1], false),
            "npr" => comb(x, v[1], true),
            "fact" => factorial(x),
            "not" => Ok(!whole(x)? as f64),
            _ => Err(CalcErr::BadName(name.to_string())),
        }
    }
}

fn parse(s: &str, ctx: &Ctx) -> Result<N, CalcErr> {
    let t = lex(s, ctx.math)?;
    if t.is_empty() {
        return Err(CalcErr::Empty);
    }
    let mut p = P { t, i: 0, ctx };
    let n = if ctx.math { p.bits(0)? } else { p.expr()? };
    match p.peek() {
        None => {}
        Some(Tok::RP) => return Err(CalcErr::ExtraClose),
        Some(t) => return Err(CalcErr::Unexpected(t.show())),
    }
    Ok(n)
}

fn is_ident(s: &str) -> bool {
    let mut cs = s.chars();
    cs.next().is_some_and(|c| c.is_ascii_alphabetic()) && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// «x=5» или «f(x)=x^2+1»: левая часть — имя (параметр)
enum Line<'a> {
    Expr(&'a str),
    Assign(String, &'a str),
    Def(String, String, &'a str),
}

fn split_line(s: &str) -> Result<Line<'_>, CalcErr> {
    let Some((l, r)) = s.split_once('=') else { return Ok(Line::Expr(s)) };
    let l = l.trim().to_ascii_lowercase();
    if r.trim().is_empty() {
        return Err(CalcErr::Unfinished);
    }
    if r.contains('=') {
        return Err(CalcErr::Unexpected("=".into()));
    }
    if is_ident(&l) {
        return Ok(Line::Assign(l, r));
    }
    if let Some(inner) = l.strip_suffix(')').and_then(|x| x.split_once('(')) {
        let (f, p) = (inner.0.trim(), inner.1.trim());
        if is_ident(f) && is_ident(p) {
            return Ok(Line::Def(f.to_string(), p.to_string(), r));
        }
    }
    Err(CalcErr::BadDef)
}

impl Ctx {
    pub fn normal() -> Ctx {
        Ctx::default()
    }
    #[cfg(test)]
    pub fn math() -> Ctx {
        Ctx { math: true, ..Ctx::default() }
    }

    /// значение выражения (без присваиваний)
    pub fn eval(&self, s: &str) -> Result<f64, CalcErr> {
        let n = parse(s, self)?;
        let mut env = Env { ctx: self, local: vec![], depth: 0 };
        env.ev(&n)
    }

    /// как run, но ничего не запоминает (для предварительного значения)
    pub fn preview(&self, s: &str) -> Result<f64, CalcErr> {
        if !self.math {
            return self.eval(s);
        }
        match split_line(s)? {
            Line::Expr(e) => self.eval(e),
            Line::Assign(_, e) => self.eval(e),
            Line::Def(..) => Err(CalcErr::Unfinished),
        }
    }

    /// «=»: считает, запоминает ans, переменные и функции
    pub fn run(&mut self, s: &str) -> Result<Out, CalcErr> {
        if !self.math {
            let v = self.eval(s)?;
            self.ans = v;
            return Ok(Out::Value(v));
        }
        match split_line(s)? {
            Line::Expr(e) => {
                let v = self.eval(e)?;
                self.ans = v;
                Ok(Out::Value(v))
            }
            Line::Assign(name, e) => {
                if is_reserved(&name) {
                    return Err(CalcErr::Reserved(name));
                }
                let v = self.eval(e)?;
                self.vars.insert(name.clone(), v);
                self.ans = v;
                Ok(Out::Set(name, v))
            }
            Line::Def(f, p, body) => {
                if is_reserved(&f) || is_reserved(&p) {
                    return Err(CalcErr::Reserved(if is_reserved(&f) { f } else { p }));
                }
                // тело читается в мире, где параметр уже есть, и не должно ломаться само по себе
                let mut probe = self.clone();
                probe.vars.insert(p.clone(), 1.0);
                probe.funcs.insert(f.clone(), (p.clone(), body.trim().to_string()));
                parse(body, &probe)?;
                self.funcs.insert(f.clone(), (p.clone(), body.trim().to_string()));
                Ok(Out::Func(format!("{f}({p})")))
            }
        }
    }
}

/// значение выражения в обычном режиме (ещё не округлённое для показа)
pub fn evaluate(s: &str) -> Result<f64, CalcErr> {
    Ctx::normal().eval(s)
}

/// выражение → готовая строка ответа
#[cfg(test)]
pub fn calc_str(s: &str) -> Result<String, CalcErr> {
    evaluate(s).map(fmt_num)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FmtMode {
    Auto,
    Fixed,
    Sci,
    Eng,
    Frac,
}

impl FmtMode {
    pub fn next(self) -> FmtMode {
        match self {
            FmtMode::Auto => FmtMode::Fixed,
            FmtMode::Fixed => FmtMode::Sci,
            FmtMode::Sci => FmtMode::Eng,
            FmtMode::Eng => FmtMode::Frac,
            FmtMode::Frac => FmtMode::Auto,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            FmtMode::Auto => "авто",
            FmtMode::Fixed => "фикс",
            FmtMode::Sci => "sci",
            FmtMode::Eng => "eng",
            FmtMode::Frac => "a/b",
        }
    }
    pub fn id(self) -> u8 {
        self as u8
    }
    pub fn from_id(i: u8) -> FmtMode {
        [FmtMode::Auto, FmtMode::Fixed, FmtMode::Sci, FmtMode::Eng, FmtMode::Frac].get(i as usize).copied().unwrap_or(FmtMode::Auto)
    }
}

/// как показывать число: вид и сколько знаков (1…15)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fmt {
    pub mode: FmtMode,
    pub digits: u8,
}

impl Default for Fmt {
    fn default() -> Fmt {
        Fmt { mode: FmtMode::Auto, digits: 12 }
    }
}

/// 15 значащих цифр: убирает хвост двоичной погрешности
fn sig15(x: f64) -> f64 {
    format!("{:.14e}", x).parse().unwrap_or(x)
}

fn trim_zeros(s: &str) -> String {
    if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        s.to_string()
    }
}

fn no_neg_zero(s: String) -> String {
    if s == "-0" || s.is_empty() {
        "0".into()
    } else {
        s
    }
}

/// знаков после запятой не больше, чем остаётся от 15 значащих цифр (иначе вылезает хвост двоичной погрешности)
fn decimals_cap(y: f64, d: usize) -> usize {
    let int_digits = if y.abs() < 1.0 { 0 } else { y.abs().log10().floor() as usize + 1 };
    d.min(15usize.saturating_sub(int_digits))
}

/// обыкновенная дробь для числа, у которого она есть (знаменатель до 100000); целые — нет
pub fn to_fraction(x: f64) -> Option<(i64, i64)> {
    if !x.is_finite() || x.abs() > 1e9 || x.fract() == 0.0 {
        return None;
    }
    let neg = x < 0.0;
    let a = x.abs();
    let (mut h0, mut h1, mut k0, mut k1) = (0i64, 1i64, 1i64, 0i64);
    let mut f = a;
    for _ in 0..24 {
        let ai = f.floor();
        let (h2, k2) = (ai as i64 * h1 + h0, ai as i64 * k1 + k0);
        if k2 > 100_000 {
            return None;
        }
        (h0, h1, k0, k1) = (h1, h2, k1, k2);
        if (a - h1 as f64 / k1 as f64).abs() <= 1e-12 * a.max(1.0) {
            return Some((if neg { -h1 } else { h1 }, k1));
        }
        let fr = f - ai;
        if fr < 1e-15 {
            break;
        }
        f = 1.0 / fr;
    }
    None
}

/// целое числа в системах 16, 2, 8 (для режима программиста)
pub fn bases(x: f64) -> Option<[String; 3]> {
    if !x.is_finite() || x.fract() != 0.0 || x.abs() > MAX_INT {
        return None;
    }
    let n = x as i64;
    let sign = if n < 0 { "-" } else { "" };
    let m = n.unsigned_abs();
    let mut b = format!("{:b}", m);
    while b.len() % 4 != 0 {
        b.insert(0, '0');
    }
    let b: Vec<String> = b.as_bytes().chunks(4).map(|c| String::from_utf8_lossy(c).to_string()).collect();
    Some([format!("{sign}0x{:X}", m), format!("{sign}0b{}", b.join(" ")), format!("{sign}0o{:o}", m)])
}

impl Fmt {
    pub fn show(&self, x: f64) -> String {
        if x == 0.0 || !x.is_finite() {
            return "0".into();
        }
        let d = self.digits.clamp(1, 15) as usize;
        match self.mode {
            FmtMode::Frac => match to_fraction(x) {
                Some((p, q)) => format!("{p}/{q}"),
                None => Fmt { mode: FmtMode::Auto, digits: self.digits }.show(x),
            },
            FmtMode::Sci => {
                let s = format!("{:.*e}", d.min(14), sig15(x));
                let (m, e) = s.split_once('e').unwrap_or((&s, "0"));
                format!("{}e{e}", trim_zeros(m))
            }
            FmtMode::Eng => {
                let y = sig15(x);
                let e = (y.abs().log10().floor() as i32).div_euclid(3) * 3;
                if e == 0 {
                    return Fmt { mode: FmtMode::Auto, digits: self.digits }.show(x);
                }
                let m = sig15(y / 10f64.powi(e));
                format!("{}e{e}", no_neg_zero(trim_zeros(&format!("{:.*}", d.min(14), m))))
            }
            FmtMode::Fixed => {
                if x.abs() >= 1e15 {
                    return Fmt { mode: FmtMode::Sci, digits: self.digits }.show(x);
                }
                let y = sig15(x);
                let cap = decimals_cap(y, d);
                let mut s = format!("{:.*}", cap, y);
                if d > cap {
                    if cap == 0 {
                        s.push('.');
                    }
                    s.push_str(&"0".repeat(d - cap));
                }
                no_neg_zero(s)
            }
            FmtMode::Auto => {
                if x.abs() >= 1e15 {
                    let s = format!("{:.14e}", x);
                    let (m, e) = s.split_once('e').unwrap_or((&s, "0"));
                    return format!("{}e{e}", trim_zeros(m));
                }
                let y = sig15(x);
                no_neg_zero(trim_zeros(&format!("{:.*}", decimals_cap(y, d), y)))
            }
        }
    }
}

/// число для показа по умолчанию: 15 значащих цифр, не больше 12 знаков после запятой, без хвоста
/// нулей; от 1e15 — как 1.5e20
pub fn fmt_num(x: f64) -> String {
    Fmt::default().show(x)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(s: &str) -> String {
        match calc_str(s) {
            Ok(v) => v,
            Err(e) => format!("ERR {:?}", e),
        }
    }

    #[test]
    fn basic_arithmetic() {
        assert_eq!(c("1+2"), "3");
        assert_eq!(c("10-4"), "6");
        assert_eq!(c("6*7"), "42");
        assert_eq!(c("9/3"), "3");
        assert_eq!(c("7/2"), "3.5");
    }
    #[test]
    fn precedence() {
        assert_eq!(c("2+3*4"), "14");
        assert_eq!(c("2*3+4"), "10");
        assert_eq!(c("10-2-3"), "5");
        assert_eq!(c("100/10/5"), "2");
        assert_eq!(c("2+6/3"), "4");
    }
    #[test]
    fn parentheses() {
        assert_eq!(c("(2+3)*4"), "20");
        assert_eq!(c("2*(3+4)"), "14");
        assert_eq!(c("((1+2)*(3+4))"), "21");
        assert_eq!(c("(((5)))"), "5");
    }
    #[test]
    fn unclosed_brackets_close_themselves() {
        assert_eq!(c("(2+3"), "5");
        assert_eq!(c("2*(3+(4"), "14");
    }
    #[test]
    fn extra_close_bracket_is_an_error() {
        assert_eq!(c("2+3)"), "ERR ExtraClose");
    }
    #[test]
    fn float_noise_is_gone() {
        assert_eq!(c("0.1+0.2"), "0.3");
        assert_eq!(c("0.3-0.1"), "0.2");
        assert_eq!(c("(0.1+0.2)*10"), "3");
        assert_eq!(c("1.1*1.1"), "1.21");
        assert_eq!(c("0.7+0.1"), "0.8");
        assert_eq!(c("4.35*100"), "435");
    }
    #[test]
    fn one_third_times_three_is_one() {
        assert_eq!(c("1/3*3"), "1");
        assert_eq!(c("1/3"), "0.333333333333");
        assert_eq!(c("2/3"), "0.666666666667");
    }
    #[test]
    fn unary_minus() {
        assert_eq!(c("-5"), "-5");
        assert_eq!(c("-5+3"), "-2");
        assert_eq!(c("3*-2"), "-6");
        assert_eq!(c("3--2"), "5");
        assert_eq!(c("-(2+3)"), "-5");
        assert_eq!(c("--4"), "4");
        assert_eq!(c("+5"), "5");
    }
    #[test]
    fn unicode_signs() {
        assert_eq!(c("6×7"), "42");
        assert_eq!(c("8÷2"), "4");
        assert_eq!(c("8−3"), "5");
        assert_eq!(c("2−−2"), "4");
    }
    #[test]
    fn comma_is_a_decimal_point() {
        assert_eq!(c("1,5+1,5"), "3");
        assert_eq!(c(",5+.5"), "1");
    }
    #[test]
    fn powers() {
        assert_eq!(c("2^10"), "1024");
        assert_eq!(c("2^3^2"), "512");
        assert_eq!(c("2^-1"), "0.5");
        assert_eq!(c("-2^2"), "-4");
        assert_eq!(c("(-2)^2"), "4");
        assert_eq!(c("(-2)^3"), "-8");
        assert_eq!(c("9^0.5"), "3");
        assert_eq!(c("2^0"), "1");
    }
    #[test]
    fn percent_alone() {
        assert_eq!(c("50%"), "0.5");
        assert_eq!(c("5%"), "0.05");
        assert_eq!(c("200*10%"), "20");
        assert_eq!(c("50/50%"), "100");
    }
    #[test]
    fn percent_of_the_left_side() {
        assert_eq!(c("200+10%"), "220");
        assert_eq!(c("200-10%"), "180");
        assert_eq!(c("80+25%"), "100");
        assert_eq!(c("1000-15%"), "850");
        assert_eq!(c("(100+100)+50%"), "300");
    }
    #[test]
    fn sqrt() {
        assert_eq!(c("sqrt(16)"), "4");
        assert_eq!(c("√16"), "4");
        assert_eq!(c("√(9+16)"), "5");
        assert_eq!(c("√2*√2"), "2");
        assert_eq!(c("√2"), "1.414213562373");
        assert_eq!(c("2√9"), "6");
        assert_eq!(c("√0"), "0");
    }
    #[test]
    fn constants() {
        assert_eq!(c("pi"), "3.14159265359");
        assert_eq!(c("π*2"), "6.28318530718");
        assert_eq!(c("e"), "2.718281828459");
        assert_eq!(c("PI"), "3.14159265359");
    }
    #[test]
    fn implicit_multiplication() {
        assert_eq!(c("2(3+1)"), "8");
        assert_eq!(c("(1+2)(3+4)"), "21");
        assert_eq!(c("2π"), "6.28318530718");
        assert_eq!(c("3e*0"), "0");
    }
    #[test]
    fn two_numbers_in_a_row_are_an_error() {
        assert!(matches!(calc_str("2 3"), Err(CalcErr::Unexpected(_))));
        assert!(matches!(calc_str("(2)3"), Err(CalcErr::Unexpected(_))));
    }
    #[test]
    fn divide_by_zero() {
        assert_eq!(c("1/0"), "ERR DivZero");
        assert_eq!(c("5/(3-3)"), "ERR DivZero");
        assert_eq!(c("0^-1"), "ERR DivZero");
        assert_eq!(c("0/0"), "ERR DivZero");
        assert_eq!(c("0/5"), "0");
    }
    #[test]
    fn divide_by_zero_message_is_plain() {
        let _g = crate::i18n::lang_lock();
        crate::i18n::set("en");
        assert_eq!(CalcErr::DivZero.message(), "cannot divide by zero");
        crate::i18n::set("ru");
    }
    #[test]
    fn negative_root() {
        assert_eq!(c("√(-4)"), "ERR NegRoot");
        assert_eq!(c("sqrt(0-1)"), "ERR NegRoot");
    }
    #[test]
    fn not_a_real_number() {
        assert_eq!(c("(-8)^0.5"), "ERR NotReal");
    }
    #[test]
    fn too_big() {
        assert_eq!(c("10^400"), "ERR TooBig");
        assert_eq!(c("(10^200)*(10^200)"), "ERR TooBig");
    }
    #[test]
    fn empty_and_unfinished() {
        assert_eq!(c(""), "ERR Empty");
        assert_eq!(c("   "), "ERR Empty");
        assert_eq!(c("2+"), "ERR Unfinished");
        assert_eq!(c("2*"), "ERR Unfinished");
        assert_eq!(c("("), "ERR Unfinished");
        assert_eq!(c("√"), "ERR Unfinished");
    }
    #[test]
    fn stray_signs() {
        assert!(matches!(calc_str("*3"), Err(CalcErr::Unexpected(_))));
        assert!(matches!(calc_str("2**3"), Err(CalcErr::Unexpected(_))));
        assert!(matches!(calc_str("()"), Err(CalcErr::Unexpected(_))));
        assert!(matches!(calc_str("^2"), Err(CalcErr::Unexpected(_))));
    }
    #[test]
    fn bad_input() {
        assert_eq!(c("2$3"), "ERR BadChar('$')");
        assert_eq!(c("foo"), "ERR BadName(\"foo\")");
        assert!(matches!(calc_str("1.2.3"), Err(CalcErr::Unexpected(_))));
        assert!(matches!(calc_str("."), Err(CalcErr::Unexpected(_))));
    }
    #[test]
    fn spaces_are_ignored() {
        assert_eq!(c(" 2 + 3 * 4 "), "14");
        assert!(matches!(calc_str("1 000+1"), Err(CalcErr::Unexpected(_))));
    }
    #[test]
    fn big_integers_stay_exact() {
        assert_eq!(c("999999999999+2"), "1000000000001");
        assert_eq!(c("123456789*1000"), "123456789000");
        assert_eq!(c("2^50"), "1.12589990684262e15");
    }
    #[test]
    fn huge_and_tiny_numbers() {
        assert_eq!(c("10^20"), "1e20");
        assert_eq!(c("1.5*10^20"), "1.5e20");
        assert_eq!(c("1/10^13"), "0");
        assert_eq!(c("1/10^6"), "0.000001");
    }
    #[test]
    fn minus_zero_shows_zero() {
        assert_eq!(c("-0"), "0");
        assert_eq!(c("0*-5"), "0");
        assert_eq!(fmt_num(-0.0), "0");
    }
    #[test]
    fn format_trims_zeros() {
        assert_eq!(fmt_num(1.50), "1.5");
        assert_eq!(fmt_num(100.0), "100");
        assert_eq!(fmt_num(-0.25), "-0.25");
        assert_eq!(fmt_num(0.1 + 0.2), "0.3");
        assert_eq!(fmt_num(1e15), "1e15");
    }
    #[test]
    fn negative_percent_and_chain() {
        assert_eq!(c("-50%"), "-0.5");
        assert_eq!(c("100+10%+10%"), "121");
        assert_eq!(c("50%*50%"), "0.25");
    }
    #[test]
    fn long_chain() {
        assert_eq!(c("1+2+3+4+5+6+7+8+9+10"), "55");
        assert_eq!(c("2*2*2*2*2*2*2*2*2*2"), "1024");
    }
    #[test]
    fn messages_exist_in_every_language() {
        let _g = crate::i18n::lang_lock();
        for l in ["ru", "en", "pt-BR"] {
            crate::i18n::set(l);
            for e in [CalcErr::Empty, CalcErr::DivZero, CalcErr::Unfinished, CalcErr::ExtraClose, CalcErr::BadChar('$'), CalcErr::BadName("x".into()), CalcErr::Unexpected("×".into()), CalcErr::NegRoot, CalcErr::TooBig, CalcErr::NotReal, CalcErr::BelowZero] {
                assert!(!e.message().is_empty());
            }
        }
        crate::i18n::set("ru");
    }
}
