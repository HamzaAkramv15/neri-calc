// Что человек набрал: строка выражения, ответ, ошибка, история. Без окна и без цвета, поэтому
// всё это проверяется тестами. Знаки в строке — те, что на кнопках: × ÷ −.
// В режиме «математика» буквы остаются буквами (x — переменная), запятая разделяет аргументы,
// а слова mod and or xor shl shr — знаки между числами.

use crate::calc::{self, CalcErr, Ctx, Fmt, Out};
use crate::hist::{self, Entry};

#[derive(Default)]
pub struct Pad {
    pub expr: String,
    /// после «=»: ответ показан, строка осталась сверху
    pub done: bool,
    pub err: Option<CalcErr>,
    /// ответ простой строкой (для истории и «взять в расчёт»)
    pub last: Option<String>,
    pub last_val: Option<f64>,
    /// сообщение после определения функции
    pub note: Option<String>,
    pub hist: Vec<Entry>,
    /// история изменилась: окно её сохранит
    pub dirty: bool,
    pub ctx: Ctx,
    pub fmt: Fmt,
}

pub const MAX_LEN: usize = 200;

fn is_op(c: char) -> bool {
    matches!(c, '+' | '−' | '×' | '÷' | '^')
}

fn is_word_op(k: &str) -> bool {
    matches!(k, "mod" | "and" | "or" | "xor" | "shl" | "shr")
}

impl Pad {
    pub fn new(hist: Vec<Entry>) -> Pad {
        Pad { hist, ..Pad::default() }
    }

    pub fn math(&self) -> bool {
        self.ctx.math
    }

    pub fn set_math(&mut self, on: bool) {
        self.ctx.math = on;
        if !on {
            self.fmt = Fmt::default();
        }
        self.err = None;
    }

    fn norm(&self, c: char) -> char {
        match c {
            '*' | '·' => '×',
            'x' | 'X' if !self.ctx.math => '×',
            '/' | ':' => '÷',
            '-' | '–' | '—' => '−',
            ',' if !self.ctx.math => '.',
            c => c,
        }
    }

    /// набрано число с точкой в самом конце строки
    fn tail_has_dot(&self) -> bool {
        for c in self.expr.chars().rev() {
            if c == '.' {
                return true;
            }
            if !c.is_ascii_digit() {
                return false;
            }
        }
        false
    }

    /// кусок текста с кнопки или клавиатуры
    pub fn input(&mut self, text: &str) {
        for c in text.chars() {
            let c = self.norm(c);
            self.input_char(c);
        }
    }

    /// в начале новой строки после ответа: знак продолжает ответ, всё остальное начинает заново
    fn start_after_answer(&mut self, continues: bool) {
        if !self.done {
            return;
        }
        self.done = false;
        let ans = self.last.clone().unwrap_or_default().replace('-', "−");
        if continues {
            self.expr = ans;
        } else {
            self.expr.clear();
        }
    }

