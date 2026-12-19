//! Binary Euclidean distance transform: nearest seeds along columns, then a lower envelope
//! of squared-distance parabolas along rows (Felzenszwalb and Huttenlocher, 2012).

use photocraft_raster::{Cancelled, Interrupt};

const NO_SEED: u32 = u32::MAX;
// Keep the public API's finite result for a mask with no selected pixel.
pub(super) const EMPTY_DISTANCE: f32 = 1e10;
const BAND_ROWS: usize = 32;

/// Exact distances within `reach` (at most six pixels), EMPTY_DISTANCE beyond it.
/// Two contiguous vertical sweeps and a short horizontal stencil avoid envelopes,
/// transposes and task-local buffers. One byte per pixel stores capped vertical distances.
#[cfg(test)]
pub(super) fn edt_bounded(seeds: &[bool], w: usize, h: usize, reach: f32) -> Vec<f32> {
    edt_bounded_with_interrupt(seeds, w, h, reach, &Interrupt::NONE).unwrap_or_default()
}

/// Interruptible bounded distance transform. Native row processing stays parallel; cancellation
/// discards the partial buffer instead of exposing incomplete distances.
pub(super) fn edt_bounded_with_interrupt(
    seeds: &[bool],
    w: usize,
    h: usize,
    reach: f32,
    interrupt: &Interrupt,
) -> Result<Vec<f32>, Cancelled> {
    interrupt.check()?;
    if w == 0 || h == 0 || w.checked_mul(h) != Some(seeds.len()) || !(0.0..=6.0).contains(&reach) {
        return Ok(Vec::new());
    }
    let mut any = false;
    let mut all = true;
    for chunk in seeds.chunks(16_384) {
        interrupt.check()?;
        any |= chunk.iter().any(|seed| *seed);
        all &= chunk.iter().all(|seed| *seed);
    }
    if !any { return Ok(vec![EMPTY_DISTANCE; seeds.len()]); }
    if all { return Ok(vec![0.0; seeds.len()]); }
    let radius = reach.ceil() as usize;
    let cap = radius as u8 + 1;
    let mut vertical = Vec::with_capacity(seeds.len());
    for chunk in seeds.chunks(16_384) {
        interrupt.check()?;
        vertical.extend(chunk.iter().map(|seed| if *seed { 0 } else { cap }));
    }
    for y in 1..h {
        interrupt.check()?;
        let (before, after) = vertical.split_at_mut(y * w);
        if let (Some(prev), Some(row)) = (before.get((y - 1) * w..), after.get_mut(..w)) {
            for (x, (d, p)) in row.iter_mut().zip(prev).enumerate() {
                if x & 4095 == 0 { interrupt.check()?; }
                *d = (*d).min(p.saturating_add(1));
            }
        }
    }
    for y in (1..h).rev() {
        interrupt.check()?;
        let (before, after) = vertical.split_at_mut(y * w);
        if let (Some(row), Some(next)) = (before.get_mut((y - 1) * w..), after.get(..w)) {
            for (x, (d, n)) in row.iter_mut().zip(next).enumerate() {
                if x & 4095 == 0 { interrupt.check()?; }
                *d = (*d).min(n.saturating_add(1));
            }
        }
    }
    let mut out = vec![EMPTY_DISTANCE; seeds.len()];
    for_chunks(&mut out, w, |y, dst| {
        if interrupt.cancelled() { return; }
        let Some(row) = vertical.get(y * w..(y + 1) * w) else { return };
        let mut has_seed = false;
        for (x, value) in row.iter().enumerate() {
            if x & 4095 == 0 && interrupt.cancelled() { return; }
            if *value != cap { has_seed = true; break; }
        }
        if !has_seed { return; }
        for (x, d) in dst.iter_mut().enumerate() {
            if x & 4095 == 0 && interrupt.cancelled() { return; }
            if row.get(x) == Some(&0) {
                *d = 0.0;
                continue;
            }
            let left = x.saturating_sub(radius);
            let right = x.saturating_add(radius).saturating_add(1).min(w);
            let Some(span) = row.get(left..right) else { continue };
            let mut best = (radius + 1).pow(2);
            for (i, &dy) in span.iter().enumerate() {
                best = best.min((left + i).abs_diff(x).pow(2) + usize::from(dy).pow(2));
                if best == 1 { break; }
            }
            let distance = (best as f64).sqrt() as f32;
            if distance <= reach { *d = distance; }
        }
    });
    interrupt.check()?;
    interrupt.progress(1.0);
    Ok(out)
}

