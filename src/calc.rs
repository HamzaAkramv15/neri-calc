// Разбор и вычисление выражений. Приоритеты: скобки, степень (вправо), унарный минус, × ÷, + −;
// процент: 50% = 0,5, а «200 + 10%» = 220 (процент от левой части). Числа считаются как f64, а в
// ответе округляются до 12 знаков после запятой (и до 15 значащих): 0.1 + 0.2 = 0.3, 1 ÷ 3 × 3 = 1.

use crate::tf;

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
        }
    }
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
            Tok::LP => "(".into(),
            Tok::RP => ")".into(),
            Tok::Sqrt => "√".into(),
            Tok::Name(s) => s.clone(),
        }
    }
}

fn lex(s: &str) -> Result<Vec<Tok>, CalcErr> {
    let cs: Vec<char> = s.chars().collect();
    let mut out = vec![];
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        match c {
            ' ' | '\t' | '\u{a0}' | '\u{202f}' => i += 1,
            '0'..='9' | '.' | ',' => {
                let st = i;
                let mut dots = 0;
                while i < cs.len() && (cs[i].is_ascii_digit() || cs[i] == '.' || cs[i] == ',') {
                    if cs[i] == '.' || cs[i] == ',' {
                        dots += 1;
                    }
                    i += 1;
                }
                let txt: String = cs[st..i].iter().map(|&c| if c == ',' { '.' } else { c }).collect();
                if dots > 1 || txt == "." {
                    return Err(CalcErr::Unexpected(".".into()));
                }
                let txt = if txt.starts_with('.') { format!("0{txt}") } else { txt };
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
            c if c.is_ascii_alphabetic() => {
                let st = i;
                while i < cs.len() && cs[i].is_ascii_alphabetic() {
                    i += 1;
                }
                let w: String = cs[st..i].iter().collect::<String>().to_ascii_lowercase();
                match w.as_str() {
                    "pi" | "e" | "sqrt" => out.push(if w == "sqrt" { Tok::Sqrt } else { Tok::Name(w) }),
                    _ => return Err(CalcErr::BadName(w)),
                }
            }
            c => return Err(CalcErr::BadChar(c)),
        }
    }
    Ok(out)
}

#[derive(Debug)]
enum N {
    Num(f64),
    Neg(Box<N>),
    Pct(Box<N>),
    Sqrt(Box<N>),
    Bin(char, Box<N>, Box<N>),
}

struct P {
    t: Vec<Tok>,
    i: usize,
}