    fn input_char(&mut self, c: char) {
        let math = self.ctx.math;
        if c.is_control() || c == '=' {
            return;
        }
        if c == ' ' {
            // пробел нужен только между словами-знаками
            if math && !self.done && !self.expr.is_empty() && !self.expr.ends_with(' ') && self.expr.chars().count() < MAX_LEN {
                self.expr.push(' ');
            }
            return;
        }
        let allowed = c.is_ascii_digit() || is_op(c) || matches!(c, '.' | '(' | ')' | '%' | '√' | 'π') || c.is_ascii_alphabetic() || (math && matches!(c, '!' | ',' | ';' | '_' | 'τ' | 'φ'));
        if !allowed {
            return;
        }
        self.err = None;
        self.note = None;
        self.start_after_answer(is_op(c) || c == '%' || c == '!');
        if self.expr.chars().count() >= MAX_LEN {
            return;
        }
        let last = self.expr.trim_end().chars().last();
        match c {
            '.' => {
                if self.tail_has_dot() {
                    return;
                }
                if last.map(|l| l.is_ascii_digit()).unwrap_or(false) && !self.expr.ends_with(' ') {
                    self.expr.push('.');
                } else {
                    // «.5» → «0.5»
                    self.expr.push_str("0.");
                }
            }
            '+' | '×' | '÷' | '^' => {
                match last {
                    None | Some('(') | Some(',') | Some(';') => {} // в начале такому знаку делать нечего
                    Some(l) if is_op(l) => {
                        self.expr = self.expr.trim_end().to_string();
                        self.expr.pop();
                        // «2×−» и потом «+»: заменяем и минус
                        if matches!(self.expr.chars().last(), Some('×' | '÷' | '^')) {
                            self.expr.pop();
                        }
                        self.expr.push(c);
                    }
                    Some(_) => self.expr.push(c),
                }
            }
            '−' => match last {
                // двойной минус и «+−» заменяем, а «2×−3» разрешён
                Some('−') | Some('+') => {
                    self.expr = self.expr.trim_end().to_string();
                    self.expr.pop();
                    self.expr.push('−');
                }
                _ => self.expr.push('−'),
            },
            '%' | '!' => match last {
                Some(l) if l.is_ascii_digit() || l == ')' || l == c || l == '.' || (c == '!' && l.is_ascii_alphabetic()) => self.expr.push(c),
                _ => {}
            },
            ',' | ';' => {
                let open = self.expr.chars().filter(|&c| c == '(').count();
                let shut = self.expr.chars().filter(|&c| c == ')').count();
                if open > shut && matches!(last, Some(l) if l.is_ascii_alphanumeric() || l == ')' || l == '.' || l == '%') {
                    self.expr.push(c);
                }
            }
            ')' => {
                // закрывать нечего — не пускаем
                let open = self.expr.chars().filter(|&c| c == '(').count();
                let shut = self.expr.chars().filter(|&c| c == ')').count();
                if open > shut && !matches!(last, None | Some('(') | Some(',') | Some(';') | Some('+' | '−' | '×' | '÷' | '^')) {
                    self.expr.push(')');
                }
            }
            c => self.expr.push(c),
        }
    }

    /// слово-знак между числами: mod and or xor shl shr
    pub fn op_word(&mut self, w: &str) {
        if !self.ctx.math {
            return;
        }
        self.err = None;
        self.start_after_answer(true);
        if self.expr.is_empty() || self.expr.chars().count() + w.len() + 2 > MAX_LEN {
            return;
        }
        let t = self.expr.trim_end().to_string();
        if matches!(t.chars().last(), Some('+' | '−' | '×' | '÷' | '^' | '(' | ',' | ';')) {
            return;
        }
        self.expr = format!("{t} {w} ");
    }

    /// левая часть присваивания набрана: «x» или «f(x)»
    pub fn can_assign(&self) -> bool {
        if !self.ctx.math || self.expr.is_empty() || self.done {
            return false;
        }
        let e = self.expr.to_ascii_lowercase();
        let ident = |s: &str| s.chars().next().is_some_and(|c| c.is_ascii_alphabetic()) && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
        match e.strip_suffix(')').and_then(|x| x.split_once('(')) {
            Some((f, p)) => ident(f) && ident(p),
            None => ident(&e),
        }
    }

    /// знак «=» внутри строки (присваивание и определение функции)
    pub fn input_eq(&mut self) {
        if self.can_assign() && self.expr.chars().count() < MAX_LEN {
            self.err = None;
            self.expr.push('=');
        }
    }

    pub fn backspace(&mut self) {
        if self.done {
            self.clear();
            return;
        }
        self.err = None;
        self.note = None;
        // слово-знак стирается целиком вместе с пробелами
        if self.expr.ends_with(' ') {
            let t = self.expr.trim_end().to_string();
            if let Some(i) = t.rfind(' ') {
                if is_word_op(&t[i + 1..]) {
                    self.expr = t[..i].to_string();
                    return;
                }
            }
        }
        self.expr.pop();
    }

    pub fn clear(&mut self) {
        self.expr.clear();
        self.err = None;
        self.note = None;
        self.done = false;
    }

