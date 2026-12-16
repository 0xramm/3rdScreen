//! 3rdScreen: compose multiple monitors into one borderless window so it can be
//! shared as a single screen in a meeting app.
#![windows_subsystem = "windows"]

mod layout;
mod output;

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

use layout::{Rect, TEMPLATES, Template, arrange, bbox, fit_rects, snap_move, snap_resize};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use serde::{Deserialize, Serialize};
use slint::{Color, ComponentHandle, ModelRc, SharedString, VecModel};

slint::include_modules!();

const DEFAULT_W: i32 = 1920;
const DEFAULT_H: i32 = 1080;
const MAX_OUT_W: i32 = 7680;
const MAX_OUT_H: i32 = 4320;
const MIN_W: f32 = 160.0;
const SETTINGS_FILE: &str = "screencanvas_settings.json";
const UNDO_LIMIT: usize = 100;
/// One color per display, in display order: blue, violet, teal, amber, rose, cyan.
const PALETTE: [u32; 6] = [0x3b82f6, 0x8b5cf6, 0x14b8a6, 0xf59e0b, 0xf43f5e, 0x06b6d4];

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MonInfo {
    pub left: i32,
    pub top: i32,
    pub width: i32,
    pub height: i32,
}

/// Output size presets. None = native (grow to fit every display at full size).
/// Discord streams at 720p on free accounts and 1080p / 1440p / 4K with Nitro;
/// sending exactly that size means Discord never rescales the frame itself.
const PRESETS: [(&str, Option<(i32, i32)>); 6] = [
    ("Native: every display at full size", None),
    ("Discord 720p (1280×720, free)", Some((1280, 720))),
    ("Discord 1080p (1920×1080, Nitro)", Some((1920, 1080))),
    ("Discord 1440p (2560×1440, Nitro)", Some((2560, 1440))),
    ("Discord 4K (3840×2160, Nitro)", Some((3840, 2160))),
    ("Custom size", None),
];
const PRESET_CUSTOM: usize = 5;

#[derive(Serialize, Deserialize, PartialEq, Debug)]
struct SavedSource {
    name: String,
    mon_info: MonInfo,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}

#[derive(Serialize, Deserialize, PartialEq, Debug)]
struct Settings {
    output_w: i32,
    output_h: i32,
    #[serde(default)]
    sources: Vec<SavedSource>,
    /// true when the output size was chosen (preset or typed), false = native size
    #[serde(default)]
    fixed_size: bool,
    #[serde(default = "yes")]
    sharpen: bool,
    #[serde(default)]
    template: i32,
    /// the user moved/resized something by hand since the last template
    #[serde(default)]
    custom: bool,
}

fn yes() -> bool {
    true
}

fn settings_path() -> std::path::PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_default()
        .join(SETTINGS_FILE)
}

#[derive(Clone, PartialEq)]
struct Source {
    name: String,
    mon: MonInfo,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl Source {
    fn rect(&self) -> Rect {
        (self.x, self.y, self.w, self.h)
    }
    fn aspect(&self) -> f32 {
        self.mon.width as f32 / self.mon.height as f32
    }
}

/// Everything undo/redo restores.
#[derive(Clone, PartialEq)]
struct Doc {
    sources: Vec<Source>,
    out_w: i32,
    out_h: i32,
    fixed_size: bool,
    template: Template,
    custom: bool,
}

struct State {
    doc: Doc,
    undo: Vec<Doc>,
    redo: Vec<Doc>,
    selected: Option<usize>,
    /// unsnapped rect while dragging, so snapping never makes a box "stick"
    drag_raw: Option<Rect>,
    /// "Custom size" picked in the dropdown: show the W×H fields
    custom_size_open: bool,
    displays: Vec<output::Display>,
    output: Option<output::Output>,
    slots: Arc<Mutex<Vec<output::Slot>>>,
}

impl State {
    fn checkpoint(&mut self) {
        if self.undo.last() != Some(&self.doc) {
            self.undo.push(self.doc.clone());
            if self.undo.len() > UNDO_LIMIT {
                self.undo.remove(0);
            }
        }
        self.redo.clear();
    }