impl P {
    fn peek(&self) -> Option<&Tok> {
        self.t.get(self.i)
    }
    fn next(&mut self) -> Option<Tok> {
        let t = self.t.get(self.i).cloned();
        self.i += 1;
        t
    }
    fn expr(&mut self) -> Result<N, CalcErr> {
        let mut l = self.term()?;
        loop {
            let op = match self.peek() {
                Some(Tok::Plus) => '+',
                Some(Tok::Minus) => '-',
                _ => break,
            };
            self.i += 1;
            let r = self.term()?;
            l = N::Bin(op, Box::new(l), Box::new(r));
        }
        Ok(l)
    }
    fn term(&mut self) -> Result<N, CalcErr> {
        let mut l = self.unary()?;
        loop {
            let (op, implicit) = match self.peek() {
                Some(Tok::Mul) => ('*', false),
                Some(Tok::Div) => ('/', false),
                // 2(3+1), 2π, (1+2)(3): знак умножения можно не писать, но два числа подряд — нельзя
                Some(Tok::LP) | Some(Tok::Name(_)) | Some(Tok::Sqrt) => ('*', true),
                _ => break,
            };
            if !implicit {
                self.i += 1;
            }
            let r = if implicit { self.power()? } else { self.unary()? };
            l = N::Bin(op, Box::new(l), Box::new(r));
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
            return Ok(N::Bin('^', Box::new(b), Box::new(e)));
        }
        Ok(b)
    }
    fn postfix(&mut self) -> Result<N, CalcErr> {
        let mut p = self.primary()?;
        while self.peek() == Some(&Tok::Pct) {
            self.i += 1;
            p = N::Pct(Box::new(p));
        }
        Ok(p)
    }
    fn primary(&mut self) -> Result<N, CalcErr> {
        match self.next() {
            None => Err(CalcErr::Unfinished),
            Some(Tok::Num(n)) => Ok(N::Num(n)),
            Some(Tok::LP) => {
                if self.peek().is_none() {
                    return Err(CalcErr::Unfinished);
                }
                let e = self.expr()?;
                // не закрытые в конце скобки закрываем сами
                match self.peek() {
                    Some(Tok::RP) => self.i += 1,
                    None => {}
                    Some(t) => return Err(CalcErr::Unexpected(t.show())),
                }
                Ok(e)
            }
            Some(Tok::Name(n)) => Ok(N::Num(if n == "e" { std::f64::consts::E } else { std::f64::consts::PI })),
            Some(Tok::Sqrt) => Ok(N::Sqrt(Box::new(self.primary()?))),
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

fn ev(n: &N) -> Result<f64, CalcErr> {
    match n {
        N::Num(x) => Ok(*x),
        N::Neg(a) => Ok(-ev(a)?),
        N::Pct(a) => Ok(ev(a)? / 100.0),
        N::Sqrt(a) => {
            let x = ev(a)?;
            if x < 0.0 {
                return Err(CalcErr::NegRoot);
            }
            fin(x.sqrt())
        }
        N::Bin(op, l, r) => {
            let a = ev(l)?;
            // «200 + 10%» — десять процентов от 200
            if let (true, N::Pct(p)) = (matches!(op, '+' | '-'), &**r) {
                let b = a * ev(p)? / 100.0;
                return fin(if *op == '+' { a + b } else { a - b });
            }
            let b = ev(r)?;
            match op {
                '+' => fin(a + b),
                '-' => fin(a - b),
                '*' => fin(a * b),
                '/' => {
                    if b == 0.0 {
                        Err(CalcErr::DivZero)
                    } else {
                        fin(a / b)
                    }
                }
                _ => {
                    if a == 0.0 && b < 0.0 {
                        return Err(CalcErr::DivZero);
                    }
                    fin(a.powf(b))
                }
            }
        }
    }
}

/// значение выражения (ещё не округлённое для показа)
pub fn evaluate(s: &str) -> Result<f64, CalcErr> {
    let t = lex(s)?;
    if t.is_empty() {
        return Err(CalcErr::Empty);
    }
    let mut p = P { t, i: 0 };
    let n = p.expr()?;
    match p.peek() {
        None => {}
        Some(Tok::RP) => return Err(CalcErr::ExtraClose),
        Some(t) => return Err(CalcErr::Unexpected(t.show())),
    }
    ev(&n)
}

/// выражение → готовая строка ответа
pub fn calc_str(s: &str) -> Result<String, CalcErr> {
    evaluate(s).map(fmt_num)
}

/// число для показа: 15 значащих цифр, не больше 12 знаков после запятой, без хвоста нулей;
/// от 1e15 — как 1.5e20
pub fn fmt_num(x: f64) -> String {
    if x == 0.0 || !x.is_finite() {
        return "0".into();
    }
    if x.abs() >= 1e15 {
        let s = format!("{:.14e}", x);
        let (m, e) = s.split_once('e').unwrap_or((&s, "0"));
        let m = if m.contains('.') { m.trim_end_matches('0').trim_end_matches('.') } else { m };
        return format!("{m}e{e}");
    }
    let y: f64 = format!("{:.14e}", x).parse().unwrap_or(x);
    let mut s = format!("{:.12}", y);
    if s.contains('.') {
        s = s.trim_end_matches('0').trim_end_matches('.').to_string();
    }
    if s == "-0" || s.is_empty() {
        s = "0".into();
    }
    s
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
        for l in ["ru", "en", "pt-BR"] {
            crate::i18n::set(l);
            for e in [CalcErr::Empty, CalcErr::DivZero, CalcErr::Unfinished, CalcErr::ExtraClose, CalcErr::BadChar('$'), CalcErr::BadName("x".into()), CalcErr::Unexpected("×".into()), CalcErr::NegRoot, CalcErr::TooBig, CalcErr::NotReal, CalcErr::BelowZero] {
                assert!(!e.message().is_empty());
            }
        }
        crate::i18n::set("ru");
    }
}