    /// «=»: true, если появился ответ
    pub fn equals(&mut self) -> bool {
        if self.expr.trim().is_empty() || self.done {
            return false;
        }
        match self.ctx.run(&self.expr) {
            Ok(out) => {
                let plain = Fmt { mode: calc::FmtMode::Auto, digits: self.fmt.digits };
                match out {
                    Out::Value(v) | Out::Set(_, v) => {
                        let r = plain.show(v);
                        hist::push(&mut self.hist, self.expr.trim(), &r);
                        self.last = Some(r);
                        self.last_val = Some(v);
                        self.note = None;
                    }
                    Out::Func(sig) => {
                        hist::push(&mut self.hist, self.expr.trim(), &sig);
                        self.last = None;
                        self.last_val = None;
                        self.note = Some(crate::tf!("{} задана", "{} is defined", "{} definida", sig));
                    }
                }
                self.dirty = true;
                self.done = true;
                self.err = None;
                true
            }
            Err(e) => {
                self.err = Some(e);
                false
            }
        }
    }

    /// число, что сейчас на экране (ответ или предварительное значение)
    pub fn value(&self) -> Option<f64> {
        if self.err.is_some() {
            return None;
        }
        if self.done {
            return self.last_val;
        }
        if self.expr.trim().is_empty() {
            return None;
        }
        self.ctx.preview(&self.expr).ok()
    }

    /// число для крупной строки
    pub fn shown(&self) -> String {
        if let Some(e) = &self.err {
            return e.message();
        }
        if let Some(n) = &self.note {
            return n.clone();
        }
        if self.done {
            return self.last_val.map(|v| self.fmt.show(v)).unwrap_or_default();
        }
        if self.expr.is_empty() {
            return "0".into();
        }
        match self.ctx.preview(&self.expr) {
            Ok(v) => self.fmt.show(v),
            // выражение ещё не дописано: показываем то число, что набирают сейчас
            Err(_) => {
                let tail: String = self.expr.chars().rev().take_while(|c| c.is_ascii_digit() || *c == '.').collect::<Vec<_>>().into_iter().rev().collect();
                if tail.is_empty() {
                    "0".into()
                } else {
                    tail
                }
            }
        }
    }

    /// то, что копируется: ответ, а пока его нет — предварительное значение
    pub fn copy_text(&self) -> Option<String> {
        self.value().map(|v| self.fmt.show(v))
    }

    pub fn reuse_expr(&mut self, i: usize) {
        if let Some(e) = self.hist.get(i) {
            self.expr = e.expr.clone();
            self.done = false;
            self.err = None;
            self.note = None;
        }
    }

    pub fn reuse_result(&mut self, i: usize) {
        if let Some(e) = self.hist.get(i).cloned() {
            self.input(&e.result);
        }
    }

    pub fn clear_history(&mut self) {
        self.hist.clear();
        self.dirty = true;
    }

    pub fn has_memory(&self) -> bool {
        self.ctx.mem != 0.0
    }

