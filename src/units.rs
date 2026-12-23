// Переводчик единиц: длина, масса, температура, данные, время. Без валют и без сети.
// У каждой единицы множитель к основной единице категории; температура считается через кельвины.

use crate::calc::CalcErr;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cat {
    Length,
    Mass,
    Temp,
    Data,
    Time,
}

pub const CATS: [Cat; 5] = [Cat::Length, Cat::Mass, Cat::Temp, Cat::Data, Cat::Time];

pub struct Unit {
    /// надпись по-русски (как и все надписи в коде), перевод — по таблице
    pub name: &'static str,
    /// сколько основных единиц в одной (температура: не используется)
    pub k: f64,
}

const fn u(name: &'static str, k: f64) -> Unit {
    Unit { name, k }
}

const LENGTH: &[Unit] = &[u("мм", 0.001), u("см", 0.01), u("м", 1.0), u("км", 1000.0), u("дюйм", 0.0254), u("фут", 0.3048), u("ярд", 0.9144), u("миля", 1609.344)];
const MASS: &[Unit] = &[u("мг", 0.000001), u("г", 0.001), u("кг", 1.0), u("т", 1000.0), u("унция", 0.028349523125), u("фунт", 0.45359237)];
const TEMP: &[Unit] = &[u("°C", 0.0), u("°F", 0.0), u("K", 0.0)];
const DATA: &[Unit] = &[u("бит", 0.125), u("Б", 1.0), u("КБ", 1e3), u("МБ", 1e6), u("ГБ", 1e9), u("ТБ", 1e12), u("КиБ", 1024.0), u("МиБ", 1048576.0), u("ГиБ", 1073741824.0)];
const TIME: &[Unit] = &[u("мс", 0.001), u("с", 1.0), u("мин", 60.0), u("ч", 3600.0), u("сут", 86400.0), u("нед", 604800.0)];

impl Cat {
    pub fn units(self) -> &'static [Unit] {
        match self {
            Cat::Length => LENGTH,
            Cat::Mass => MASS,
            Cat::Temp => TEMP,
            Cat::Data => DATA,
            Cat::Time => TIME,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Cat::Length => "длина",
            Cat::Mass => "масса",
            Cat::Temp => "температура",
            Cat::Data => "данные",
            Cat::Time => "время",
        }
    }
    /// единица, с которой удобно начать
    pub fn default_from(self) -> usize {
        match self {
            Cat::Length => 3,
            Cat::Mass => 2,
            Cat::Temp => 0,
            Cat::Data => 3,
            Cat::Time => 3,
        }
    }
}

fn to_kelvin(i: usize, v: f64) -> f64 {
    match i {
        0 => v + 273.15,
        1 => (v - 32.0) * 5.0 / 9.0 + 273.15,
        _ => v,
    }
}

fn from_kelvin(i: usize, k: f64) -> f64 {
    match i {
        0 => k - 273.15,
        1 => (k - 273.15) * 9.0 / 5.0 + 32.0,
        _ => k,
    }
}

