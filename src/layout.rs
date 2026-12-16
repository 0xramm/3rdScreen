//! Pure layout math: templates, fitting into the output, snapping. No UI, no Win32.
use crate::MonInfo;

/// (x, y, w, h) in output pixels.
pub type Rect = (f32, f32, f32, f32);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Template {
    /// Same arrangement as Windows Settings > Display.
    Windows,
    SideBySide,
    Stacked,
    /// Primary display big on the left, the rest stacked on the right.
    PrimaryLarge,
    Grid,
}

pub const TEMPLATES: [Template; 5] =
    [Template::Windows, Template::SideBySide, Template::Stacked, Template::PrimaryLarge, Template::Grid];

impl Template {
    pub fn index(self) -> i32 {
        TEMPLATES.iter().position(|t| *t == self).unwrap() as i32
    }
}

fn is_primary(m: &MonInfo) -> bool {
    m.left == 0 && m.top == 0
}

/// Every display at its own current resolution (unscaled), arranged by the template.
/// The result still has to go through `fit_rects` to land in the output.
pub fn arrange(t: Template, mons: &[MonInfo]) -> Vec<Rect> {
    let size = |m: &MonInfo| (m.width as f32, m.height as f32);
    let max_w = mons.iter().map(|m| m.width as f32).fold(0.0, f32::max);
    let max_h = mons.iter().map(|m| m.height as f32).fold(0.0, f32::max);
    match t {
        Template::Windows => {
            let mut rects: Vec<Rect> = Vec::new();
            for (i, m) in mons.iter().enumerate() {
                // the same display twice: put the copy to the right of everything
                let x = if mons[..i].contains(m) {
                    rects.iter().map(|r| r.0 + r.2).fold(f32::MIN, f32::max)
                } else {
                    m.left as f32
                };
                rects.push((x, m.top as f32, m.width as f32, m.height as f32));
            }
            rects
        }
        Template::SideBySide => {
            let mut x = 0.0;
            mons.iter()
                .map(|m| {
                    let (w, h) = size(m);
                    let r = (x, (max_h - h) / 2.0, w, h);
                    x += w;
                    r
                })
                .collect()
        }
        Template::Stacked => {
            let mut y = 0.0;
            mons.iter()
                .map(|m| {
                    let (w, h) = size(m);
                    let r = ((max_w - w) / 2.0, y, w, h);
                    y += h;
                    r
                })
                .collect()
        }
        Template::PrimaryLarge => {
            let p = mons.iter().position(is_primary).unwrap_or(0);
            let (pw, ph) = match mons.get(p) {
                Some(m) => size(m),
                None => return Vec::new(),
            };
            let rest_h: f32 = mons.iter().enumerate().filter(|(i, _)| *i != p).map(|(_, m)| m.height as f32).sum();
            let f = if rest_h > 0.0 { ph / rest_h } else { 1.0 };
            let col_w = mons.iter().enumerate().filter(|(i, _)| *i != p).map(|(_, m)| m.width as f32 * f).fold(0.0, f32::max);
            let mut y = 0.0;
            mons.iter()
                .enumerate()
                .map(|(i, m)| {
                    if i == p {
                        return (0.0, 0.0, pw, ph);
                    }
                    let (w, h) = (m.width as f32 * f, m.height as f32 * f);
                    let r = (pw + (col_w - w) / 2.0, y, w, h);
                    y += h;
                    r
                })
                .collect()
        }
        Template::Grid => {
            let cols = (mons.len() as f32).sqrt().ceil().max(1.0) as usize;
            mons.iter()
                .enumerate()
                .map(|(i, m)| {
                    let (w, h) = size(m);
                    let (c, r) = ((i % cols) as f32, (i / cols) as f32);
                    (c * max_w + (max_w - w) / 2.0, r * max_h + (max_h - h) / 2.0, w, h)
                })
                .collect()
        }
    }
}

/// Bounding box (x, y, w, h) of the rects.
pub fn bbox(rects: &[Rect]) -> Rect {
    let x0 = rects.iter().map(|r| r.0).fold(f32::MAX, f32::min);
    let y0 = rects.iter().map(|r| r.1).fold(f32::MAX, f32::min);
    let x1 = rects.iter().map(|r| r.0 + r.2).fold(f32::MIN, f32::max);
    let y1 = rects.iter().map(|r| r.1 + r.3).fold(f32::MIN, f32::max);
    (x0, y0, x1 - x0, y1 - y0)
}

/// Scale the whole arrangement uniformly (aspect ratio kept, never stretched) so it
/// fits inside w×h, centered. Edges land on whole pixels with no gaps between
/// neighbors, so the renderer can place every source pixel-exact.
pub fn fit_rects(rects: &[Rect], w: f32, h: f32) -> Vec<Rect> {
    if rects.is_empty() {
        return Vec::new();
    }
    let (bx, by, bw, bh) = bbox(rects);
    let f = (w / bw).min(h / bh);
    let (ox, oy) = ((w - bw * f) / 2.0, (h - bh * f) / 2.0);
    rects
        .iter()
        .map(|&(x, y, rw, rh)| {
            let l = (ox + (x - bx) * f).round();
            let t = (oy + (y - by) * f).round();
            let r = (ox + (x - bx + rw) * f).round();
            let b = (oy + (y - by + rh) * f).round();
            (l, t, r - l, b - t)
        })
        .collect()
}

