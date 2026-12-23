// Состояние окна калькулятора и его отрисовка. Окно (app.rs) передаёт сюда ввод и забирает эффекты.

use crate::calc::{self, CalcErr};
use crate::font::{self, PX};
use crate::gfx::{BoxStyle, R};
use crate::i18n::tr;
use crate::pad::Pad;
use crate::ui::{Cur, Tone};
use crate::units::{self, Cat, CATS};
use std::time::Instant;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Page {
    Calc,
    Convert,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    Block,
    Bg,
    /// кнопка клавиатуры: что вводит (или команда C, <, =)
    Key(&'static str),
    Page(Page),
    Hist,
    HistClear,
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
}

pub struct Conv {
    pub cat: usize,
    pub from: usize,
    pub pad: Pad,
}

pub struct V {
    pub look: crate::look::Look,
    pub pad: Pad,
    pub page: Page,
    pub hist_open: bool,
    pub hscroll: usize,
    pub conv: Conv,
    pub w: i32,
    pub h: i32,
    pub ptr: Option<(f64, f64)>,
    pub toast: Option<(String, Instant)>,
    pub fx: Vec<Fx>,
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
    pub fn new(look: crate::look::Look, hist: Vec<crate::hist::Entry>) -> V {
        V {
            look,
            pad: Pad::new(hist),
            page: Page::Calc,
            hist_open: false,
            hscroll: 0,
            conv: Conv { cat: 0, from: CATS[0].default_from(), pad: Pad::default() },
            w: 420,
            h: 640,
            ptr: None,
            toast: None,
            fx: vec![],
        }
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
                    self.pad.equals();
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
        if self.hist_open {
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
            Act::HistClear => {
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

fn kbtn(ui: &mut Ui, r: R, label: &str, face: font::Face, tone: Tone, act: Act) {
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
    ui.cv.text_center(ui.f, face, R::new(r.x + d, r.y + d, r.w, r.h), label, fg);
    ui.zone(r, act, Cur::Pointer);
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
    ui.cv.fill(R::new(0, 0, w, 44), t.panel.alpha(0.9));
    ui.cv.fill(R::new(0, 43, w, 1), t.border);
    ui.zone(R::new(0, 0, w, 44), Act::Block, Cur::Default);
    let labels = [(Page::Calc, tr("калькулятор")), (Page::Convert, tr("переводчик"))];
    let mut x = M;
    for (p, l) in labels {
        let bw = ui.w(PX, l) + 28;
        ui.button(R::new(x, 7, bw, 30), l, "", Tone::Plain, v.page == p, true, Act::Page(p));
        x += bw + 6;
    }
    let bs = 30;
    ui.button(R::new(w - bs - 8, 7, bs, bs), "", "close", Tone::Ghost, false, true, Act::Close);
    if v.page == Page::Calc {
        ui.button(R::new(w - bs * 2 - 12, 7, bs, bs), "", "clock", Tone::Ghost, v.hist_open, true, Act::Hist);
    }
}

pub fn draw(ui: &mut Ui, v: &V, w: i32, h: i32) {
    let t = ui.t;
    ui.cv.clear(t.bg.alpha(t.glass.max(0.9)));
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
            ui.cv.pxbox(r, &BoxStyle::new(t.panel.alpha(0.97), t.red).shadow(3));
            ui.cv.fill(R::new(r.x + 12, r.cy() - 3, 6, 6), t.red);
            ui.text_in(PX, R::new(r.x + 26, r.y, r.w - 32, r.h), s, t.text);
            ui.anim = true;
        }
    }
}

fn calc_page(ui: &mut Ui, v: &V, w: i32, h: i32) {
    let t = ui.t;
    let dh = (h / 5).clamp(104, 150);
    let disp = R::new(M, 54, w - 2 * M, dh);
    ui.cv.pxbox(disp, &BoxStyle::new(t.code_bg, t.border));
    ui.zone(disp, Act::Block, Cur::Default);
    let inner = disp.inset(10);
    // строка выражения; после «=» — с равно
    let line = if v.pad.done { format!("{} =", v.pad.expr) } else { v.pad.expr.clone() };
    let line = tail_fit(ui, &line, inner.w);
    ui.cv.text_right(ui.f, PX, R::new(inner.x, inner.y, inner.w, 22), &line, t.text_dim);
    let shown = v.pad.shown();
    let (col, max) = if v.pad.err.is_some() {
        (t.err, 20)
    } else if v.pad.done {
        (t.text_hi, 44)
    } else {
        (t.text, 40)
    };
    let rr = R::new(inner.x + 34, inner.y + 26, inner.w - 34, inner.h - 26);
    ui.note(neri_px::a11y::Role::Heading, &shown, "", rr, false, false, true, 0.0);
    big_right(ui, rr, &shown, max, 16, col);
    ui.button(R::new(disp.x + 6, disp.bottom() - 34, 28, 28), "", "copy", Tone::Ghost, false, true, Act::Copy);
    let area = R::new(M, disp.bottom() + 10, w - 2 * M, (h - M - disp.bottom() - 10).max(60));
    if v.hist_open {
        history(ui, v, area);
        return;
    }
    let gap = 8;
    let (cw, ch) = ((area.w - gap * 3) / 4, (area.h - gap * 5) / 6);
    let face = font::px(if ch >= 48 { 28 } else { 22 });
    for (row, keys) in KEYS.iter().enumerate() {
        for (col, (label, send, tone)) in keys.iter().enumerate() {
            let r = R::new(area.x + col as i32 * (cw + gap), area.y + row as i32 * (ch + gap), cw, ch);
            kbtn(ui, r, label, face, *tone, Act::Key(send));
        }
    }
}

fn history(ui: &mut Ui, v: &V, area: R) {
    let t = ui.t;
    ui.cv.pxbox(area, &BoxStyle::new(t.panel.alpha(0.97), t.border));
    ui.zone(area, Act::Block, Cur::Default);
    ui.text_in(PX, R::new(area.x + 12, area.y + 6, area.w / 2, 30), tr("история"), t.text);
    if !v.pad.hist.is_empty() {
        let bw = ui.w(PX, tr("очистить")) + 28;
        ui.button(R::new(area.right() - bw - 8, area.y + 6, bw, 28), tr("очистить"), "trash", Tone::Danger, false, true, Act::HistClear);
    }
    ui.cv.fill(R::new(area.x + 6, area.y + 40, area.w - 12, 1), t.border);
    if v.pad.hist.is_empty() {
        ui.cv.text_center(ui.f, PX, R::new(area.x, area.y + 40, area.w, area.h - 40), tr("истории пока нет"), t.text_faint);
        return;
    }
    let rowh = 40;
    let list = R::new(area.x + 6, area.y + 46, area.w - 12, area.h - 46 - 26);
    let n = (list.h / rowh).max(1) as usize;
    for (k, e) in v.pad.hist.iter().enumerate().skip(v.hscroll).take(n) {
        let r = R::new(list.x, list.y + (k - v.hscroll) as i32 * rowh, list.w, rowh - 4);
        let split = r.x + r.w * 11 / 20;
        let (le, ri) = (R::new(r.x, r.y, split - r.x, r.h), R::new(split, r.y, r.right() - split, r.h));
        for (zr, act) in [(le, Act::HistExpr(k)), (ri, Act::HistRes(k))] {
            let hov = ui.hover(zr);
            if hov {
                ui.cv.fill(zr, t.selection.alpha(0.6));
            }
            ui.note(neri_px::a11y::Role::Button, &if matches!(act, Act::HistExpr(_)) { e.expr.clone() } else { e.result.clone() }, "", zr, false, false, true, 0.0);
            ui.zone(zr, act, Cur::Pointer);
        }
        ui.text_in(PX, R::new(r.x + 8, r.y, le.w - 12, r.h), &e.expr, t.text_dim);
        ui.cv.text_right(ui.f, PX, R::new(ri.x, r.y, ri.w - 8, r.h), &format!("= {}", e.result), t.text);
        ui.cv.fill(R::new(r.x, r.bottom() + 1, r.w, 1), t.border.alpha(0.5));
    }
    ui.cv.text_in(ui.f, PX, R::new(area.x + 12, area.bottom() - 24, area.w - 24, 22), tr("нажми на строку, чтобы взять её в расчёт"), t.text_faint);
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
        ui.button(*r, &cats[i], "", Tone::Plain, i == v.conv.cat, true, Act::Cat(i));
    }
    let cat = v.cat();
    let us = cat.units();
    // поле ввода
    let box_r = R::new(M, bottom + 12, w - 2 * M, 84);
    ui.cv.pxbox(box_r, &BoxStyle::new(t.code_bg, t.border));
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
        ui.button(*r, &names[i], "", Tone::Ghost, i == v.conv.from, true, Act::From(i));
    }
    // результаты
    let top = bottom + 12;
    ui.text_in(PX, R::new(M, top, w - 2 * M, 20), tr("результат · нажми, чтобы скопировать"), t.text_dim);
    let rows = v.conv_rows();
    let avail = (h - M - top - 26).max(40);
    let rowh = (avail / rows.len().max(1) as i32).clamp(22, 36);
    for (k, (i, res)) in rows.iter().enumerate() {
        let r = R::new(M, top + 26 + k as i32 * rowh, w - 2 * M, rowh - 2);
        let hov = ui.hover(r);
        ui.cv.fill(r, if hov { t.selection.alpha(0.6) } else { t.surface.alpha(if k % 2 == 0 { 0.5 } else { 0.25 }) });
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
        V::new(crate::look::Look::load_mode("calc", None), vec![])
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
