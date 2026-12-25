// Язык калькулятора: надписи по-русски, английский по таблице при отрисовке, бразильский португальский —
// по таблице от английского (i18n_pt_br.rs). Какой язык — решает neri_px::i18n (общий выбор для всех программ).

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

pub use neri_px::i18n::{code, pt_br, set, translated};

/// тесты, что меняют язык, идут по одному: язык общий для всего процесса
#[cfg(test)]
pub fn lang_lock() -> std::sync::MutexGuard<'static, ()> {
    static L: Mutex<()> = Mutex::new(());
    L.lock().unwrap_or_else(|e| e.into_inner())
}

/// `shot`: собирать надписи, которые остались без перевода
static AUDIT: AtomicBool = AtomicBool::new(false);
static MISSED: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// перевод целой надписи (английский по PAIRS, португальский по PT_BR от английского); нет — как есть
pub fn tr(s: &str) -> &str {
    if !translated() {
        return s;
    }
    let english = table().get(s).copied().unwrap_or(s);
    let out = select(s, english);
    let known = table().contains_key(s);
    let name = neri_px::i18n::LANGS.iter().any(|l| l.1 == s);
    let ru = s.chars().any(|c| matches!(c, 'а'..='я' | 'А'..='Я' | 'ё' | 'Ё'));
    let missing = (!known && !name && ru) || (pt_br() && known && !lang_table().is_some_and(|t| t.contains_key(english)));
    if AUDIT.load(Ordering::Relaxed) && missing {
        if let Ok(mut m) = MISSED.lock() {
            if !m.iter().any(|x| x == out) {
                m.push(out.to_string());
            }
        }
    }
    out
}

/// пара прямо в коде: русская и английская, остальные языки — по английской
pub fn select<'a>(ru: &'a str, en: &'a str) -> &'a str {
    if !translated() {
        return ru;
    }
    lang_table().and_then(|t| t.get(en).copied()).unwrap_or(en)
}

pub fn audit(on: bool) {
    AUDIT.store(on, Ordering::Relaxed);
}

/// надписи без перевода с прошлого вызова
pub fn take_missed() -> Vec<String> {
    MISSED.lock().map(|mut m| std::mem::take(&mut *m)).unwrap_or_default()
}

/// строка с подстановками: русский, английский и португальский шаблоны рядом (литералы: Rust
/// проверяет аргументы при сборке); остальные языки — по английскому шаблону и таблице языка (localize)
#[macro_export]
macro_rules! tf {
    ($ru:literal, $en:literal, $pt:literal $(, $a:expr)* $(,)?) => {
        if $crate::i18n::pt_br() {
            format!($pt $(, $a)*)
        } else if $crate::i18n::translated() {
            format!($en $(, $a)*)
        } else {
            format!($ru $(, $a)*)
        }
    };
}

fn table() -> &'static HashMap<&'static str, &'static str> {
    static T: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    T.get_or_init(|| PAIRS.iter().copied().collect())
}

/// таблица текущего языка от английского; у русского и английского её нет
fn lang_table() -> Option<&'static HashMap<&'static str, &'static str>> {
    static T: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    match code() {
        "pt-BR" => Some(T.get_or_init(|| PT_BR.iter().copied().collect())),
        _ => None,
    }
}

include!("i18n_pt_br.rs");

const PAIRS: &[(&str, &str)] = &[
    ("калькулятор", "calculator"),
    ("переводчик", "converter"),
    ("история", "history"),
    ("истории пока нет", "no history yet"),
    ("очистить", "clear"),
    ("назад", "back"),
    ("копировать · ctrl+c", "copy · ctrl+c"),
    ("скопировано", "copied"),
    ("нечего копировать", "nothing to copy"),
    ("нажми на строку, чтобы взять её", "click a row to use it"),
    ("строка", "expression"),
    ("ответ", "result"),
    ("введи число", "type a number"),
    ("результат · нажми — скопируется", "results · click to copy"),
    ("из", "from"),
    ("нечего считать", "nothing to calculate"),
    ("на ноль делить нельзя", "cannot divide by zero"),
    ("выражение не дописано", "the expression is not finished"),
    ("лишняя закрывающая скобка", "there is a closing bracket without an opening one"),
    ("у отрицательного числа нет корня", "a negative number has no square root"),
    ("число слишком большое", "the number is too big"),
    ("такого числа не существует", "this number does not exist"),
    ("ниже абсолютного нуля", "below absolute zero"),
    ("логарифм есть только у числа больше нуля", "log needs a number above zero"),
    ("asin и acos работают с числами от −1 до 1", "asin and acos need a number from -1 to 1"),
    ("у тангенса в этом угле нет значения", "tangent has no value at this angle"),
    ("факториал нужен целому числу не меньше 0", "factorial needs a whole number >= 0"),
    ("здесь нужны целые числа", "this needs whole numbers"),
    ("nCr и nPr: целые числа, r не больше n", "nCr and nPr need whole numbers with r not above n"),
    ("корень чётной степени из отрицательного числа не существует", "an even root of a negative number does not exist"),
    ("функция слишком глубоко вызывает сама себя", "the function calls itself too deeply"),
    ("не могу прочитать определение", "I cannot read this definition"),
    ("обычный", "normal"),
    ("математика", "math"),
    ("углы", "trig"),
    ("лог", "log"),
    ("числа", "num"),
    ("биты", "bits"),
    ("авто", "auto"),
    ("фикс", "fixed"),
    ("длина", "length"),
    ("масса", "mass"),
    ("температура", "temperature"),
    ("данные", "data size"),
    ("время", "time"),
    ("мм", "mm"),
    ("см", "cm"),
    ("м", "m"),
    ("км", "km"),
    ("дюйм", "inch"),
    ("фут", "foot"),
    ("ярд", "yard"),
    ("миля", "mile"),
    ("мг", "mg"),
    ("г", "g"),
    ("кг", "kg"),
    ("т", "tonne"),
    ("унция", "ounce"),
    ("фунт", "pound"),
    ("бит", "bit"),
    ("Б", "B"),
    ("КБ", "KB"),
    ("МБ", "MB"),
    ("ГБ", "GB"),
    ("ТБ", "TB"),
    ("КиБ", "KiB"),
    ("МиБ", "MiB"),
    ("ГиБ", "GiB"),
    ("мс", "ms"),
    ("с", "s"),
    ("мин", "min"),
    ("ч", "h"),
    ("сут", "day"),
    ("нед", "week"),
    ("здесь будут твои вычисления", "your calculations will be here"),
    ("очистить историю?", "clear the history?"),
    ("оставить", "keep"),
];