/// Euclidean distance to the nearest `true` pixel, in row-major order.
///
/// Empty or inconsistent dimensions return an empty buffer. A mask with no seeds returns
/// `1e10` at every pixel, as before. Native passes run in parallel; wasm uses the same scalar
/// kernel. Working storage is one u32 per pixel in addition to the returned f32 buffer, plus
/// a 32-row band and a row envelope per task.
pub fn edt(inside: &[bool], w: usize, h: usize) -> Vec<f32> {
    edt_with_interrupt(inside, w, h, &Interrupt::NONE).unwrap_or_default()
}

/// Interruptible Euclidean distance transform. Native row/column work remains parallel, while
/// workers check cancellation during long scans and envelope passes.
pub fn edt_with_interrupt(inside: &[bool], w: usize, h: usize, interrupt: &Interrupt) -> Result<Vec<f32>, Cancelled> {
    interrupt.check()?;
    let Some(n) = w.checked_mul(h) else { return Ok(Vec::new()) };
    if n == 0 || n > isize::MAX as usize / std::mem::size_of::<u32>() || n != inside.len() || u32::try_from(w).is_err() || u32::try_from(h).is_err() {
        return Ok(Vec::new());
    }
    let mut any = false;
    let mut all = true;
    for chunk in inside.chunks(16_384) {
        interrupt.check()?;
        any |= chunk.iter().any(|seed| *seed);
        all &= chunk.iter().all(|seed| *seed);
    }
    if !any { return Ok(vec![EMPTY_DISTANCE; n]); }
    if all { return Ok(vec![0.0; n]); }
    let Some(band_len) = w.checked_mul(BAND_ROWS) else { return Ok(Vec::new()) };
    let mut vertical = vec![NO_SEED; n];
    for_chunks(&mut vertical, h, |x, column| {
        if interrupt.cancelled() { return; }
        let mut nearest = None;
        for (y, d) in column.iter_mut().enumerate() {
            if y & 4095 == 0 && interrupt.cancelled() { return; }
            if inside.get(y * w + x).copied().unwrap_or(false) { nearest = Some(y); }
            if let Some(seed) = nearest { *d = (y - seed) as u32; }
        }
        nearest = None;
        for (y, d) in column.iter_mut().enumerate().rev() {
            if y & 4095 == 0 && interrupt.cancelled() { return; }
            if *d == 0 { nearest = Some(y); }
            if let Some(seed) = nearest { *d = (*d).min((seed - y) as u32); }
        }
    });
    interrupt.check()?;
    interrupt.progress(0.35);
    let mut out = vec![0.0; n];
    for_chunks(&mut out, band_len, |band, dst| {
        if interrupt.cancelled() { return; }
        let y0 = band * BAND_ROWS;
        let rows = dst.len() / w;
        let mut costs = vec![NO_SEED; dst.len()];
        for (x, column) in vertical.chunks_exact(h).enumerate() {
            if x & 63 == 0 && interrupt.cancelled() { return; }
            if let Some(span) = column.get(y0..y0 + rows) {
                for (y, d) in span.iter().enumerate() {
                    if let Some(cost) = costs.get_mut(y * w + x) { *cost = *d; }
                }
            }
        }
        let mut sites = vec![0usize; w];
        let mut starts = vec![0.0f64; w];
        for (row, result) in costs.chunks_exact(w).zip(dst.chunks_exact_mut(w)) {
            if interrupt.cancelled() { return; }
            if row_distance(row, result, &mut sites, &mut starts, interrupt).is_err() { return; }
        }
    });
    interrupt.check()?;
    interrupt.progress(1.0);
    Ok(out)
}