    fn undo(&mut self) {
        if let Some(d) = self.undo.pop() {
            self.redo.push(std::mem::replace(&mut self.doc, d));
            self.fix_selection();
        }
    }

    fn redo(&mut self) {
        if let Some(d) = self.redo.pop() {
            self.undo.push(std::mem::replace(&mut self.doc, d));
            self.fix_selection();
        }
    }

    fn fix_selection(&mut self) {
        if self.selected.is_some_and(|i| i >= self.doc.sources.len()) {
            self.selected = None;
        }
    }

    fn display_index(&self, mon: MonInfo) -> Option<usize> {
        self.displays.iter().position(|d| d.mon == mon)
    }

    /// Arrange with the current template, then fit into the output size (or grow the
    /// output to the native size, capped at 8K).
    fn relayout(&mut self) {
        let d = &mut self.doc;
        d.custom = false;
        if d.sources.is_empty() {
            return;
        }
        let mons: Vec<MonInfo> = d.sources.iter().map(|s| s.mon).collect();
        let raw = arrange(d.template, &mons);
        if !d.fixed_size {
            let (_, _, bw, bh) = bbox(&raw);
            let f = (MAX_OUT_W as f32 / bw).min(MAX_OUT_H as f32 / bh).min(1.0);
            (d.out_w, d.out_h) = ((bw * f).round() as i32, (bh * f).round() as i32);
        }
        let fit = fit_rects(&raw, d.out_w as f32, d.out_h as f32);
        self.place(&fit);
    }

    fn place(&mut self, rects: &[Rect]) {
        for (s, &(x, y, w, h)) in self.doc.sources.iter_mut().zip(rects) {
            (s.x, s.y, s.w, s.h) = (x, y, w, h);
        }
    }

    /// Fixed output size: shrink (or grow) the current arrangement to fit, undistorted.
    fn set_output_size(&mut self, w: i32, h: i32) {
        self.doc.fixed_size = true;
        (self.doc.out_w, self.doc.out_h) = (w.clamp(320, MAX_OUT_W), h.clamp(240, MAX_OUT_H));
        let cur: Vec<Rect> = self.doc.sources.iter().map(|s| s.rect()).collect();
        let fit = fit_rects(&cur, self.doc.out_w as f32, self.doc.out_h as f32);
        self.place(&fit);
    }

    fn set_display(&mut self, idx: usize, on: bool) {
        let Some(d) = self.displays.get(idx) else { return };
        let mon = d.mon;
        let present = self.doc.sources.iter().any(|s| s.mon == mon);
        if on == present {
            return;
        }
        if on {
            let s = Source { name: d.name.clone(), mon, x: 0.0, y: 0.0, w: mon.width as f32, h: mon.height as f32 };
            self.doc.sources.push(s);
            // keep sources in display order so templates read left-to-right like the list
            let order = |s: &Source| self.displays.iter().position(|d| d.mon == s.mon).unwrap_or(usize::MAX);
            let mut sources = std::mem::take(&mut self.doc.sources);
            sources.sort_by_key(order);
            self.doc.sources = sources;
            self.selected = self.doc.sources.iter().position(|s| s.mon == mon);
        } else {
            self.doc.sources.retain(|s| s.mon != mon);
            self.selected = None;
        }
        self.relayout();
    }