/// The candidate closest to `v` within `tol`, else `v`.
fn snap1(v: f32, candidates: impl Iterator<Item = f32>, tol: f32) -> f32 {
    candidates
        .map(|c| (c, (c - v).abs()))
        .filter(|(_, d)| *d <= tol)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map_or(v, |(c, _)| c)
}

/// Snap a moved rect's edges to the output edges and to other rects' edges.
pub fn snap_move(r: Rect, others: &[Rect], out: (f32, f32), tol: f32) -> (f32, f32) {
    let (x, y, w, h) = r;
    let xs = [0.0, out.0 - w].into_iter().chain(others.iter().flat_map(|o| [o.0, o.0 + o.2, o.0 - w, o.0 + o.2 - w]));
    let ys = [0.0, out.1 - h].into_iter().chain(others.iter().flat_map(|o| [o.1, o.1 + o.3, o.1 - h, o.1 + o.3 - h]));
    (snap1(x, xs, tol), snap1(y, ys, tol))
}

/// Snap a resized rect's right/bottom edges; returns the new (w, h).
pub fn snap_resize(r: Rect, others: &[Rect], out: (f32, f32), tol: f32) -> (f32, f32) {
    let (x, y, w, h) = r;
    let rs = [out.0].into_iter().chain(others.iter().flat_map(|o| [o.0, o.0 + o.2]));
    let bs = [out.1].into_iter().chain(others.iter().flat_map(|o| [o.1, o.1 + o.3]));
    (snap1(x + w, rs, tol) - x, snap1(y + h, bs, tol) - y)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(left: i32, top: i32, width: i32, height: i32) -> MonInfo {
        MonInfo { left, top, width, height }
    }
    const LAPTOP: MonInfo = MonInfo { left: -1366, top: 312, width: 1366, height: 768 };
    const MAIN: MonInfo = MonInfo { left: 0, top: 0, width: 1920, height: 1080 };

    #[test]
    fn templates_keep_native_sizes() {
        let w = arrange(Template::Windows, &[MAIN, LAPTOP]);
        assert_eq!(w, vec![(0.0, 0.0, 1920.0, 1080.0), (-1366.0, 312.0, 1366.0, 768.0)]);
        let s = arrange(Template::SideBySide, &[LAPTOP, MAIN]);
        assert_eq!(s, vec![(0.0, 156.0, 1366.0, 768.0), (1366.0, 0.0, 1920.0, 1080.0)]);
        let st = arrange(Template::Stacked, &[LAPTOP, MAIN]);
        assert_eq!(st[0], (277.0, 0.0, 1366.0, 768.0));
        assert_eq!(st[1], (0.0, 768.0, 1920.0, 1080.0));
        let g = arrange(Template::Grid, &[MAIN, MAIN, MAIN]);
        assert_eq!(g[2], (0.0, 1080.0, 1920.0, 1080.0));
        // duplicates in the Windows arrangement go to the right
        assert_eq!(arrange(Template::Windows, &[MAIN, MAIN])[1].0, 1920.0);
    }

    #[test]
    fn primary_large_scales_the_others_into_one_column() {
        let r = arrange(Template::PrimaryLarge, &[LAPTOP, MAIN, m(1920, 0, 1366, 768)]);
        assert_eq!(r[1], (0.0, 0.0, 1920.0, 1080.0)); // primary keeps its size
        // the two others share the primary's height
        assert_eq!(r[0].3 + r[2].3, 1080.0);
        assert_eq!(r[0].0, 1920.0);
    }

    #[test]
    fn fit_keeps_aspect_and_closes_gaps() {
        let raw = arrange(Template::SideBySide, &[MAIN, MAIN]);
        assert_eq!(fit_rects(&raw, 1920.0, 1080.0), vec![(0.0, 270.0, 960.0, 540.0), (960.0, 270.0, 960.0, 540.0)]);
        let fit = fit_rects(&arrange(Template::SideBySide, &[LAPTOP, MAIN]), 1280.0, 720.0);
        assert_eq!(fit[0].0 + fit[0].2, fit[1].0);
        assert!(fit.iter().all(|r| r.0 >= 0.0 && r.0 + r.2 <= 1280.0 && r.1 + r.3 <= 720.0));
        // native: fitting into its own bbox is identity, shifted to 0,0
        let raw = arrange(Template::Windows, &[MAIN, LAPTOP]);
        assert_eq!(fit_rects(&raw, 3286.0, 1080.0)[0], (1366.0, 0.0, 1920.0, 1080.0));
    }

    #[test]
    fn snapping() {
        let other = [(0.0, 0.0, 960.0, 540.0)];
        // left edge 6px from the other's right edge -> snaps flush
        assert_eq!(snap_move((966.0, 3.0, 400.0, 300.0), &other, (1920.0, 1080.0), 10.0), (960.0, 0.0));
        // too far away: unchanged
        assert_eq!(snap_move((990.0, 50.0, 400.0, 300.0), &other, (1920.0, 1080.0), 10.0), (990.0, 50.0));
        // resize right edge to the output edge
        assert_eq!(snap_resize((1000.0, 0.0, 915.0, 300.0), &other, (1920.0, 1080.0), 10.0), (920.0, 300.0));
    }
}