/// значение `v` в единице `from` → в единице `to` той же категории
pub fn convert(cat: Cat, from: usize, to: usize, v: f64) -> Result<f64, CalcErr> {
    let us = cat.units();
    if from >= us.len() || to >= us.len() {
        return Err(CalcErr::Empty);
    }
    if cat == Cat::Temp {
        let k = to_kelvin(from, v);
        // чуть ниже нуля из-за погрешности не считаем ошибкой
        if k < -1e-9 {
            return Err(CalcErr::BelowZero);
        }
        return Ok(from_kelvin(to, k.max(0.0)));
    }
    if !v.is_finite() {
        return Err(CalcErr::TooBig);
    }
    let r = v * us[from].k / us[to].k;
    if r.is_finite() {
        Ok(r)
    } else {
        Err(CalcErr::TooBig)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calc::fmt_num;

    fn cv(cat: Cat, from: &str, to: &str, v: f64) -> String {
        let us = cat.units();
        let f = us.iter().position(|x| x.name == from).expect("from");
        let t = us.iter().position(|x| x.name == to).expect("to");
        match convert(cat, f, t, v) {
            Ok(r) => fmt_num(r),
            Err(e) => format!("ERR {:?}", e),
        }
    }

    #[test]
    fn length_metric() {
        assert_eq!(cv(Cat::Length, "км", "м", 1.0), "1000");
        assert_eq!(cv(Cat::Length, "м", "см", 1.5), "150");
        assert_eq!(cv(Cat::Length, "см", "мм", 2.5), "25");
        assert_eq!(cv(Cat::Length, "мм", "км", 1_000_000.0), "1");
    }
    #[test]
    fn length_imperial() {
        assert_eq!(cv(Cat::Length, "дюйм", "см", 1.0), "2.54");
        assert_eq!(cv(Cat::Length, "фут", "см", 1.0), "30.48");
        assert_eq!(cv(Cat::Length, "фут", "дюйм", 1.0), "12");
        assert_eq!(cv(Cat::Length, "ярд", "фут", 1.0), "3");
        assert_eq!(cv(Cat::Length, "миля", "км", 1.0), "1.609344");
        assert_eq!(cv(Cat::Length, "км", "миля", 1.609344), "1");
        assert_eq!(cv(Cat::Length, "миля", "ярд", 1.0), "1760");
    }
    #[test]
    fn mass() {
        assert_eq!(cv(Cat::Mass, "кг", "г", 1.0), "1000");
        assert_eq!(cv(Cat::Mass, "т", "кг", 2.0), "2000");
        assert_eq!(cv(Cat::Mass, "г", "мг", 1.0), "1000");
        assert_eq!(cv(Cat::Mass, "фунт", "кг", 1.0), "0.45359237");
        assert_eq!(cv(Cat::Mass, "фунт", "унция", 1.0), "16");
        assert_eq!(cv(Cat::Mass, "унция", "г", 1.0), "28.349523125");
    }
    #[test]
    fn temperature_basics() {
        assert_eq!(cv(Cat::Temp, "°C", "°F", 0.0), "32");
        assert_eq!(cv(Cat::Temp, "°C", "°F", 100.0), "212");
        assert_eq!(cv(Cat::Temp, "°F", "°C", 32.0), "0");
        assert_eq!(cv(Cat::Temp, "°F", "°C", 212.0), "100");
        assert_eq!(cv(Cat::Temp, "°C", "K", 0.0), "273.15");
        assert_eq!(cv(Cat::Temp, "K", "°C", 273.15), "0");
    }
    #[test]
    fn temperature_more() {
        assert_eq!(cv(Cat::Temp, "°C", "°F", -40.0), "-40");
        assert_eq!(cv(Cat::Temp, "°F", "°C", -40.0), "-40");
        assert_eq!(cv(Cat::Temp, "°C", "°F", 37.0), "98.6");
        assert_eq!(cv(Cat::Temp, "°F", "K", 32.0), "273.15");
        assert_eq!(cv(Cat::Temp, "°C", "°C", 21.5), "21.5");
        assert_eq!(cv(Cat::Temp, "°F", "°C", 100.0), "37.777777777778");
    }
    #[test]
    fn below_absolute_zero() {
        assert_eq!(cv(Cat::Temp, "°C", "K", -300.0), "ERR BelowZero");
        assert_eq!(cv(Cat::Temp, "K", "°C", -1.0), "ERR BelowZero");
        assert_eq!(cv(Cat::Temp, "°F", "°C", -500.0), "ERR BelowZero");
        assert_eq!(cv(Cat::Temp, "°C", "K", -273.15), "0");
    }
    #[test]
    fn data_decimal_and_binary() {
        assert_eq!(cv(Cat::Data, "КБ", "Б", 1.0), "1000");
        assert_eq!(cv(Cat::Data, "КиБ", "Б", 1.0), "1024");
        assert_eq!(cv(Cat::Data, "ГБ", "МБ", 1.0), "1000");
        assert_eq!(cv(Cat::Data, "ГиБ", "МиБ", 1.0), "1024");
        assert_eq!(cv(Cat::Data, "Б", "бит", 1.0), "8");
        assert_eq!(cv(Cat::Data, "ТБ", "ГБ", 2.0), "2000");
        assert_eq!(cv(Cat::Data, "ГиБ", "ГБ", 1.0), "1.073741824");
        assert_eq!(cv(Cat::Data, "МБ", "МиБ", 1.0), "0.953674316406");
    }
    #[test]
    fn time() {
        assert_eq!(cv(Cat::Time, "ч", "мин", 1.0), "60");
        assert_eq!(cv(Cat::Time, "сут", "ч", 1.0), "24");
        assert_eq!(cv(Cat::Time, "нед", "сут", 1.0), "7");
        assert_eq!(cv(Cat::Time, "мин", "с", 1.5), "90");
        assert_eq!(cv(Cat::Time, "с", "мс", 1.0), "1000");
        assert_eq!(cv(Cat::Time, "ч", "с", 1.0), "3600");
        assert_eq!(cv(Cat::Time, "мин", "ч", 90.0), "1.5");
    }
    #[test]
    fn same_unit_is_identity() {
        for cat in CATS {
            for i in 0..cat.units().len() {
                let r = convert(cat, i, i, 12.5).expect("ok");
                assert_eq!(fmt_num(r), "12.5", "{:?} {}", cat, i);
            }
        }
    }
    #[test]
    fn round_trip_is_stable() {
        for cat in CATS {
            let n = cat.units().len();
            for i in 0..n {
                for j in 0..n {
                    let a = convert(cat, i, j, 42.0).expect("ok");
                    let b = convert(cat, j, i, a).expect("ok");
                    assert_eq!(fmt_num(b), "42", "{:?} {} {}", cat, i, j);
                }
            }
        }
    }
    #[test]
    fn zero_stays_zero() {
        for cat in [Cat::Length, Cat::Mass, Cat::Data, Cat::Time] {
            for j in 0..cat.units().len() {
                assert_eq!(fmt_num(convert(cat, 0, j, 0.0).expect("ok")), "0");
            }
        }
    }
    #[test]
    fn negative_values_pass_through() {
        assert_eq!(cv(Cat::Length, "м", "см", -2.0), "-200");
        assert_eq!(cv(Cat::Mass, "кг", "г", -0.5), "-500");
    }
    #[test]
    fn out_of_range_unit_is_an_error() {
        assert!(convert(Cat::Length, 99, 0, 1.0).is_err());
        assert!(convert(Cat::Time, 0, 99, 1.0).is_err());
    }
    #[test]
    fn overflow_is_an_error() {
        assert_eq!(convert(Cat::Length, 3, 0, f64::MAX), Err(CalcErr::TooBig));
        assert_eq!(convert(Cat::Length, 0, 0, f64::INFINITY), Err(CalcErr::TooBig));
    }
    #[test]
    fn every_category_has_units_and_a_valid_default() {
        for cat in CATS {
            assert!(cat.units().len() >= 3);
            assert!(cat.default_from() < cat.units().len());
            assert!(!cat.label().is_empty());
        }
    }
    #[test]
    fn unit_names_are_unique_in_a_category() {
        for cat in CATS {
            let us = cat.units();
            for (i, a) in us.iter().enumerate() {
                for b in &us[i + 1..] {
                    assert_ne!(a.name, b.name);
                }
            }
        }
    }
    #[test]
    fn factors_are_positive() {
        for cat in [Cat::Length, Cat::Mass, Cat::Data, Cat::Time] {
            assert!(cat.units().iter().all(|u| u.k > 0.0));
        }
    }
}