fn for_chunks<T: Send + Sync>(buf: &mut [T], stride: usize, f: impl Fn(usize, &mut [T]) + Sync + Send) {
    // Avoid starting Rayon tasks for the tiny masks used by tools and thumbnails.
    if buf.len() < 65_536 {
        for (i, chunk) in buf.chunks_mut(stride).enumerate() {
            f(i, chunk);
        }
    } else {
        crate::photo_util::par_rows(buf, stride, 1, f);
    }
}

/// Lower envelope of parabolas with integer vertical distances. Work is O(row length): each
/// site enters and leaves the envelope at most once. Empty columns never become candidates.
fn row_distance(
    costs: &[u32],
    out: &mut [f32],
    sites: &mut [usize],
    starts: &mut [f64],
    interrupt: &Interrupt,
) -> Result<(), Cancelled> {
    let mut count = 0usize;
    for (q, &distance) in costs.iter().enumerate() {
        if q & 4095 == 0 { interrupt.check()?; }
        if distance == NO_SEED { continue; }
        let fq = f64::from(distance).powi(2);
        let mut start = f64::NEG_INFINITY;
        while count > 0 {
            if count & 4095 == 0 { interrupt.check()?; }
            let Some(&p) = sites.get(count - 1) else { return Ok(()) };
            let Some(&dp) = costs.get(p) else { return Ok(()) };
            // (q² - p²)/(2(q-p)) = (q+p)/2. This avoids subtracting large rounded
            // coordinate squares. f64 boundaries retain the half-pixel precision on PSBs.
            start = (fq - f64::from(dp).powi(2)) / (2.0 * (q - p) as f64) + (q as f64 + p as f64) * 0.5;
            if starts.get(count - 1).is_some_and(|s| start > *s) {
                break;
            }
            count -= 1;
        }
        if count == 0 {
            start = f64::NEG_INFINITY;
        }
        if let (Some(site), Some(boundary)) = (sites.get_mut(count), starts.get_mut(count)) {
            *site = q;
            *boundary = start;
        }
        count += 1;
    }
    if count == 0 {
        out.fill(EMPTY_DISTANCE);
        return Ok(());
    }
    let mut k = 0usize;
    for (x, d) in out.iter_mut().enumerate() {
        if x & 4095 == 0 { interrupt.check()?; }
        while k + 1 < count && starts.get(k + 1).is_some_and(|s| *s < x as f64) {
            k += 1;
        }
        if let Some(&site) = sites.get(k)
            && let Some(&vertical) = costs.get(site)
        {
            let dx = x as f64 - site as f64;
            *d = (dx * dx + f64::from(vertical).powi(2)).sqrt() as f32;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod interrupt_tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};

    #[test]
    fn transform_stops_after_a_progress_callback_requests_cancellation() {
        let cancelled = AtomicBool::new(false);
        let cancel = || cancelled.load(Ordering::Relaxed);
        let progress = |fraction: f32| {
            if fraction >= 0.35 {
                cancelled.store(true, Ordering::Relaxed);
            }
        };
        let interrupt = Interrupt::new(&cancel, &progress);
        let (w, h) = (257, 193);
        let mask: Vec<bool> = (0..w * h).map(|i| i % 17 == 0).collect();
        assert!(matches!(edt_with_interrupt(&mask, w, h, &interrupt), Err(Cancelled)));
    }

    #[test]
    fn already_cancelled_bounded_transform_returns_cancelled() {
        let cancel = || true;
        let interrupt = Interrupt::cancel_only(&cancel);
        assert!(matches!(edt_bounded_with_interrupt(&[true; 64], 8, 8, 3.0, &interrupt), Err(Cancelled)));
    }
}
