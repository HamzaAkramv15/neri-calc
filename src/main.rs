// neri-calc — простой калькулятор шелла neri: большие кнопки, ввод с клавиатуры, история, переводчик
// единиц (длина, масса, температура, данные, время). Без сети и без валют.
//
//   neri-calc
//   neri-calc shot [-o ПАПКА] [--lang en] [--theme light]    снимки окна в PNG без Wayland

mod app;
mod calc;
#[cfg(test)]
mod mathtests;
mod hist;
mod keyglyph;
mod i18n;
mod pad;
mod setup;
mod state;
mod units;
mod view;

pub use neri_px::{font, gfx, icons, look, paths, theme, ui};

use std::path::PathBuf;

fn main() {
    neri_px::paths::migrate_legacy();
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(c) = neri_px::install::dispatch(&setup::SPEC, &args) {
        std::process::exit(c);
    }
    match args.first().map(|s| s.as_str()) {
        Some("--version") => {
            println!("neri-calc {}", env!("CARGO_PKG_VERSION"));
            return;
        }
        Some("-h") | Some("--help") => {
            println!("neri-calc | install | uninstall | deps | shot [-o DIR] [--lang en] [--theme light]");
            return;
        }
        Some("shot") => std::process::exit(shot(&args[1..])),
        _ => {}
    }
    neri_px::shed_code_later(15);
    let look = look::Look::load("calc");
    neri_px::motion::set_enabled(look.motion.enabled);
    i18n::set(&look.lang);
    app::run(view::V::new(look, hist::load(), state::load()));
}

/// offscreen-снимки: калькулятор, ответ, ошибка, история, переводчик
fn shot(args: &[String]) -> i32 {
    let mut out = PathBuf::from("shots");
    let mut lang = String::new();
    let mut mode: Option<bool> = None;
    let mut scale = 1.0f32;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "-o" => out = it.next().map(PathBuf::from).unwrap_or(out),
            "--lang" => lang = it.next().cloned().unwrap_or_default(),
            "--theme" => mode = it.next().map(|m| m == "light"),
            "--scale" => scale = it.next().and_then(|v| v.parse().ok()).unwrap_or(1.0),
            _ => {}
        }
    }
    let mut look = look::Look::load_mode("calc", mode);
    look.animations = false;
    look.motion = neri_px::motion::Motion::off();
    neri_px::motion::set_enabled(false);
    if !lang.is_empty() {
        look.lang = lang.clone();
    }
    i18n::set(&look.lang);
    let audit = !matches!(neri_px::i18n::normalize(&lang), "ru" | "");
    i18n::audit(audit);
    neri_px::gfx::watch_text(args.iter().any(|a| a == "--fit"));
    let _ = std::fs::create_dir_all(&out);
    let mut fonts = font::Fonts::with(look.font("calc"));
    let mut ic = icons::Icons::new("");
    let mut bad = 0;
    let rows = [("2+2", "4"), ("0.1+0.2", "0.3"), ("200+10%", "220"), ("√(9+16)", "5"), ("12×(3+4)", "84"), ("100÷8", "12.5"), ("1÷3", "0.333333333333")];
    for target in ["calc", "typing", "answer", "error", "history", "empty-history", "convert", "convert-temp", "convert-data", "m-trig", "m-log", "m-num", "m-prog", "m-answer", "m-frac", "m-sci", "m-error", "m-vars", "m-history", "clear-confirm"] {
        let mut hist = vec![];
        for (e, r) in rows.iter() {
            hist.insert(0, hist::Entry { expr: e.to_string(), result: r.to_string() });
        }
        let math = target.starts_with("m-");
        let st = state::Settings { math, kpage: match target { "m-log" => 1, "m-num" => 2, "m-prog" => 3, _ => 0 }, ..state::Settings::default() };
        let mut v = view::V::new(look.clone(), if target == "empty-history" { vec![] } else { hist }, st);
        v.w = if math { 560 } else { 300 };
        v.h = if math { 520 } else { 440 };
        match target {
            "typing" => v.pad.input("12×(3.5+4)"),
            "answer" => {
                v.pad.input("0.1+0.2");
                v.pad.equals();
            }
            "error" => {
                v.pad.input("5÷0");
                v.pad.equals();
            }
            "history" | "empty-history" | "m-history" => v.hist_open = true,
            "clear-confirm" => {
                v.hist_open = true;
                v.act(view::Act::HistClear);
            }
            "convert" => {
                v.act(view::Act::Page(view::Page::Convert));
                v.conv.pad.input("2.5");
            }
            "convert-temp" => {
                v.act(view::Act::Page(view::Page::Convert));
                v.act(view::Act::Cat(2));
                v.conv.pad.input("37");
            }
            "convert-data" => {
                v.act(view::Act::Page(view::Page::Convert));
                v.act(view::Act::Cat(3));
                v.conv.pad.input("1.5");
            }
            "m-trig" => v.pad.input("sin(30)+log(1000)"),
            "m-log" => v.pad.input("logb(8,2)*2"),
            "m-num" => {
                v.pad.input("5!+nCr(5,2)");
                v.pad.equals();
                v.pad.press("M+");
            }
            "m-prog" => v.pad.input("0xFF and 0x3C"),
            "m-answer" => {
                v.pad.input("2sin(45)^2+ln(e)");
                v.pad.equals();
            }
            "m-frac" => {
                v.fmt.mode = calc::FmtMode::Frac;
                v.act(view::Act::Digits(0));
                v.pad.input("3/4+1/8");
            }
            "m-sci" => {
                v.fmt.mode = calc::FmtMode::Sci;
                v.act(view::Act::Digits(0));
                v.pad.input("6.022e23*2");
                v.pad.equals();
            }
            "m-error" => {
                v.pad.input("log(0)");
                v.pad.equals();
            }
            "m-vars" => {
                for l in ["x=5", "f(x)=x^2+1"] {
                    v.pad.input(l.split('=').next().unwrap_or(""));
                    v.pad.ctx.run(l).ok();
                    v.pad.clear();
                }
                v.pad.input("f(x)*2");
                v.pad.equals();
            }
            _ => {}
        }
        v.ptr = None;
        let (w, h) = (v.w, v.h);
        let (pw, ph) = neri_px::gfx::phys(w, h, scale as f64);
        let mut buf = vec![0u32; (pw * ph) as usize];
        {
            let mut ui = view::Ui { cv: gfx::Canvas::scaled(&mut buf, w, h, scale), f: &mut fonts, ic: &mut ic, t: look.theme, zones: vec![], ptr: v.ptr, down: false, anim: false, blink: true, tr: i18n::tr };
            view::draw(&mut ui, &v, w, h);
        }
        let mut rgba = Vec::with_capacity(buf.len() * 4);
        for p in &buf {
            rgba.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, *p as u8, 255]);
        }
        let path = out.join(format!("{target}.png"));
        let _ = image::save_buffer(&path, &rgba, pw as u32, ph as u32, image::ColorType::Rgba8);
        println!("{}", path.display());
        for p in neri_px::gfx::fit_report() {
            println!("  layout [{target}]: {p}");
            bad = 1;
        }
        if audit {
            for m in i18n::take_missed() {
                println!("  untranslated [{target}]: {m}");
                bad = 1;
            }
        }
    }
    bad
}
