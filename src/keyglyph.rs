// The symbols on the calculator keys: + − × ÷ = √ drawn from the shared shape distances (neri_px::shape), so they have the same weight,
// the same size and the same centre on every key. The font draws them at three different weights and sizes, and its √ is a pixel blob.

use crate::gfx::{C, R};
use neri_px::shape::{sd_capsule, sd_circle};

/// the glyphs the keys carry
pub fn has(label: &str) -> bool {
    matches!(label, "+" | "−" | "×" | "÷" | "=" | "√" | "^")
}

/// one part of a glyph, in a box of 1.0: a round-ended stroke or a dot
enum Part {
    Line((f32, f32), (f32, f32)),
    Dot((f32, f32)),
}

fn parts(label: &str) -> Vec<Part> {
    use Part::*;
    match label {
        "+" => vec![Line((0.0, 0.5), (1.0, 0.5)), Line((0.5, 0.0), (0.5, 1.0))],
        "−" => vec![Line((0.0, 0.5), (1.0, 0.5))],
        "×" => vec![Line((0.06, 0.06), (0.94, 0.94)), Line((0.94, 0.06), (0.06, 0.94))],
        "÷" => vec![Line((0.0, 0.5), (1.0, 0.5)), Dot((0.5, 0.12)), Dot((0.5, 0.88))],
        "^" => vec![Line((0.0, 1.0), (0.5, 0.0)), Line((0.5, 0.0), (1.0, 1.0))],
        "=" => vec![Line((0.0, 0.3), (1.0, 0.3)), Line((0.0, 0.7), (1.0, 0.7))],
        // the radical: a short tick, the down stroke, the long up stroke and the bar over the radicand
        "√" => vec![Line((0.0, 0.58), (0.2, 0.48)), Line((0.2, 0.48), (0.4, 1.0)), Line((0.4, 1.0), (0.66, 0.0)), Line((0.66, 0.0), (1.0, 0.0))],
        _ => vec![],
    }
}

/// the stroke and the ink box of a glyph in a `size` px box, all whole even pixels: a horizontal bar then covers whole rows and keeps both
/// edges sharp. The stroke is 2 px up to 24 px, then 4
fn metrics(label: &str, size: i32) -> (f32, f32, f32) {
    let even = |v: f32| ((v / 2.0).round() * 2.0).max(2.0);
    let stroke = if size > 24 { 4.0 } else { 2.0 };
    let s = size as f32;
    let (w, h) = match label {
        "√" => (0.9 * s, 0.9 * s),
        "×" => (0.7 * s, 0.7 * s),
        "^" => (0.7 * s, 0.4 * s),
        _ => (0.8 * s, 0.8 * s),
    };
    (stroke, even(w), even(h))
}

/// paints the glyph of `label` centred in `cell`, `size` px big (the ink box, strokes included)
pub fn paint(cv: &mut crate::gfx::Canvas, label: &str, cell: R, size: i32, c: C) {
    let ps = parts(label);
    if ps.is_empty() {
        return;
    }
    let (stroke, w, h) = metrics(label, size);
    let r = stroke / 2.0;
    // the lines run between the stroke centres: the box shrinks by one stroke so the ink (centres plus a stroke) is w x h
    let (bw, bh) = ((w - stroke).max(1.0), (h - stroke).max(1.0));
    // whole pixels for the box origin, so that a bar's edges fall on pixel edges (the leftover half pixel goes right and down, like vicon::centre)
    let ox = cell.x + (cell.w - w as i32).div_euclid(2);
    let oy = cell.y + (cell.h - h as i32).div_euclid(2);
    let (x0, y0) = (r, r);
    let area = R::new(ox, oy, w as i32, h as i32);
    let at = move |p: (f32, f32)| (x0 + p.0 * bw, y0 + p.1 * bh);
    let ps: Vec<Part> = ps;
    cv.shape(area, c, move |x, y| {
        let mut d = f32::MAX;
        for p in &ps {
            d = d.min(match *p {
                Part::Line(a, b) => sd_capsule((x, y), at(a), at(b), r),
                Part::Dot(a) => sd_circle((x, y), at(a), r * 1.15),
            });
        }
        d
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// the ink box of a glyph painted at `size` in a `cell`-sized canvas: (x0, y0, x1, y1), pixels with at least a quarter coverage
    fn ink(label: &str, size: i32, cell: i32) -> Option<(i32, i32, i32, i32)> {
        let mut buf = vec![0u32; (cell * cell) as usize];
        let mut cv = crate::gfx::Canvas::new(&mut buf, cell, cell);
        paint(&mut cv, label, R::new(0, 0, cell, cell), size, C(0xffff_ffff));
        let (mut x0, mut y0, mut x1, mut y1) = (cell, cell, -1, -1);
        for y in 0..cell {
            for x in 0..cell {
                if (buf[(y * cell + x) as usize] >> 24) >= 64 {
                    (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1));
                }
            }
        }
        (x1 > 0).then_some((x0, y0, x1, y1))
    }

    #[test]
    fn every_key_glyph_is_centred_in_its_cell_at_every_size() {
        for label in ["+", "−", "×", "÷", "=", "√", "^"] {
            for size in (12..=30).step_by(2) {
                for cell in [size + 4, size + 5, 40, 41] {
                    let (x0, y0, x1, y1) = ink(label, size, cell).unwrap_or_else(|| panic!("{label} at {size} left no ink"));
                    // twice the offset of the ink centre from the cell centre, in px: at most one (half a pixel)
                    assert!((x0 + x1 - cell).abs() <= 1, "{label} size {size} cell {cell}: columns {x0}..{x1}");
                    assert!((y0 + y1 - cell).abs() <= 1, "{label} size {size} cell {cell}: rows {y0}..{y1}");
                }
            }
        }
    }

    #[test]
    fn the_symmetric_glyphs_are_mirror_images() {
        for label in ["+", "−", "×", "÷", "=", "^"] {
            let cell = 40;
            let mut buf = vec![0u32; (cell * cell) as usize];
            let mut cv = crate::gfx::Canvas::new(&mut buf, cell, cell);
            paint(&mut cv, label, R::new(0, 0, cell, cell), 20, C(0xffff_ffff));
            let a = |x: i32, y: i32| (buf[(y * cell + x) as usize] >> 24) as i32;
            let (x0, _, x1, _) = ink(label, 20, cell).unwrap();
            for y in 0..cell {
                for x in x0..x1 {
                    let m = x0 + x1 - 1 - x;
                    assert!((a(x, y) - a(m, y)).abs() <= 24, "{label} row {y}: x {x} vs {m}");
                }
            }
        }
    }

    #[test]
    fn the_signs_weigh_the_same_and_are_the_same_size() {
        // the plus, the minus and the times sign span the same width; the bars are two whole rows thick at 20 px
        let w = |l| ink(l, 20, 40).map(|(x0, _, x1, _)| x1 - x0).unwrap();
        assert_eq!(w("+"), w("−"));
        assert!((w("×") - w("+")).abs() <= 3);
        let (_, y0, _, y1) = ink("−", 20, 40).unwrap();
        assert_eq!(y1 - y0, 2);
    }
}
