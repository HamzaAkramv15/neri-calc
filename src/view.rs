// Состояние окна калькулятора и его отрисовка. Окно (app.rs) передаёт сюда ввод и забирает эффекты.

use crate::calc::{self, Angle, CalcErr, Fmt};
use crate::font::{self, PX};
use crate::gfx::{BoxStyle, R};
use crate::i18n::tr;
use crate::pad::Pad;
use crate::state::Settings;
use crate::ui::{Cur, Tone};
use neri_px::orbit;
use neri_px::states::{self, Ask, Confirm, Size, State};
use crate::units::{self, Cat, CATS};
use std::time::Instant;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Page {
    Calc,
    Convert,
}

/// страницы научных клавиш
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum KPage {
    Trig,
    Log,
    Num,
    Prog,
}

pub const KPAGES: [KPage; 4] = [KPage::Trig, KPage::Log, KPage::Num, KPage::Prog];

impl KPage {
    pub fn id(self) -> u8 {
        KPAGES.iter().position(|p| *p == self).unwrap_or(0) as u8
    }
    pub fn from_id(i: u8) -> KPage {
        KPAGES.get(i as usize).copied().unwrap_or(KPage::Trig)
    }
    pub fn label(self) -> &'static str {
        match self {
            KPage::Trig => "углы",
            KPage::Log => "лог",
            KPage::Num => "числа",
            KPage::Prog => "биты",
        }
    }
}

pub type Key = (&'static str, &'static str);