    fn others(&self, i: usize) -> Vec<Rect> {
        self.doc.sources.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, s)| s.rect()).collect()
    }

    fn drag_move(&mut self, i: usize, dx: f32, dy: f32, tol: f32) {
        let (ow, oh) = (self.doc.out_w as f32, self.doc.out_h as f32);
        let Some(s) = self.doc.sources.get(i) else { return };
        let raw = self.drag_raw.get_or_insert(s.rect());
        raw.0 += dx;
        raw.1 += dy;
        let r = *raw;
        let (x, y) = snap_move(r, &self.others(i), (ow, oh), tol);
        let s = &mut self.doc.sources[i];
        s.x = x.min(ow - s.w).max(0.0).round();
        s.y = y.min(oh - s.h).max(0.0).round();
        self.doc.custom = true;
    }

    /// Resize from the bottom-right corner, always keeping the display's own aspect
    /// ratio so the picture is never stretched.
    fn drag_resize(&mut self, i: usize, dx: f32, _dy: f32, tol: f32) {
        let (ow, oh) = (self.doc.out_w as f32, self.doc.out_h as f32);
        let Some(s) = self.doc.sources.get(i) else { return };
        let raw = self.drag_raw.get_or_insert(s.rect());
        raw.2 += dx;
        let r = *raw;
        let aspect = self.doc.sources[i].aspect();
        let (w, _) = snap_resize(r, &self.others(i), (ow, oh), tol);
        self.set_width(i, w, aspect);
        self.doc.custom = true;
    }

    fn set_width(&mut self, i: usize, w: f32, aspect: f32) {
        let (ow, oh) = (self.doc.out_w as f32, self.doc.out_h as f32);
        let s = &mut self.doc.sources[i];
        let w = w.min(ow - s.x).min((oh - s.y) * aspect).max(MIN_W);
        s.w = w.round();
        s.h = (w / aspect).round();
    }

    fn nudge(&mut self, dx: f32, dy: f32) {
        let Some(i) = self.selected else { return };
        let (ow, oh) = (self.doc.out_w as f32, self.doc.out_h as f32);
        let s = &mut self.doc.sources[i];
        s.x = (s.x + dx).min(ow - s.w).max(0.0);
        s.y = (s.y + dy).min(oh - s.h).max(0.0);
        self.doc.custom = true;
    }

    fn reset_native(&mut self) {
        let Some(i) = self.selected else { return };
        let (w, aspect) = (self.doc.sources[i].mon.width as f32, self.doc.sources[i].aspect());
        let s = &mut self.doc.sources[i];
        // move back inside if the native size doesn't fit where it is
        s.x = s.x.min((self.doc.out_w as f32 - w).max(0.0));
        s.y = s.y.min((self.doc.out_h as f32 - w / aspect).max(0.0));
        self.set_width(i, w, aspect);
        self.doc.custom = true;
    }

    fn preset_index(&self) -> usize {
        if self.custom_size_open {
            return PRESET_CUSTOM;
        }
        if !self.doc.fixed_size {
            return 0;
        }
        PRESETS.iter().position(|p| p.1 == Some((self.doc.out_w, self.doc.out_h))).unwrap_or(PRESET_CUSTOM)
    }

    fn to_settings(&self) -> Settings {
        let d = &self.doc;
        Settings {
            output_w: d.out_w,
            output_h: d.out_h,
            sources: d
                .sources
                .iter()
                .map(|s| SavedSource {
                    name: s.name.clone(),
                    mon_info: s.mon,
                    x: s.x.round() as i32,
                    y: s.y.round() as i32,
                    w: s.w.round() as i32,
                    h: s.h.round() as i32,
                })
                .collect(),
            fixed_size: d.fixed_size,
            sharpen: output::SHARPEN.load(Ordering::Relaxed),
            template: d.template.index(),
            custom: d.custom,
        }
    }

    fn save(&self) {
        if let Ok(json) = serde_json::to_string_pretty(&self.to_settings()) {
            let _ = std::fs::write(settings_path(), json);
        }
    }
}

fn color_for(idx: Option<usize>) -> Color {
    match idx {
        Some(i) => Color::from_argb_encoded(0xff00_0000 | PALETTE[i % PALETTE.len()]),
        None => Color::from_rgb_u8(0x70, 0x70, 0x78), // display not connected right now
    }
}