    /// кнопки и клавиши с особым смыслом
    pub fn press(&mut self, key: &str) {
        match key {
            "C" => self.clear(),
            "<" => self.backspace(),
            "=" => {
                self.equals();
            }
            "√" => self.input("√("),
            "SET" => self.input_eq(),
            "M+" | "M-" => {
                if let Some(v) = self.value() {
                    self.ctx.mem += if key == "M+" { v } else { -v };
                    if self.ctx.mem.abs() < 1e-300 {
                        self.ctx.mem = 0.0;
                    }
                }
            }
            "MR" => {
                let t = Fmt { mode: calc::FmtMode::Auto, digits: 15 }.show(self.ctx.mem);
                self.input(&t);
            }
            "MC" => self.ctx.mem = 0.0,
            k if is_word_op(k) => self.op_word(k),
            k => self.input(k),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typed(s: &str) -> Pad {
        let mut p = Pad::default();
        p.input(s);
        p
    }

    #[test]
    fn digits_build_a_number() {
        assert_eq!(typed("123").expr, "123");
    }
    #[test]
    fn ascii_signs_become_button_signs() {
        assert_eq!(typed("2*3/4-1").expr, "2×3÷4−1");
    }
    #[test]
    fn comma_is_a_dot() {
        assert_eq!(typed("1,5").expr, "1.5");
    }
    #[test]
    fn second_dot_in_a_number_is_ignored() {
        assert_eq!(typed("1.2.3").expr, "1.23");
        assert_eq!(typed("1.2+3.4.5").expr, "1.2+3.45");
    }
    #[test]
    fn leading_dot_gets_a_zero() {
        assert_eq!(typed(".5").expr, "0.5");
        assert_eq!(typed("2+.5").expr, "2+0.5");
    }
    #[test]
    fn operator_replaces_operator() {
        assert_eq!(typed("2+×3").expr, "2×3");
        assert_eq!(typed("2×+3").expr, "2+3");
    }
    #[test]
    fn minus_after_multiply_is_a_sign() {
        assert_eq!(typed("2×-3").expr, "2×−3");
    }
    #[test]
    fn plus_after_sign_replaces_both() {
        assert_eq!(typed("2×-+3").expr, "2+3");
    }
    #[test]
    fn double_minus_is_one_minus() {
        assert_eq!(typed("5--3").expr, "5−3");
    }
    #[test]
    fn no_operator_at_the_start_but_minus() {
        assert_eq!(typed("*5").expr, "5");
        assert_eq!(typed("-5").expr, "−5");
        assert_eq!(typed("(*5").expr, "(5");
    }
    #[test]
    fn percent_only_after_a_number() {
        assert_eq!(typed("%5").expr, "5");
        assert_eq!(typed("5%").expr, "5%");
        assert_eq!(typed("5+%").expr, "5+");
    }
    #[test]
    fn closing_bracket_needs_an_open_one() {
        assert_eq!(typed("2)").expr, "2");
        assert_eq!(typed("(2)").expr, "(2)");
        assert_eq!(typed("(2))").expr, "(2)");
        assert_eq!(typed("()").expr, "(");
    }
    #[test]
    fn junk_keys_are_ignored() {
        assert_eq!(typed("1 2\n3\t$#").expr, "123");
    }
    #[test]
    fn letters_are_allowed_for_names() {
        assert_eq!(typed("sqrt(9)").expr, "sqrt(9)");
    }
    #[test]
    fn equals_gives_the_answer() {
        let mut p = typed("2+3×4");
        assert!(p.equals());
        assert!(p.done);
        assert_eq!(p.shown(), "14");
    }
    #[test]
    fn live_preview_before_equals() {
        assert_eq!(typed("2+3").shown(), "5");
        assert_eq!(typed("").shown(), "0");
    }
    #[test]
    fn preview_of_unfinished_shows_the_tail() {
        assert_eq!(typed("2+").shown(), "0");
        assert_eq!(typed("12×3+4.5").shown(), "40.5");
        assert_eq!(typed("1÷0").shown(), "0");
    }
    #[test]
    fn error_shows_a_message_and_keeps_the_text() {
        let _g = crate::i18n::lang_lock();
        crate::i18n::set("en");
        let mut p = typed("5÷0");
        assert!(!p.equals());
        assert_eq!(p.shown(), "cannot divide by zero");
        assert_eq!(p.expr, "5÷0");
        crate::i18n::set("ru");
    }
    #[test]
    fn typing_after_an_error_clears_the_error() {
        let mut p = typed("5÷0");
        p.equals();
        p.backspace();
        assert!(p.err.is_none());
        p.input("2");
        assert_eq!(p.shown(), "2.5");
    }
    #[test]
    fn operator_after_answer_continues_it() {
        let mut p = typed("2+3");
        p.equals();
        p.input("×2");
        assert_eq!(p.expr, "5×2");
        assert!(!p.done);
    }
    #[test]
    fn digit_after_answer_starts_over() {
        let mut p = typed("2+3");
        p.equals();
        p.input("7");
        assert_eq!(p.expr, "7");
    }
    #[test]
    fn negative_answer_continues_with_the_button_minus() {
        let mut p = typed("2−5");
        p.equals();
        p.input("+1");
        assert_eq!(p.expr, "−3+1");
        p.equals();
        assert_eq!(p.shown(), "-2");
    }
    #[test]
    fn equals_twice_does_not_duplicate_history() {
        let mut p = typed("1+1");
        p.equals();
        p.equals();
        assert_eq!(p.hist.len(), 1);
    }
    #[test]
    fn empty_equals_does_nothing() {
        let mut p = Pad::default();
        assert!(!p.equals());
        assert!(p.hist.is_empty());
        assert!(p.err.is_none());
    }
    #[test]
    fn history_gets_the_expression_and_answer() {
        let mut p = typed("2×3");
        p.equals();
        assert_eq!(p.hist[0], Entry { expr: "2×3".into(), result: "6".into() });
        assert!(p.dirty);
    }
    #[test]
    fn failed_calculation_is_not_saved() {
        let mut p = typed("1÷0");
        p.equals();
        assert!(p.hist.is_empty());
    }
    #[test]
    fn backspace_removes_one_sign() {
        let mut p = typed("123");
        p.backspace();
        assert_eq!(p.expr, "12");
    }
    #[test]
    fn backspace_after_answer_clears_all() {
        let mut p = typed("1+1");
        p.equals();
        p.backspace();
        assert!(p.expr.is_empty() && !p.done);
    }
    #[test]
    fn backspace_on_empty_is_fine() {
        let mut p = Pad::default();
        p.backspace();
        assert!(p.expr.is_empty());
    }
    #[test]
    fn clear_resets_everything_but_history() {
        let mut p = typed("1+1");
        p.equals();
        p.clear();
        assert!(p.expr.is_empty() && !p.done && p.err.is_none());
        assert_eq!(p.hist.len(), 1);
    }
    #[test]
    fn reuse_expression_from_history() {
        let mut p = typed("2×3");
        p.equals();
        p.clear();
        p.reuse_expr(0);
        assert_eq!(p.expr, "2×3");
        assert!(!p.done);
    }
    #[test]
    fn reuse_result_from_history_appends() {
        let mut p = typed("2×3");
        p.equals();
        p.clear();
        p.input("1+");
        p.reuse_result(0);
        assert_eq!(p.expr, "1+6");
    }
    #[test]
    fn reuse_with_a_bad_index_is_harmless() {
        let mut p = Pad::default();
        p.reuse_expr(5);
        p.reuse_result(5);
        assert!(p.expr.is_empty());
    }
    #[test]
    fn clear_history_empties_it_and_marks_dirty() {
        let mut p = typed("1+1");
        p.equals();
        p.dirty = false;
        p.clear_history();
        assert!(p.hist.is_empty() && p.dirty);
    }
    #[test]
    fn copy_text_is_the_answer() {
        let mut p = typed("2+2");
        assert_eq!(p.copy_text().as_deref(), Some("4"));
        p.equals();
        assert_eq!(p.copy_text().as_deref(), Some("4"));
        assert_eq!(Pad::default().copy_text(), None);
        let mut e = typed("1÷0");
        e.equals();
        assert_eq!(e.copy_text(), None);
    }
    #[test]
    fn length_is_limited() {
        let mut p = Pad::default();
        p.input(&"1".repeat(500));
        assert_eq!(p.expr.chars().count(), MAX_LEN);
    }
    #[test]
    fn sqrt_button_opens_a_bracket() {
        let mut p = Pad::default();
        p.press("√");
        p.input("16");
        assert_eq!(p.shown(), "4");
    }
    #[test]
    fn button_keys() {
        let mut p = Pad::default();
        for k in ["1", "2", "+", "3", "="] {
            p.press(k);
        }
        assert_eq!(p.shown(), "15");
        p.press("<");
        assert!(p.expr.is_empty());
        p.press("9");
        p.press("C");
        assert!(p.expr.is_empty());
    }
    #[test]
    fn pi_button() {
        let mut p = Pad::default();
        p.press("π");
        assert_eq!(p.shown(), "3.14159265359");
    }
    #[test]
    fn percent_flow_like_a_shop_calculator() {
        let mut p = typed("200+10%");
        p.equals();
        assert_eq!(p.shown(), "220");
    }
    #[test]
    fn the_whole_story_of_float_noise() {
        let mut p = typed("0.1+0.2");
        p.equals();
        assert_eq!(p.shown(), "0.3");
    }
}