/// пять рядов по четыре клавиши: подпись, что вводит
pub fn math_keys(p: KPage) -> [[Key; 4]; 5] {
    match p {
        KPage::Trig => [
            [("sin", "sin("), ("cos", "cos("), ("tan", "tan("), ("π", "π")],
            [("asin", "asin("), ("acos", "acos("), ("atan", "atan("), ("e", "e")],
            [("sinh", "sinh("), ("cosh", "cosh("), ("tanh", "tanh("), ("τ", "τ")],
            [("φ", "φ"), ("c", "c"), ("g", "g"), ("ans", "ans")],
            [("x", "x"), ("set", "SET"), (",", ","), ("y", "y")],
        ],
        KPage::Log => [
            [("ln", "ln("), ("log", "log("), ("log2", "log2("), ("logb", "logb(")],
            [("exp", "exp("), ("10^x", "10^"), ("e^x", "e^"), ("x^y", "^")],
            [("x^2", "^2"), ("x^3", "^3"), ("1/x", "1/("), ("abs", "abs(")],
            [("cbrt", "cbrt("), ("nroot", "nthroot("), ("n!", "!"), ("sign", "sign(")],
            [("x", "x"), ("set", "SET"), (",", ","), ("ans", "ans")],
        ],
        KPage::Num => [
            [("abs", "abs("), ("floor", "floor("), ("ceil", "ceil("), ("round", "round(")],
            [("mod", "mod"), ("gcd", "gcd("), ("lcm", "lcm("), ("%", "%")],
            [("nCr", "ncr("), ("nPr", "npr("), ("n!", "!"), ("1/x", "1/(")],
            [("M+", "M+"), ("M-", "M-"), ("MR", "MR"), ("MC", "MC")],
            [("x", "x"), ("set", "SET"), (",", ","), ("ans", "ans")],
        ],
        KPage::Prog => [
            [("0x", "0x"), ("0b", "0b"), ("0o", "0o"), (",", ",")],
            [("A", "A"), ("B", "B"), ("C", "C"), ("D", "D")],
            [("E", "E"), ("F", "F"), ("and", "and"), ("or", "or")],
            [("xor", "xor"), ("not", "not("), ("shl", "shl"), ("shr", "shr")],
            [("mod", "mod"), ("x", "x"), ("set", "SET"), ("ans", "ans")],
        ],
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    Mode(bool),
    KPage(KPage),
    Angle,
    Format,
    Digits(i8),
    /// клавиша научного блока: что вводит
    MKey(&'static str),
    Block,
    Bg,
    /// кнопка клавиатуры: что вводит (или команда C, <, =)
    Key(&'static str),
    Page(Page),
    Hist,
    HistClear,
    /// the danger card: wipe it
    HistClearYes,
    /// the danger card: keep it
    HistClearNo,
    HistExpr(usize),
    HistRes(usize),
    Copy,
    Cat(usize),
    From(usize),
    Row(usize),
    Close,
}

impl neri_px::ui::Action for Act {
    fn block() -> Self {
        Act::Block
    }
}
pub type Ui<'a, 'b> = neri_px::ui::Ui<'a, 'b, Act>;

#[derive(Clone, Debug, PartialEq)]
pub enum Fx {
    Close,
    Copy(String),
    SaveHistory,
    SaveState,
    /// окно просит такой минимальный размер
    MinSize(i32, i32),
}

pub struct Conv {
    pub cat: usize,
    pub from: usize,
    pub pad: Pad,
}

pub struct V {
    pub look: crate::look::Look,
    /// when the window opened: the shared Window reveal of the Orbit look runs from here
    pub born: Instant,
    pub pad: Pad,
    pub page: Page,
    pub hist_open: bool,
    /// the danger card before the history is wiped (None: closed)
    pub confirm: Option<Confirm>,
    pub hscroll: usize,
    pub conv: Conv,
    pub w: i32,
    pub h: i32,
    pub ptr: Option<(f64, f64)>,
    pub toast: Option<(String, Instant)>,
    pub fx: Vec<Fx>,
    pub kpage: KPage,
    pub angle: Angle,
    pub fmt: Fmt,
}

/// клавиши: подпись, что вводит, тон
const KEYS: [[(&str, &str, Tone); 4]; 6] = [
    [("C", "C", Tone::Plain), ("DEL", "<", Tone::Plain), ("(", "(", Tone::Plain), (")", ")", Tone::Plain)],
    [("√", "√", Tone::Plain), ("^", "^", Tone::Plain), ("%", "%", Tone::Plain), ("÷", "÷", Tone::Primary)],
    [("7", "7", Tone::Plain), ("8", "8", Tone::Plain), ("9", "9", Tone::Plain), ("×", "×", Tone::Primary)],
    [("4", "4", Tone::Plain), ("5", "5", Tone::Plain), ("6", "6", Tone::Plain), ("−", "−", Tone::Primary)],
    [("1", "1", Tone::Plain), ("2", "2", Tone::Plain), ("3", "3", Tone::Plain), ("+", "+", Tone::Primary)],
    [("π", "π", Tone::Plain), ("0", "0", Tone::Plain), (".", ".", Tone::Plain), ("=", "=", Tone::Primary)],
];

impl V {
    pub fn new(look: crate::look::Look, hist: Vec<crate::hist::Entry>, st: Settings) -> V {
        let mut v = V {
            look,
            born: Instant::now(),
            pad: Pad::new(hist),
            page: Page::Calc,
            hist_open: false,
            confirm: None,
            hscroll: 0,
            conv: Conv { cat: 0, from: CATS[0].default_from(), pad: Pad::default() },
            w: 300,
            h: 440,
            ptr: None,
            toast: None,
            fx: vec![],
            kpage: KPage::from_id(st.kpage),
            angle: st.angle,
            fmt: Fmt { mode: st.fmt, digits: st.digits },
        };
        v.pad.set_math(st.math);
        v.sync_pad();
        if st.math {
            v.w = 600;
        }
        v
    }

    pub fn math(&self) -> bool {
        self.pad.math()
    }

    pub fn settings(&self) -> Settings {
        Settings { math: self.math(), kpage: self.kpage.id(), angle: self.angle, fmt: self.fmt.mode, digits: self.fmt.digits }
    }

    /// угол и вид чисел для блокнота: в обычном режиме — стандартные
    fn sync_pad(&mut self) {
        self.pad.ctx.angle = self.angle;
        self.conv.pad.ctx.angle = self.angle;
        self.pad.fmt = if self.math() { self.fmt } else { Fmt::default() };
    }

    pub fn set_math(&mut self, on: bool) {
        if on == self.math() {
            return;
        }
        self.pad.set_math(on);
        self.hist_open = false;
        self.sync_pad();
        self.fx.push(Fx::SaveState);
        self.fx.push(if on { Fx::MinSize(MATH_W, 520) } else { Fx::MinSize(300, 440) });
        // the window is resized by what the app draws: set both sides for the new mode, not only the width (a normal pad
        // switched to math kept 440 high, and math switched back to normal kept 600 wide)
        let (w, h) = if on { MATH_OPEN } else { NORMAL_OPEN };
        self.w = w;
        self.h = h;
    }

    pub fn toggle_mode(&mut self) {
        let on = !self.math();
        self.set_math(on);
    }

    pub fn title(&self) -> String {
        match self.page {
            Page::Calc => tr("калькулятор").to_string(),
            Page::Convert => tr("переводчик").to_string(),
        }
    }

    pub fn toast(&mut self, s: impl Into<String>) {
        self.toast = Some((s.into(), Instant::now()));
    }

    pub fn tick(&mut self) -> bool {
        match &self.toast {
            Some((_, t)) if t.elapsed().as_millis() > 2600 => {
                self.toast = None;
                true
            }
            _ => false,
        }
    }

    fn after_pad(&mut self) {
        if self.pad.dirty {
            self.pad.dirty = false;
            self.fx.push(Fx::SaveHistory);
        }
    }

    /// текст с клавиатуры
    pub fn type_text(&mut self, s: &str) {
        match self.page {
            Page::Calc => {
                if s == "=" {
                    // в «математике» после имени «=» — присваивание, иначе — ответ
                    if self.pad.can_assign() {
                        self.pad.input_eq();
                    } else {
                        self.pad.equals();
                    }
                } else {
                    self.pad.input(s);
                }
                self.hist_open = false;
            }
            Page::Convert => self.conv.pad.input(s),
        }
        self.after_pad();
    }

    pub fn enter(&mut self) {
        if self.page == Page::Calc {
            self.pad.equals();
            self.hist_open = false;
            self.after_pad();
        }
    }

    pub fn backspace(&mut self) {
        match self.page {
            Page::Calc => self.pad.backspace(),
            Page::Convert => self.conv.pad.backspace(),
        }
    }

    pub fn clear(&mut self) {
        match self.page {
            Page::Calc => self.pad.clear(),
            Page::Convert => self.conv.pad.clear(),
        }
    }

    /// Esc: закрывает историю, потом стирает набранное, потом окно
    pub fn escape(&mut self) {
        if self.confirm.is_some() {
            self.confirm = None;
        } else if self.hist_open {
            self.hist_open = false;
        } else if self.page == Page::Calc && (!self.pad.expr.is_empty() || self.pad.err.is_some()) || self.page == Page::Convert && !self.conv.pad.expr.is_empty() {
            self.clear();
        } else {
            self.fx.push(Fx::Close);
        }
    }

    pub fn toggle_page(&mut self) {
        self.page = if self.page == Page::Calc { Page::Convert } else { Page::Calc };
        self.hist_open = false;
    }

    pub fn copy(&mut self) {
        let text = match self.page {
            Page::Calc => self.pad.copy_text(),
            Page::Convert => self.conv_rows().into_iter().next().and_then(|r| r.1.ok()),
        };
        match text {
            Some(t) => {
                self.fx.push(Fx::Copy(t));
                self.toast(tr("скопировано"));
            }
            None => self.toast(tr("нечего копировать")),
        }
    }

    pub fn cat(&self) -> Cat {
        CATS[self.conv.cat.min(CATS.len() - 1)]
    }

    /// число из поля переводчика
    pub fn conv_value(&self) -> Result<f64, CalcErr> {
        calc::evaluate(&self.conv.pad.expr)
    }

    /// строки результата: (индекс единицы, значение или ошибка), без исходной единицы
    pub fn conv_rows(&self) -> Vec<(usize, Result<String, CalcErr>)> {
        let cat = self.cat();
        let v = self.conv_value();
        (0..cat.units().len())
            .filter(|&i| i != self.conv.from)
            .map(|i| (i, v.clone().and_then(|x| units::convert(cat, self.conv.from, i, x)).map(calc::fmt_num)))
            .collect()
    }

    pub fn act(&mut self, a: Act) {
        match a {
            Act::Key(k) => {
                match self.page {
                    Page::Calc => self.pad.press(k),
                    Page::Convert => match k {
                        "C" => self.conv.pad.clear(),
                        "<" => self.conv.pad.backspace(),
                        k => self.conv.pad.input(k),
                    },
                }
                self.after_pad();
            }
            Act::Page(p) => {
                self.page = p;
                self.hist_open = false;
            }
            Act::Hist => {
                self.hist_open = !self.hist_open;
                self.hscroll = 0;
            }
            Act::HistClear => self.confirm = Some(Confirm::default()),
            Act::HistClearNo => self.confirm = None,
            Act::HistClearYes => {
                self.confirm = None;
                self.pad.clear_history();
                self.hscroll = 0;
                self.after_pad();
            }
            Act::HistExpr(i) => {
                self.pad.reuse_expr(i);
                self.hist_open = false;
            }
            Act::HistRes(i) => {
                self.pad.reuse_result(i);
                self.hist_open = false;
            }
            Act::Copy => self.copy(),
            Act::Cat(i) => {
                if i < CATS.len() && i != self.conv.cat {
                    self.conv.cat = i;
                    self.conv.from = CATS[i].default_from();
                }
            }
            Act::From(i) => {
                if i < self.cat().units().len() {
                    self.conv.from = i;
                }
            }
            Act::Row(i) => {
                if let Some((_, Ok(s))) = self.conv_rows().into_iter().find(|r| r.0 == i) {
                    self.fx.push(Fx::Copy(s));
                    self.toast(tr("скопировано"));
                }
            }
            Act::Close => self.fx.push(Fx::Close),
            Act::Mode(on) => self.set_math(on),
            Act::KPage(p) => {
                self.kpage = p;
                self.fx.push(Fx::SaveState);
            }
            Act::Angle => {
                self.angle = self.angle.next();
                self.sync_pad();
                self.fx.push(Fx::SaveState);
            }
            Act::Format => {
                self.fmt.mode = self.fmt.mode.next();
                self.sync_pad();
                self.fx.push(Fx::SaveState);
            }
            Act::Digits(d) => {
                self.fmt.digits = (self.fmt.digits as i32 + d as i32).clamp(1, 15) as u8;
                self.sync_pad();
                self.fx.push(Fx::SaveState);
            }
            Act::MKey(k) => {
                self.pad.press(k);
                self.after_pad();
            }
            Act::Block | Act::Bg => {}
        }
    }

    pub fn scroll(&mut self, d: i32) {
        if !self.hist_open {
            return;
        }
        let max = self.pad.hist.len().saturating_sub(1);
        self.hscroll = (self.hscroll as i32 + d).clamp(0, max as i32) as usize;
    }
}

const M: i32 = 12;
pub const MATH_W: i32 = 560;
/// the size a mode opens at, and the size the window takes when the mode is switched while it is open
pub const MATH_OPEN: (i32, i32) = (600, 520);
pub const NORMAL_OPEN: (i32, i32) = (300, 440);

/// a text button: the Orbit pill/key kit, or the old bevelled button
fn pbtn(ui: &mut Ui, r: R, label: &str, tone: Tone, sel: bool, enabled: bool, act: Act) {
    if orbit::on() {
        let kind = match tone {
            Tone::Primary => orbit::Kind::Primary,
            Tone::Danger => orbit::Kind::Danger,
            _ => orbit::Kind::Plain,
        };
        orbit::button(ui, r, label, PX, kind, sel, enabled, 0, act);
    } else {
        ui.button(r, label, "", tone, sel, enabled, act);
    }
}

/// an icon-only button
fn ibtn(ui: &mut Ui, r: R, icon: &str, sel: bool, act: Act) {
    if orbit::on() {
        orbit::icon_btn(ui, r, icon, sel, true, act);
    } else {
        ui.button(r, "", icon, Tone::Ghost, sel, true, act);
    }
}

/// a key whose label is a drawn sign: the plate, the press and the colours of `orbit::button`, the sign from `keyglyph` (the key still carries its label for assistive tech)
fn glyph_key(ui: &mut Ui, r: R, label: &str, kind: orbit::Kind, radius: i32, act: Act) {
    let k = orbit::tok(ui);
    ui.note(neri_px::a11y::Role::Button, label, "", r, false, false, true, 0.0);
    let hov = ui.hover(r);
    let down = hov && ui.down;
    let (p, run) = neri_px::motion::follow((r.x, r.y + 1_000_000), if down { 1.0 } else { 0.0 });
    ui.anim |= run;
    let pr = r.inset((p * 2.0).round() as i32);
    let (fill, line, fg) = match kind {
        orbit::Kind::Primary => (if hov { k.roles.accent.lerp(neri_px::theme::WHITE, 0.18) } else { k.roles.accent }, crate::gfx::C(0), k.on_accent),
        _ => (if hov { k.glass.card_hover } else { k.glass.card }, if hov { k.border.glass_hover } else { k.border.soft }, k.roles.text),
    };
    ui.cv.plate(pr, radius.min(pr.h / 2), &neri_px::shape::Coat::fill(fill).with_border(line, 1));
    // the sign is as tall as the digits next to it: a third of the key, in even pixels
    let size = ((pr.h.min(pr.w) as f32 * 0.55) as i32 / 2 * 2).clamp(16, 30);
    crate::keyglyph::paint(&mut ui.cv, label, pr, size, fg);
    ui.zone(r, act, Cur::Pointer);
}

fn kbtn(ui: &mut Ui, r: R, label: &str, face: font::Face, tone: Tone, act: Act) {
    if orbit::on() {
        // keys: card tier with a soft border, the operators in the accent, the clear keys in the error tint; round 16 like the Control Center tiles
        let k = orbit::tok(ui);
        let kind = match tone {
            Tone::Primary => orbit::Kind::Primary,
            Tone::Danger => orbit::Kind::Danger,
            _ => orbit::Kind::Plain,
        };
        if crate::keyglyph::has(label) {
            glyph_key(ui, r, label, kind, k.radii.lg.min(r.h / 3 + 4), act);
            return;
        }
        orbit::button(ui, r, label, face, kind, false, true, k.radii.lg.min(r.h / 3 + 4), act);
        return;
    }
    ui.note(neri_px::a11y::Role::Button, label, "", r, false, false, true, 0.0);
    let t = ui.t;
    let hov = ui.hover(r);
    let down = hov && ui.down;
    let h = if hov { 1.0 } else { 0.0 };
    let fill = match tone {
        Tone::Primary => t.red.lerp(t.ember, h * 0.45),
        Tone::Danger => t.err.lerp(t.ember, h * 0.3),
        _ => t.surface.lerp(t.surface_hi, h),
    };
    let fg = match tone {
        Tone::Primary => t.on_accent,
        Tone::Danger => neri_px::theme::WHITE,
        _ => t.text,
    };
    let outline = if tone == Tone::Plain { t.border.lerp(t.red, h) } else { neri_px::theme::CLEAR };
    let d = if down { 1 } else { 0 };
    ui.cv.pxbox(R::new(r.x + d, r.y + d, r.w, r.h), &BoxStyle::new(fill, outline).shadow(2).bevel(true).pressed(down));
    let mut face = face;
    while face.px > 11 && ui.w(face, label) > r.w - 8 {
        face = font::px(face.px - 1);
    }
    ui.cv.text_center(ui.f, face, R::new(r.x + d, r.y + d, r.w, r.h), label, fg);
    ui.zone(r, act, Cur::Pointer);
}

/// the display and the field of the converter: a glass card in the Orbit look, the old bevelled box otherwise
fn card(ui: &mut Ui, r: R, fill: crate::gfx::C, line: crate::gfx::C) {
    if orbit::on() {
        let c = orbit::card_fill(ui);
        orbit::card(ui, r, c);
    } else {
        ui.cv.pxbox(r, &BoxStyle::new(fill, line));
    }
}

/// надпись справа в рамке: самый крупный размер, который помещается
fn big_right(ui: &mut Ui, r: R, s: &str, max: u16, min: u16, c: crate::gfx::C) {
    let mut px = max;
    while px > min && ui.w(font::px(px), s) > r.w {
        px -= 2;
    }
    ui.cv.text_right(ui.f, font::px(px), r, s, c);
}

/// хвост строки, который помещается в ширину
fn tail_fit(ui: &mut Ui, s: &str, w: i32) -> String {
    if ui.w(PX, s) <= w {
        return s.to_string();
    }
    let cs: Vec<char> = s.chars().collect();
    for i in 1..cs.len() {
        let t: String = std::iter::once('…').chain(cs[i..].iter().copied()).collect();
        if ui.w(PX, &t) <= w {
            return t;
        }
    }
    s.to_string()
}

fn tabs(ui: &mut Ui, v: &V, w: i32) {
    let t = ui.t;
    if !orbit::on() {
        ui.cv.fill(R::new(0, 0, w, 44), t.panel.alpha(0.9));
        ui.cv.fill(R::new(0, 43, w, 1), t.border);
    }
    ui.zone(R::new(0, 0, w, 44), Act::Block, Cur::Default);
    let labels = [(Page::Calc, tr("калькулятор")), (Page::Convert, tr("переводчик"))];
    let mut x = M;
    for (p, l) in labels {
        let bw = ui.w(PX, l) + 28;
        pbtn(ui, R::new(x, 7, bw, 30), l, Tone::Plain, v.page == p, true, Act::Page(p));
        x += bw + 6;
    }
    let bs = 30;
    ibtn(ui, R::new(w - bs - 8, 7, bs, bs), "close", false, Act::Close);
    if v.page == Page::Calc {
        ibtn(ui, R::new(w - bs * 2 - 12, 7, bs, bs), "clock", v.hist_open, Act::Hist);
    }
}

pub fn draw(ui: &mut Ui, v: &V, w: i32, h: i32) {
    let t = ui.t;
    let ob = orbit::on();
    // Orbit: the shared Window reveal (fade, grow from 0.92) when the window opens
    let open = orbit::frame(&v.look.motion, neri_px::motion::Reveal::Window, neri_px::motion::Group::Window, v.born, true);
    if ob {
        ui.cv.opacity = open.0.alpha;
    }
    ui.cv.clear(if ob { orbit::plate(ui) } else { t.bg.alpha(t.glass.max(0.9)) });
    ui.zone(R::new(0, 0, w, h), Act::Bg, Cur::Default);
    tabs(ui, v, w);
    match v.page {
        Page::Calc => calc_page(ui, v, w, h),
        Page::Convert => conv_page(ui, v, w, h),
    }
    if let Some((s, born)) = &v.toast {
        if born.elapsed().as_millis() < 2600 {
            let tw = ui.w(PX, s).min(w - 60) + 36;
            let r = R::new((w - tw) / 2, h - 56, tw, 32);
            if ob {
                let k = orbit::tok(ui);
                ui.cv.glass(r, neri_px::tokens::pill(r.h), k.glass.popup_solid, k.border.glass, k.border.highlight, 6);
                orbit::glyph(ui, "info", R::new(r.x + 10, r.y, 18, r.h), 14, k.roles.accent);
            } else {
                ui.cv.pxbox(r, &BoxStyle::new(t.panel.alpha(0.97), t.red).shadow(3));
                ui.cv.fill(R::new(r.x + 12, r.cy() - 3, 6, 6), t.red);
            }
            ui.text_in(PX, R::new(r.x + 26, r.y, r.w - 32, r.h), s, t.text);
            ui.anim = true;
        }
    }
    if let Some(c) = &v.confirm {
        let line = crate::tf!("{} записей исчезнут насовсем", "{} entries will be gone for good", "{} registros sumirão de vez", v.pad.hist.len());
        let ask = Ask { icon: "trash", title: "очистить историю?", consequence: &line, danger: "очистить", safe: "оставить" };
        states::confirm_overlay(ui, R::new(0, 0, w, h), &ask, c.focus, Act::HistClearYes, Act::HistClearNo);
    }
    if ob {
        ui.cv.opacity = 1.0;
        if open.1 {
            ui.anim = true;
            ui.cv.zoom_about(w as f32 / 2.0, h as f32 / 2.0, open.0.scale);
        }
    }
}

/// переключатель режима и (в «математике») угол, вид чисел и знаки
fn strip(ui: &mut Ui, v: &V, w: i32, y: i32) {
    let t = ui.t;
    let mut x = M;
    for (on, l) in [(false, tr("обычный")), (true, tr("математика"))] {
        let bw = ui.w(PX, l) + 24;
        pbtn(ui, R::new(x, y, bw, 28), l, Tone::Plain, v.math() == on, true, Act::Mode(on));
        x += bw + 4;
    }
    if !v.math() {
        return;
    }
    let mut rx = w - M;
    let sm = 28;
    rx -= sm;
    pbtn(ui, R::new(rx, y, sm, 28), "+", Tone::Plain, false, v.fmt.digits < 15, Act::Digits(1));
    let dl = crate::tf!("{} зн.", "{} dig.", "{} díg.", v.fmt.digits);
    let dw = ui.w(PX, &dl) + 16;
    rx -= 4 + dw;
    ui.cv.text_center(ui.f, PX, R::new(rx, y, dw, 28), &dl, t.text_dim);
    rx -= 4 + sm;
    pbtn(ui, R::new(rx, y, sm, 28), "−", Tone::Plain, false, v.fmt.digits > 1, Act::Digits(-1));
    let fl = tr(v.fmt.mode.label());
    let fw = ui.w(PX, fl).max(ui.w(PX, "GRAD")) + 20;
    rx -= 8 + fw;
    pbtn(ui, R::new(rx, y, fw, 28), fl, Tone::Plain, false, true, Act::Format);
    let al = v.angle.label();
    rx -= 4 + fw;
    pbtn(ui, R::new(rx, y, fw, 28), al, Tone::Plain, false, true, Act::Angle);
}

fn calc_page(ui: &mut Ui, v: &V, w: i32, h: i32) {
    let t = ui.t;
    let math = v.math();
    strip(ui, v, w, 50);
    let prog = math && v.kpage == KPage::Prog;
    let dh = if math { (h / 6).clamp(92, 118) } else { (h / 5).clamp(100, 140) } + if prog { 56 } else { 0 };
    let disp = R::new(M, 86, w - 2 * M, dh);
    card(ui, disp, t.code_bg, t.border);
    ui.zone(disp, Act::Block, Cur::Default);
    let inner = disp.inset(10);
    // строка выражения; после «=» — с равно
    let line = if v.pad.done { format!("{} =", v.pad.expr) } else { v.pad.expr.clone() };
    let line = tail_fit(ui, &line, inner.w - 76);
    ui.cv.text_right(ui.f, PX, R::new(inner.x + 76, inner.y, inner.w - 76, 22), &line, t.text_dim);
    ibtn(ui, R::new(disp.x + 6, disp.y + 6, 28, 28), "copy", false, Act::Copy);
    if v.pad.has_memory() {
        ui.cv.text_in(ui.f, PX, R::new(disp.x + 40, disp.y + 6, 30, 28), "M", t.ember);
    }
    let shown = v.pad.shown();
    let (col, max) = if v.pad.err.is_some() {
        (t.err, 20)
    } else if v.pad.done {
        (t.text_hi, 44)
    } else {
        (t.text, 40)
    };
    let bh = if prog { 48 } else { inner.h - 26 };
    let rr = R::new(inner.x, inner.y + 26, inner.w, bh);
    ui.note(neri_px::a11y::Role::Heading, &shown, "", rr, false, false, true, 0.0);
    big_right(ui, rr, &shown, max, 16, col);
    if prog {
        let names = ["HEX", "BIN", "OCT"];
        let bs = v.pad.value().and_then(calc::bases);
        for (i, n) in names.iter().enumerate() {
            let r = R::new(inner.x, inner.y + 26 + 50 + i as i32 * 18, inner.w, 18);
            ui.cv.text_in(ui.f, PX, r, n, t.text_faint);
            let val = bs.as_ref().map(|b| b[i].clone()).unwrap_or_else(|| "—".into());
            ui.cv.text_right(ui.f, PX, R::new(r.x + 40, r.y, r.w - 40, r.h), &val, t.text_dim);
        }
    }
    let area = R::new(M, disp.bottom() + 10, w - 2 * M, (h - M - disp.bottom() - 10).max(60));
    if v.hist_open {
        history(ui, v, area);
        return;
    }
    let gap = if math { 6 } else { 8 };
    let rows = 6;
    let ch = (area.h - gap * (rows - 1)) / rows;
    let small = ch < 48;
    if !math {
        let cw = (area.w - gap * 3) / 4;
        let face = font::px(if small { 22 } else { 28 });
        for (row, keys) in KEYS.iter().enumerate() {
            for (col, (label, send, tone)) in keys.iter().enumerate() {
                let r = R::new(area.x + col as i32 * (cw + gap), area.y + row as i32 * (ch + gap), cw, ch);
                kbtn(ui, r, label, face, *tone, Act::Key(send));
            }
        }
        return;
    }
    // «математика»: слева научные клавиши по страницам, справа обычные цифры
    let bw = (area.w - 12) / 2;
    let cw = (bw - gap * 3) / 4;
    let face = font::px(if small { 18 } else { 22 });
    let lx = area.x;
    let rx = area.x + bw + 12;
    for (i, pg) in KPAGES.iter().enumerate() {
        let r = R::new(lx + i as i32 * (cw + gap), area.y, cw, ch);
        pbtn(ui, r, tr(pg.label()), Tone::Plain, v.kpage == *pg, true, Act::KPage(*pg));
    }
    for (row, keys) in math_keys(v.kpage).iter().enumerate() {
        for (col, (label, send)) in keys.iter().enumerate() {
            if label.is_empty() {
                continue;
            }
            let r = R::new(lx + col as i32 * (cw + gap), area.y + (row as i32 + 1) * (ch + gap), cw, ch);
            let tone = if matches!(*send, "M+" | "M-" | "MR" | "MC") { Tone::Ghost } else { Tone::Plain };
            kbtn(ui, r, label, font::px(if label.chars().count() <= 2 { face.px } else { 16 }), tone, Act::MKey(send));
        }
    }
    for (row, keys) in KEYS.iter().enumerate() {
        for (col, (label, send, tone)) in keys.iter().enumerate() {
            let (label, send) = if row == 5 && col == 0 { (",", ",") } else { (*label, *send) };
            let r = R::new(rx + col as i32 * (cw + gap), area.y + row as i32 * (ch + gap), cw, ch);
            kbtn(ui, r, label, face, *tone, Act::Key(send));
        }
    }
}

fn history(ui: &mut Ui, v: &V, area: R) {
    let t = ui.t;
    card(ui, area, t.panel.alpha(0.97), t.border);
    ui.zone(area, Act::Block, Cur::Default);
    ui.text_in(PX, R::new(area.x + 12, area.y + 6, area.w / 2, 30), tr("история"), t.text);
    if !v.pad.hist.is_empty() {
        let bw = ui.w(PX, tr("очистить")) + 28;
        if orbit::on() {
            pbtn(ui, R::new(area.right() - bw - 8, area.y + 6, bw, 28), tr("очистить"), Tone::Danger, false, true, Act::HistClear);
        } else {
            ui.button(R::new(area.right() - bw - 8, area.y + 6, bw, 28), tr("очистить"), "trash", Tone::Danger, false, true, Act::HistClear);
        }
    }
    ui.cv.fill(R::new(area.x + 6, area.y + 40, area.w - 12, 1), t.border);
    if v.pad.hist.is_empty() {
        states::show(ui, R::new(area.x, area.y + 40, area.w, area.h - 40), State::empty("clock", "истории пока нет", "здесь будут твои вычисления").size(if area.h < 200 { Size::Compact } else { Size::Full }));
        return;
    }
    let rowh = 40;
    let list = R::new(area.x + 6, area.y + 46, area.w - 12, area.h - 46 - 26);
    let n = (list.h / rowh).max(1) as usize;
    let res_w = v.pad.hist.iter().skip(v.hscroll).take(n).map(|e| ui.w(PX, &format!("= {}", e.result))).max().unwrap_or(0);
    for (k, e) in v.pad.hist.iter().enumerate().skip(v.hscroll).take(n) {
        let r = R::new(list.x, list.y + (k - v.hscroll) as i32 * rowh, list.w, rowh - 4);
        // the answer column is as wide as the longest answer on show needs (up to 60 %), the expression gets the rest
        let split = r.right() - (res_w + 24).clamp(r.w * 2 / 5, r.w * 3 / 5);
        let (le, ri) = (R::new(r.x, r.y, split - r.x, r.h), R::new(split, r.y, r.right() - split, r.h));
        for (zr, act) in [(le, Act::HistExpr(k)), (ri, Act::HistRes(k))] {
            let hov = ui.hover(zr);
            if hov {
                if orbit::on() {
                    orbit::hover(ui, zr);
                } else {
                    ui.cv.fill(zr, t.selection.alpha(0.6));
                }
            }
            ui.note(neri_px::a11y::Role::Button, &if matches!(act, Act::HistExpr(_)) { e.expr.clone() } else { e.result.clone() }, "", zr, false, false, true, 0.0);
            ui.zone(zr, act, Cur::Pointer);
        }
        ui.text_in(PX, R::new(r.x + 8, r.y, le.w - 12, r.h), &e.expr, t.text_dim);
        ui.cv.text_right(ui.f, PX, R::new(ri.x, r.y, ri.w - 8, r.h), &format!("= {}", e.result), t.text);
        if !orbit::on() {
            ui.cv.fill(R::new(r.x, r.bottom() + 1, r.w, 1), t.border.alpha(0.5));
        }
    }
    ui.cv.text_in(ui.f, PX, R::new(area.x + 12, area.bottom() - 24, area.w - 24, 22), tr("нажми на строку, чтобы взять её"), t.text_faint);
}

/// кнопки с надписями в несколько строк: (прямоугольники, низ)
fn flow(ui: &mut Ui, x: i32, y: i32, w: i32, labels: &[String], h: i32) -> (Vec<R>, i32) {
    let gap = 6;
    let mut out = vec![];
    let (mut cx, mut cy) = (x, y);
    for l in labels {
        let bw = (ui.w(PX, l) + 24).max(44);
        if cx + bw > x + w && cx > x {
            cx = x;
            cy += h + gap;
        }
        out.push(R::new(cx, cy, bw, h));
        cx += bw + gap;
    }
    (out, cy + h)
}

fn conv_page(ui: &mut Ui, v: &V, w: i32, h: i32) {
    let t = ui.t;
    let cats: Vec<String> = CATS.iter().map(|c| tr(c.label()).to_string()).collect();
    let (rects, bottom) = flow(ui, M, 54, w - 2 * M, &cats, 30);
    for (i, r) in rects.iter().enumerate() {
        pbtn(ui, *r, &cats[i], Tone::Plain, i == v.conv.cat, true, Act::Cat(i));
    }
    let cat = v.cat();
    let us = cat.units();
    // поле ввода
    let box_r = R::new(M, bottom + 12, w - 2 * M, 84);
    card(ui, box_r, t.code_bg, t.border);
    ui.zone(box_r, Act::Block, Cur::Default);
    let inner = box_r.inset(10);
    let from_name = tr(us[v.conv.from.min(us.len() - 1)].name);
    ui.text_in(PX, R::new(inner.x, inner.y, inner.w / 2, 22), &format!("{} {}", tr("из"), from_name), t.text_dim);
    let ex = &v.conv.pad.expr;
    let val = v.conv_value();
    let (txt, col) = match (ex.is_empty(), &val) {
        (true, _) => (tr("введи число").to_string(), t.text_faint),
        (false, Ok(_)) => (ex.clone(), t.text_hi),
        (false, Err(e)) => (e.message(), t.err),
    };
    let rr = R::new(inner.x, inner.y + 24, inner.w, inner.h - 24);
    ui.note(neri_px::a11y::Role::Heading, &txt, "", rr, false, false, true, 0.0);
    big_right(ui, rr, &txt, 36, 16, col);
    // единицы «из»
    let names: Vec<String> = us.iter().map(|u| tr(u.name).to_string()).collect();
    let (rects, bottom) = flow(ui, M, box_r.bottom() + 12, w - 2 * M, &names, 28);
    for (i, r) in rects.iter().enumerate() {
        pbtn(ui, *r, &names[i], if orbit::on() { Tone::Plain } else { Tone::Ghost }, i == v.conv.from, true, Act::From(i));
    }
    // результаты
    let top = bottom + 12;
    ui.text_in(PX, R::new(M, top, w - 2 * M, 20), tr("результат · нажми — скопируется"), t.text_dim);
    let rows = v.conv_rows();
    let avail = (h - M - top - 26).max(40);
    let rowh = (avail / rows.len().max(1) as i32).clamp(22, 36);
    for (k, (i, res)) in rows.iter().enumerate() {
        let r = R::new(M, top + 26 + k as i32 * rowh, w - 2 * M, rowh - 2);
        let hov = ui.hover(r);
        if orbit::on() {
            if hov {
                orbit::hover(ui, r);
            }
        } else {
            ui.cv.fill(r, if hov { t.selection.alpha(0.6) } else { t.surface.alpha(if k % 2 == 0 { 0.5 } else { 0.25 }) });
        }
        ui.zone(r, Act::Row(*i), Cur::Pointer);
        ui.note(neri_px::a11y::Role::Button, &format!("{} {}", res.clone().unwrap_or_default(), names[*i]), "", r, false, false, true, 0.0);
        ui.text_in(PX, R::new(r.x + 10, r.y, 90, r.h), &names[*i], t.text_dim);
        match res {
            Ok(s) => {
                ui.cv.text_right(ui.f, PX, R::new(r.x, r.y, r.w - 10, r.h), s, t.text);
            }
            Err(e) if !ex.is_empty() && *i == rows[0].0 => {
                ui.cv.text_right(ui.f, PX, R::new(r.x, r.y, r.w - 10, r.h), &e.message(), t.err);
            }
            Err(_) => {
                ui.cv.text_right(ui.f, PX, R::new(r.x, r.y, r.w - 10, r.h), "—", t.text_faint);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v() -> V {
        V::new(crate::look::Look::load_mode("calc", None), vec![], Settings::default())
    }

    #[test]
    fn typing_and_enter_fill_the_history_and_ask_to_save() {
        let mut v = v();
        v.type_text("2+2");
        v.enter();
        assert_eq!(v.pad.shown(), "4");
        assert!(v.fx.contains(&Fx::SaveHistory));
    }
    #[test]
    fn escape_goes_history_then_text_then_window() {
        let mut v = v();
        v.type_text("5");
        v.act(Act::Hist);
        v.escape();
        assert!(!v.hist_open);
        v.escape();
        assert!(v.pad.expr.is_empty());
        assert!(!v.fx.contains(&Fx::Close));
        v.escape();
        assert!(v.fx.contains(&Fx::Close));
    }
    #[test]
    fn copy_of_nothing_says_so() {
        let mut v = v();
        v.copy();
        assert!(v.fx.is_empty());
        assert!(v.toast.is_some());
    }
    #[test]
    fn copy_sends_the_answer() {
        let mut v = v();
        v.type_text("0.1+0.2");
        v.copy();
        assert_eq!(v.fx, vec![Fx::Copy("0.3".into())]);
    }
    #[test]
    fn history_click_reuses_and_closes() {
        let mut v = v();
        v.type_text("6×7");
        v.enter();
        v.clear();
        v.act(Act::Hist);
        assert!(v.hist_open);
        v.act(Act::HistExpr(0));
        assert_eq!(v.pad.expr, "6×7");
        assert!(!v.hist_open);
        v.clear();
        v.act(Act::HistRes(0));
        assert_eq!(v.pad.expr, "42");
    }
    #[test]
    fn clearing_history_asks_to_save() {
        let mut v = v();
        v.type_text("1+1");
        v.enter();
        v.fx.clear();
        v.act(Act::HistClear);
        assert_eq!(v.pad.hist.len(), 1, "the card asks first");
        assert!(v.confirm.is_some());
        v.act(Act::HistClearYes);
        assert!(v.pad.hist.is_empty());
        assert!(v.fx.contains(&Fx::SaveHistory));
    }
    #[test]
    fn converter_changes_category_and_default_unit() {
        let mut v = v();
        v.act(Act::Page(Page::Convert));
        v.act(Act::Cat(2));
        assert_eq!(v.cat(), Cat::Temp);
        assert_eq!(v.conv.from, 0);
    }
    #[test]
    fn converter_rows_follow_the_input() {
        let mut v = v();
        v.act(Act::Page(Page::Convert));
        v.act(Act::Cat(2));
        v.type_text("100");
        let rows = v.conv_rows();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].1, Ok("212".to_string()));
    }
    #[test]
    fn converter_takes_an_expression() {
        let mut v = v();
        v.act(Act::Page(Page::Convert));
        v.type_text("1.5+1.5");
        assert_eq!(v.conv_value(), Ok(3.0));
    }
    #[test]
    fn converter_reports_below_absolute_zero() {
        let mut v = v();
        v.act(Act::Page(Page::Convert));
        v.act(Act::Cat(2));
        v.type_text("-300");
        assert_eq!(v.conv_rows()[1].1, Err(CalcErr::BelowZero));
    }
    #[test]
    fn row_click_copies_the_value() {
        let mut v = v();
        v.act(Act::Page(Page::Convert));
        v.type_text("2");
        v.act(Act::Row(2));
        assert_eq!(v.fx, vec![Fx::Copy("2000".into())]);
    }
    #[test]
    fn unit_choice_ignores_a_bad_index() {
        let mut v = v();
        v.act(Act::Page(Page::Convert));
        v.act(Act::From(99));
        assert!(v.conv.from < v.cat().units().len());
    }
    #[test]
    fn tab_switches_pages() {
        let mut v = v();
        v.toggle_page();
        assert_eq!(v.page, Page::Convert);
        v.toggle_page();
        assert_eq!(v.page, Page::Calc);
    }
    #[test]
    fn scroll_stays_in_range() {
        let mut v = v();
        for i in 0..5 {
            v.pad.hist.push(crate::hist::Entry { expr: format!("{i}"), result: format!("{i}") });
        }
        v.hist_open = true;
        v.scroll(100);
        assert_eq!(v.hscroll, 4);
        v.scroll(-100);
        assert_eq!(v.hscroll, 0);
    }
    #[test]
    fn keypad_labels_are_unique_and_complete() {
        let mut sends: Vec<&str> = KEYS.iter().flatten().map(|k| k.1).collect();
        assert_eq!(sends.len(), 24);
        sends.sort();
        sends.dedup();
        assert_eq!(sends.len(), 24);
        for d in "0123456789".chars() {
            assert!(sends.contains(&d.to_string().as_str()));
        }
    }
}