/// Push the whole state to the UI and to the live output.
fn sync(ui: &AppWindow, st: &State) {
    let d = &st.doc;
    let items: Vec<SourceItem> = d
        .sources
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let di = st.display_index(s.mon);
            SourceItem {
                name: if di.is_some() { s.name.clone() } else { format!("{} (not connected)", s.name) }.into(),
                x: s.x,
                y: s.y,
                w: s.w,
                h: s.h,
                color: color_for(di),
                number: di.map_or(0, |i| st.displays[i].number as i32),
                selected: st.selected == Some(i),
            }
        })
        .collect();
    ui.set_sources(ModelRc::new(VecModel::from(items)));

    let displays: Vec<DisplayItem> = st
        .displays
        .iter()
        .enumerate()
        .map(|(i, dsp)| DisplayItem {
            name: dsp.name.replace(" (Primary)", "").into(),
            res: format!("{} × {}", dsp.mon.width, dsp.mon.height).into(),
            primary: dsp.name.ends_with("(Primary)"),
            included: d.sources.iter().any(|s| s.mon == dsp.mon),
            color: color_for(Some(i)),
            number: dsp.number as i32,
        })
        .collect();
    ui.set_displays(ModelRc::new(VecModel::from(displays)));

    ui.set_out_w(d.out_w);
    ui.set_out_h(d.out_h);
    ui.set_out_w_text(d.out_w.to_string().into());
    ui.set_out_h_text(d.out_h.to_string().into());
    let preset = st.preset_index();
    ui.set_preset_index(preset as i32);
    ui.set_show_custom(preset == PRESET_CUSTOM);
    ui.set_preset_hint(
        match PRESETS[preset].1 {
            Some((_, h)) => format!("In Discord, set Stream Quality to {h}p so it doesn't rescale the stream."),
            None if d.out_w > 1920 || d.out_h > 1080 => format!(
                "{}×{} is bigger than most streams. Discord will shrink it and small text gets hard to read. Pick a Discord size.",
                d.out_w, d.out_h
            ),
            None => format!("Output is {}×{}.", d.out_w, d.out_h),
        }
        .into(),
    );
    ui.set_template_index(if d.custom || d.sources.is_empty() { -1 } else { d.template.index() });
    ui.set_can_undo(!st.undo.is_empty());
    ui.set_can_redo(!st.redo.is_empty());

    match st.selected.and_then(|i| d.sources.get(i)) {
        Some(s) => {
            let pct = (s.w / s.mon.width as f32 * 100.0).round();
            ui.set_has_selection(true);
            ui.set_sel_name(s.name.clone().into());
            ui.set_sel_size(format!("Shown at {} × {} ({pct}% of its real size)", s.w.round(), s.h.round()).into());
            ui.set_sel_native(pct == 100.0);
        }
        None => ui.set_has_selection(false),
    }

    let live = st.output.is_some();
    ui.set_running(live);
    ui.set_status(
        if live {
            format!("Live · streaming {}×{} at 30 fps", d.out_w, d.out_h)
        } else if d.sources.is_empty() {
            format!("{} display(s) found · tick one to begin", st.displays.len())
        } else {
            format!("Ready · {} of {} displays in the view", d.sources.len(), st.displays.len())
        }
        .into(),
    );

    *st.slots.lock().unwrap() = d
        .sources
        .iter()
        .map(|s| output::Slot { mon: s.mon, x: s.x.round(), y: s.y.round(), w: s.w.round(), h: s.h.round() })
        .collect();
}

