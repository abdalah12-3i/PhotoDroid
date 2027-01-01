//! Radius-limited selection morphology. Only the nonzero bounds plus a halo need distances;
//! the flat public API still requires a canvas-sized output. Canvas edges are not implicit
//! seeds: the engine supplies padding when Apply effect at canvas bounds is requested.

use photocraft_raster::{Cancelled, Interrupt};

use super::distance::{EMPTY_DISTANCE, edt_with_interrupt, edt_bounded_with_interrupt};

#[derive(Clone, Copy)]
pub(super) enum Kind {
    Expand,
    Contract,
    Border,
}

#[derive(Debug, PartialEq)]
struct Window {
    x0: usize,
    x1: usize,
    y0: usize,
    y1: usize,
}

#[cfg(test)]
fn window(m: &[f32], w: usize, h: usize, r: f32) -> Option<Window> {
    window_with_interrupt(m, w, h, r, &Interrupt::NONE).ok().flatten()
}

fn window_with_interrupt(
    m: &[f32],
    w: usize,
    h: usize,
    r: f32,
    interrupt: &Interrupt,
) -> Result<Option<Window>, Cancelled> {
    let mut b = Window { x0: w, x1: 0, y0: h, y1: 0 };
    for (y, row) in m.chunks_exact(w).enumerate() {
        interrupt.check()?;
        if let Some(x) = row.iter().position(|v| *v != 0.0) {
            b.x0 = b.x0.min(x);
            b.y0 = b.y0.min(y);
            b.y1 = y + 1;
            b.x1 = b.x1.max(row.iter().rposition(|v| *v != 0.0).unwrap_or(x) + 1);
        }
    }
    if b.x1 == 0 {
        return Ok((r >= EMPTY_DISTANCE).then_some(Window { x0: 0, x1: w, y0: 0, y1: h }));
    }
    let halo = (r.ceil() as usize).saturating_add(1);
    Ok(Some(Window {
        x0: b.x0.saturating_sub(halo),
        x1: b.x1.saturating_add(halo).min(w),
        y0: b.y0.saturating_sub(halo),
        y1: b.y1.saturating_add(halo).min(h),
    }))
}

#[cfg(test)]
pub(super) fn modify(m: &[f32], w: usize, h: usize, r: f32, kind: Kind) -> Vec<f32> {
    modify_with_interrupt(m, w, h, r, kind, &Interrupt::NONE).unwrap_or_default()
}

pub(super) fn modify_with_interrupt(
    m: &[f32],
    w: usize,
    h: usize,
    r: f32,
    kind: Kind,
    interrupt: &Interrupt,
) -> Result<Vec<f32>, Cancelled> {
    interrupt.check()?;
    if w == 0 || h == 0 || w.checked_mul(h) != Some(m.len()) || m.len() > isize::MAX as usize / 4 || !r.is_finite() || r < 0.0 {
        return Ok(Vec::new());
    }
    let mut out = vec![0.0; m.len()];
    if matches!(kind, Kind::Border) && r == 0.0 {
        return Ok(out);
    }
    let Some(b) = window_with_interrupt(m, w, h, r, interrupt)? else { return Ok(out) };
    let (cw, ch) = (b.x1 - b.x0, b.y1 - b.y0);
    let mut seeds = Vec::with_capacity(cw * ch);
    for row in m.chunks_exact(w).skip(b.y0).take(ch) {
        interrupt.check()?;
        if let Some(span) = row.get(b.x0..b.x1) {
            seeds.extend(span.iter().map(|v| match kind {
                Kind::Contract => 1.0 - v >= 0.5,
                _ => *v >= 0.5,
            }));
        }
    }
    if matches!(kind, Kind::Border) && r < EMPTY_DISTANCE {
        let Some(&first) = seeds.first() else { return Ok(out) };
        let mut uniform = true;
        for (index, seed) in seeds.iter().enumerate() {
            if index & 16_383 == 0 { interrupt.check()?; }
            if *seed != first { uniform = false; break; }
        }
        if uniform { return Ok(out); }
    }
    let passes = if matches!(kind, Kind::Border) { 2 } else { 1 };
    interrupt.progress(0.15);
    for pass in 0..passes {
        interrupt.check()?;
        let pass_start = 0.15 + 0.80 * pass as f32 / passes as f32;
        let pass_span = 0.80 / passes as f32;
        let cancelled = || interrupt.cancelled();
        let distance_progress = |fraction: f32| interrupt.progress(pass_start + pass_span * 0.65 * fraction);
        let distance_interrupt = Interrupt::new(&cancelled, &distance_progress);
        let d = if r <= 5.0 {
            edt_bounded_with_interrupt(&seeds, cw, ch, r + 1.0, &distance_interrupt)?
        } else {
            edt_with_interrupt(&seeds, cw, ch, &distance_interrupt)?
        };
        for (row_index, (src, dst)) in m.chunks_exact(w).zip(out.chunks_exact_mut(w)).skip(b.y0).take(ch).enumerate() {
            interrupt.check()?;
            let (Some(src), Some(dst), Some(dist)) = (src.get(b.x0..b.x1), dst.get_mut(b.x0..b.x1), d.get(row_index * cw..(row_index + 1) * cw)) else { continue };
            for (index, ((v, output), distance)) in src.iter().zip(dst).zip(dist).enumerate() {
                if index & 4095 == 0 { interrupt.check()?; }
                *output = match kind {
                    Kind::Expand => v.max((r + 1.0 - distance).clamp(0.0, 1.0)),
                    Kind::Contract => 1.0 - (1.0 - v).max((r + 1.0 - distance).clamp(0.0, 1.0)),
                    Kind::Border if (*v >= 0.5) == (pass == 1) => (1.0 - (distance - 1.0) / r).clamp(0.0, 1.0),
                    Kind::Border => *output,
                };
            }
            let row_progress = (row_index + 1) as f32 / ch.max(1) as f32;
            interrupt.progress(pass_start + pass_span * (0.65 + 0.35 * row_progress));
        }
        if pass + 1 < passes {
            for (index, seed) in seeds.iter_mut().enumerate() {
                if index & 16_383 == 0 { interrupt.check()?; }
                *seed = !*seed;
            }
        }
    }
    interrupt.check()?;
    interrupt.progress(1.0);
    Ok(out)
}

#[cfg(test)]
mod tests;