fn main() -> Result<(), slint::PlatformError> {
    output::disable_power_throttling();
    let ui = AppWindow::new()?;
    ui.set_version(concat!("v", env!("CARGO_PKG_VERSION")).into());

    let displays = output::displays();
    let saved: Option<Settings> =
        std::fs::read_to_string(settings_path()).ok().and_then(|s| serde_json::from_str(&s).ok());

    let mut sources: Vec<Source> = Vec::new();
    for s in saved.iter().flat_map(|s| &s.sources) {
        // one box per display (older versions allowed duplicates)
        if !sources.iter().any(|o| o.mon == s.mon_info) {
            sources.push(Source {
                name: s.name.clone(),
                mon: s.mon_info,
                x: s.x as f32,
                y: s.y as f32,
                w: s.w as f32,
                h: s.h as f32,
            });
        }
    }
    // A display whose resolution or position changed since last run no longer matches
    // its saved rect: find it again by its Windows name and take the new rect.
    let mut rematched = false;
    let base = |n: &str| n.replace(" (Primary)", "");
    for i in 0..sources.len() {
        if displays.iter().any(|d| d.mon == sources[i].mon) {
            continue;
        }
        let taken: Vec<MonInfo> = sources.iter().map(|s| s.mon).collect();
        let name = base(&sources[i].name);
        if let Some(d) = displays.iter().find(|d| base(&d.name) == name && !taken.contains(&d.mon)) {
            sources[i].mon = d.mon;
            sources[i].name = d.name.clone();
            rematched = true;
        }
    }
    let template = saved
        .as_ref()
        .and_then(|s| TEMPLATES.get(s.template as usize))
        .copied()
        .unwrap_or(Template::Windows);
    let mut st = State {
        doc: Doc {
            sources,
            out_w: saved.as_ref().map_or(DEFAULT_W, |s| s.output_w),
            out_h: saved.as_ref().map_or(DEFAULT_H, |s| s.output_h),
            fixed_size: saved.as_ref().is_some_and(|s| s.fixed_size),
            template,
            custom: saved.as_ref().is_none_or(|s| s.custom),
        },
        undo: Vec::new(),
        redo: Vec::new(),
        selected: None,
        drag_raw: None,
        custom_size_open: false,
        displays,
        output: None,
        slots: Arc::new(Mutex::new(Vec::new())),
    };
    if rematched {
        st.relayout(); // sizes changed: re-arrange with the saved template
    }
    output::SHARPEN.store(saved.as_ref().is_none_or(|s| s.sharpen), Ordering::Relaxed);

    let presets: Vec<SharedString> = PRESETS.iter().map(|p| p.0.into()).collect();
    ui.set_presets(ModelRc::new(VecModel::from(presets)));
    ui.set_sharpen(output::SHARPEN.load(Ordering::Relaxed));
    sync(&ui, &st);

    let st = Rc::new(RefCell::new(st));

    // Each handler gets its own clone of the state and a weak UI handle; the UI is
    // re-synced after every handler.
    macro_rules! handler {
        ($on:ident, |$ui:ident, $st:ident $(, $arg:ident : $ty:ty)*| $body:block) => {{
            let w = ui.as_weak();
            let s = st.clone();
            ui.$on(move |$($arg: $ty),*| {
                let $ui = w.unwrap();
                let mut guard = s.borrow_mut();
                let $st = &mut *guard;
                $body
                sync(&$ui, $st);
            });
        }};
    }

    /// Size-changing edits are blocked while live: the output window's size is fixed.
    fn locked(st: &State) -> bool {
        st.output.is_some()
    }

    handler!(on_toggle_display, |ui, st, idx: i32, on: bool| {
        if locked(st) {
            return;
        }
        st.checkpoint();
        st.set_display(idx as usize, on);
        st.save();
    });

    handler!(on_apply_template, |ui, st, i: i32| {
        let Some(t) = TEMPLATES.get(i as usize) else { return };
        st.checkpoint();
        st.doc.template = *t;
        st.relayout();
        st.save();
    });

    handler!(on_apply_preset, |ui, st, i: i32| {
        if locked(st) {
            return;
        }
        st.custom_size_open = i as usize == PRESET_CUSTOM;
        st.checkpoint();
        match PRESETS.get(i as usize) {
            Some((_, Some((w, h)))) => st.set_output_size(*w, *h),
            Some(_) if i == 0 => {
                st.doc.fixed_size = false;
                st.relayout();
            }
            _ => {} // "Custom size": the W×H fields appear
        }
        st.save();
    });

    handler!(on_apply_output, |ui, st, w: SharedString, h: SharedString| {
        if locked(st) {
            return;
        }
        let (Ok(w), Ok(h)) = (w.trim().parse::<i32>(), h.trim().parse::<i32>()) else { return };
        st.checkpoint();
        st.set_output_size(w, h);
        st.save();
    });

    handler!(on_set_sharpen, |ui, st, on: bool| {
        output::SHARPEN.store(on, Ordering::Relaxed);
        st.save();
    });

    handler!(on_select, |ui, st, i: i32| {
        st.selected = Some(i as usize);
        st.drag_raw = None;
        st.checkpoint(); // a drag may follow; dropped again in drag-done if nothing moved
    });

    handler!(on_clear_selection, |ui, st| {
        st.selected = None;
    });

    handler!(on_drag_move, |ui, st, i: i32, dx: f32, dy: f32, tol: f32| {
        st.drag_move(i as usize, dx, dy, tol);
    });

    handler!(on_drag_resize, |ui, st, i: i32, dx: f32, dy: f32, tol: f32| {
        st.drag_resize(i as usize, dx, dy, tol);
    });

    handler!(on_drag_done, |ui, st| {
        st.drag_raw = None;
        if st.undo.last() == Some(&st.doc) {
            st.undo.pop(); // it was just a click
        }
        st.save();
    });

    handler!(on_nudge, |ui, st, dx: f32, dy: f32| {
        st.checkpoint();
        st.nudge(dx, dy);
        st.save();
    });

    handler!(on_reset_native, |ui, st| {
        st.checkpoint();
        st.reset_native();
        st.save();
    });

    handler!(on_remove_selected, |ui, st| {
        if locked(st) {
            return;
        }
        let Some(mon) = st.selected.and_then(|i| st.doc.sources.get(i)).map(|s| s.mon) else { return };
        st.checkpoint();
        match st.display_index(mon) {
            Some(idx) => st.set_display(idx, false),
            None => {
                // a disconnected display: just drop its box
                st.doc.sources.retain(|s| s.mon != mon);
                st.selected = None;
                st.relayout();
            }
        }
        st.save();
    });

    handler!(on_undo, |ui, st| {
        if !locked(st) {
            st.undo();
            st.save();
        }
    });

    handler!(on_redo, |ui, st| {
        if !locked(st) {
            st.redo();
            st.save();
        }
    });

    handler!(on_toggle_output, |ui, st| {
        if let Some(out) = st.output.take() {
            out.stop();
        } else if !st.doc.sources.is_empty() {
            let w = ui.as_weak();
            st.output = Some(output::start(st.doc.out_w, st.doc.out_h, st.slots.clone(), move |err| {
                let msg: SharedString = err.unwrap_or_default().into();
                let _ = w.upgrade_in_event_loop(move |ui| ui.invoke_output_closed(msg));
            }));
        }
    });

    {
        let w = ui.as_weak();
        let s = st.clone();
        ui.on_output_closed(move |err| {
            let ui = w.unwrap();
            let mut st = s.borrow_mut();
            if let Some(out) = st.output.take() {
                out.stop(); // thread has already exited; this just joins it
            }
            sync(&ui, &st);
            if !err.is_empty() {
                ui.set_status(format!("Shared view stopped: {err}").into());
            }
        });
    }

    ui.show()?;
    // Mica needs the native window, which exists once the event loop is running.
    let w = ui.as_weak();
    slint::Timer::single_shot(std::time::Duration::ZERO, move || {
        let Some(ui) = w.upgrade() else { return };
        let hwnd = match ui.window().window_handle().window_handle().map(|h| h.as_raw()) {
            Ok(RawWindowHandle::Win32(h)) => h.hwnd.get(),
            _ => 0,
        };
        ui.set_mica(hwnd != 0 && output::apply_mica(hwnd, ui.get_dark()));
    });
    slint::run_event_loop()?;

    if let Some(out) = st.borrow_mut().output.take() {
        out.stop();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(displays: Vec<MonInfo>) -> State {
        State {
            doc: Doc {
                sources: Vec::new(),
                out_w: 1920,
                out_h: 1080,
                fixed_size: false,
                template: Template::Windows,
                custom: false,
            },
            undo: Vec::new(),
            redo: Vec::new(),
            selected: None,
            drag_raw: None,
            custom_size_open: false,
            displays: displays
                .into_iter()
                .enumerate()
                .map(|(i, mon)| output::Display { name: format!("Display {}", i + 1), mon, number: i as u32 + 1 })
                .collect(),
            output: None,
            slots: Arc::new(Mutex::new(Vec::new())),
        }
    }

    const MAIN: MonInfo = MonInfo { left: 0, top: 0, width: 1920, height: 1080 };
    const LAPTOP: MonInfo = MonInfo { left: -1366, top: 312, width: 1366, height: 768 };

    #[test]
    fn ticking_displays_grows_native_output_and_undo_restores() {
        let mut st = state(vec![MAIN, LAPTOP]);
        st.checkpoint();
        st.set_display(0, true);
        st.checkpoint();
        st.set_display(1, true);
        assert_eq!((st.doc.out_w, st.doc.out_h), (3286, 1080));
        st.undo();
        assert_eq!(st.doc.sources.len(), 1);
        assert_eq!((st.doc.out_w, st.doc.out_h), (1920, 1080));
        st.redo();
        assert_eq!(st.doc.sources.len(), 2);
    }

    #[test]
    fn preset_fits_and_resize_keeps_aspect() {
        let mut st = state(vec![MAIN, LAPTOP]);
        st.set_display(0, true);
        st.set_display(1, true);
        st.set_output_size(1920, 1080);
        assert!(st.doc.sources.iter().all(|s| s.x + s.w <= 1920.0 && s.y + s.h <= 1080.0));
        assert_eq!(st.preset_index(), 2);
        st.selected = Some(0);
        st.drag_resize(0, -100.0, 0.0, 0.0);
        let s = &st.doc.sources[0];
        assert!((s.w / s.h - 1920.0 / 1080.0).abs() < 0.01);
        st.reset_native();
        assert_eq!(st.doc.sources[0].w.min(1920.0), st.doc.sources[0].w);
    }

    #[test]
    fn reads_python_settings_file() {
        let json = r#"{"output_w":1920,"output_h":1080,"sources":[{"name":"Display 2 (Primary)",
            "mon_info":{"left":0,"top":0,"width":1920,"height":1080,"is_primary":true,"name":"x","unique_id":"y"},
            "x":0,"y":0,"w":960,"h":540}]}"#;
        let s: Settings = serde_json::from_str(json).unwrap();
        assert_eq!(s.sources[0].mon_info, MAIN);
        assert!(s.sharpen && !s.fixed_size);
        let back: Settings = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        assert_eq!(back, s);
    }

    #[test]
    #[ignore] // opens a real window and captures the desktop: cargo test -- --ignored
    fn output_pipeline_captures_and_presents() {
        let d = &output::displays()[0];
        let slots = Arc::new(Mutex::new(vec![output::Slot { mon: d.mon, x: 0.0, y: 0.0, w: 640.0, h: 360.0 }]));
        let (tx, rx) = std::sync::mpsc::channel();
        let out = output::start(640, 360, slots, move |e| tx.send(e).unwrap());
        std::thread::sleep(std::time::Duration::from_secs(3));
        let n = output::PRESENTS.load(Ordering::Relaxed);
        out.stop();
        assert_eq!(rx.recv().unwrap(), None);
        eprintln!("presents in 3s: {n}");
        assert!((1..=92).contains(&n), "presents {n}");
    }
}
