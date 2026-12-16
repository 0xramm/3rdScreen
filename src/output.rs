//! Shared output window: DXGI Desktop Duplication -> Direct2D composite -> flip swapchain.
//! Everything stays on the GPU; no frame ever touches the CPU.
use std::cell::Cell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Controls::MARGINS;
use windows::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture, VK_ESCAPE};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::*;

use crate::MonInfo;

const FRAME: Duration = Duration::from_nanos(1_000_000_000 / 30);
/// How often the loop checks for new desktop frames. Short = less latency, a bit more CPU.
const POLL_100NS: i64 = 20_000; // 2 ms

/// Sharpen downscaled sources (helps small text survive Discord's video encoder).
pub static SHARPEN: AtomicBool = AtomicBool::new(true);
/// Tuning knobs for the sharpen pass (D2D Sharpen effect: sharpness 0-10, threshold 0-1).
const SHARPNESS: f32 = 1.6;
const SHARPEN_THRESHOLD: f32 = 0.0;

/// Frames presented since launch (used by the pipeline self-check).
pub static PRESENTS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Slot {
    pub mon: MonInfo,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

pub struct Display {
    pub name: String,
    pub mon: MonInfo,
    /// Windows' own display number (the "2" in "Display 2"), matches Settings > Display
    pub number: u32,
}

fn rect_mon(r: RECT) -> MonInfo {
    MonInfo { left: r.left, top: r.top, width: r.right - r.left, height: r.bottom - r.top }
}

/// Every monitor attached to the desktop, named like Windows Settings does ("Display 2").
pub fn displays() -> Vec<Display> {
    let mut out = Vec::new();
    unsafe {
        let Ok(factory) = CreateDXGIFactory1::<IDXGIFactory1>() else { return out };
        let mut a = 0;
        while let Ok(adapter) = factory.EnumAdapters1(a) {
            let mut o = 0;
            while let Ok(output) = adapter.EnumOutputs(o) {
                if let Ok(d) = output.GetDesc() {
                    if d.AttachedToDesktop.as_bool() {
                        let dev = String::from_utf16_lossy(&d.DeviceName);
                        let dev = dev.trim_end_matches('\0');
                        let number = dev.trim_start_matches(r"\\.\DISPLAY").parse().unwrap_or(0);
                        let mut name = dev.replace(r"\\.\DISPLAY", "Display ");
                        let mon = rect_mon(d.DesktopCoordinates);
                        if mon.left == 0 && mon.top == 0 {
                            name.push_str(" (Primary)");
                        }
                        out.push(Display { name, mon, number });
                    }
                }
                o += 1;
            }
            a += 1;
        }
    }
    out.sort_by_key(|d| d.number);
    out
}

unsafe fn find_output(factory: &IDXGIFactory1, mon: MonInfo) -> Option<(IDXGIAdapter1, IDXGIOutput)> {
    unsafe {
        let mut a = 0;
        while let Ok(adapter) = factory.EnumAdapters1(a) {
            let mut o = 0;
            while let Ok(output) = adapter.EnumOutputs(o) {
                if output.GetDesc().is_ok_and(|d| rect_mon(d.DesktopCoordinates) == mon) {
                    return Some((adapter, output));
                }
                o += 1;
            }
            a += 1;
        }
        None
    }
}

pub fn disable_power_throttling() {
    // Without this Windows (EcoQoS) slows our loop when the window isn't focused.
    unsafe {
        let state = PROCESS_POWER_THROTTLING_STATE {
            Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION,
            ControlMask: PROCESS_POWER_THROTTLING_EXECUTION_SPEED,
            StateMask: 0,
        };
        let _ = SetProcessInformation(
            GetCurrentProcess(),
            ProcessPowerThrottling,
            &state as *const _ as _,
            size_of_val(&state) as u32,
        );
    }
}

/// Mica backdrop + dark title bar on the editor window. Returns false where Mica isn't available.
pub fn apply_mica(hwnd: isize, dark: bool) -> bool {
    unsafe {
        let h = HWND(hwnd as _);
        let dark = BOOL::from(dark);
        let _ = DwmSetWindowAttribute(h, DWMWA_USE_IMMERSIVE_DARK_MODE, &dark as *const _ as _, 4);
        let backdrop = DWMSBT_MAINWINDOW;
        let ok = DwmSetWindowAttribute(
            h,
            DWMWA_SYSTEMBACKDROP_TYPE,
            &backdrop as *const _ as _,
            size_of_val(&backdrop) as u32,
        )
        .is_ok();
        if ok {
            let m = MARGINS { cxLeftWidth: -1, cxRightWidth: -1, cyTopHeight: -1, cyBottomHeight: -1 };
            let _ = DwmExtendFrameIntoClientArea(h, &m);
        }
        ok
    }
}

pub struct Output {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Output {
    pub fn stop(mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

/// Opens the output window on its own thread. `on_closed` runs on that thread when the
/// window goes away (Esc, stop, or an error).
pub fn start(
    w: i32,
    h: i32,
    slots: Arc<Mutex<Vec<Slot>>>,
    on_closed: impl FnOnce(Option<String>) + Send + 'static,
) -> Output {
    let stop = Arc::new(AtomicBool::new(false));
    let stop2 = stop.clone();
    let thread = std::thread::spawn(move || {
        let res = unsafe { run(w, h, &slots, &stop2) };
        on_closed(res.err().map(|e| e.message()));
    });
    Output { stop, thread: Some(thread) }
}

struct Dup {
    dup: IDXGIOutputDuplication,
    tex: ID3D11Texture2D,
    bmp: ID2D1Bitmap1,
    size: (f32, f32),
    /// bitmap -> high-quality cubic scale -> sharpen, built once and reused each frame
    scale: ID2D1Effect,
    sharpen: ID2D1Effect,
}

unsafe fn set_prop<T>(e: &ID2D1Effect, index: u32, ty: D2D1_PROPERTY_TYPE, v: &T) -> Result<()> {
    unsafe { e.SetValue(index, ty, std::slice::from_raw_parts(v as *const T as *const u8, size_of::<T>())) }
}

fn bmp_props(options: D2D1_BITMAP_OPTIONS) -> D2D1_BITMAP_PROPERTIES1 {
    D2D1_BITMAP_PROPERTIES1 {
        pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_IGNORE },
        dpiX: 96.0,
        dpiY: 96.0,
        bitmapOptions: options,
        ..Default::default()
    }
}

unsafe fn make_dup(
    factory: &IDXGIFactory1,
    device: &ID3D11Device,
    dc: &ID2D1DeviceContext,
    mon: MonInfo,
) -> Result<Dup> {
    unsafe {
        // ponytail: assumes the monitor is on the same GPU as the device (true on single-GPU
        // machines like the target APU). Hybrid laptops would need a device per adapter.
        let (_, output) = find_output(factory, mon).ok_or_else(|| Error::from(E_FAIL))?;
        let dup = match output.cast::<IDXGIOutput5>() {
            Ok(o5) => o5.DuplicateOutput1(device, 0, &[DXGI_FORMAT_B8G8R8A8_UNORM])?,
            Err(_) => output.cast::<IDXGIOutput1>()?.DuplicateOutput(device)?,
        };
        let d = dup.GetDesc();
        // ponytail: rotated (portrait) monitors are drawn unrotated; use d.Rotation for a D2D transform if needed.
        let td = D3D11_TEXTURE2D_DESC {
            Width: d.ModeDesc.Width,
            Height: d.ModeDesc.Height,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
            ..Default::default()
        };
        let mut tex = None;
        device.CreateTexture2D(&td, None, Some(&mut tex))?;
        let tex = tex.unwrap();
        let bmp = dc.CreateBitmapFromDxgiSurface(&tex.cast::<IDXGISurface>()?, Some(&bmp_props(D2D1_BITMAP_OPTIONS_NONE)))?;

        let scale = dc.CreateEffect(&CLSID_D2D1Scale)?;
        scale.SetInput(0, &bmp, true);
        set_prop(&scale, D2D1_SCALE_PROP_INTERPOLATION_MODE.0 as u32, D2D1_PROPERTY_TYPE_ENUM, &D2D1_SCALE_INTERPOLATION_MODE_HIGH_QUALITY_CUBIC.0)?;
        set_prop(&scale, D2D1_SCALE_PROP_BORDER_MODE.0 as u32, D2D1_PROPERTY_TYPE_ENUM, &D2D1_BORDER_MODE_HARD.0)?;
        let sharpen = dc.CreateEffect(&CLSID_D2D1Sharpen)?;
        sharpen.SetInput(0, &scale.GetOutput()?, true);
        set_prop(&sharpen, D2D1_SHARPEN_PROP_SHARPNESS.0 as u32, D2D1_PROPERTY_TYPE_FLOAT, &SHARPNESS)?;
        set_prop(&sharpen, D2D1_SHARPEN_PROP_THRESHOLD.0 as u32, D2D1_PROPERTY_TYPE_FLOAT, &SHARPEN_THRESHOLD)?;

        let size = (d.ModeDesc.Width as f32, d.ModeDesc.Height as f32);
        Ok(Dup { dup, tex, bmp, size, scale, sharpen })
    }
}

unsafe fn run(w: i32, h: i32, slots: &Mutex<Vec<Slot>>, stop: &AtomicBool) -> Result<()> {
    unsafe {
        let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_ABOVE_NORMAL);
        let factory: IDXGIFactory2 = CreateDXGIFactory1()?;
        let f1: IDXGIFactory1 = factory.cast()?;

        // Device on the GPU that drives the first source's monitor.
        let first = slots.lock().unwrap().first().map(|s| s.mon);
        let adapter = match first.and_then(|m| find_output(&f1, m)) {
            Some((a, _)) => a,
            None => factory.EnumAdapters1(0)?,
        };
        let mut device = None;
        let mut ctx = None;
        D3D11CreateDevice(
            &adapter,
            D3D_DRIVER_TYPE_UNKNOWN,
            HMODULE::default(),
            D3D11_CREATE_DEVICE_BGRA_SUPPORT,
            Some(&[D3D_FEATURE_LEVEL_11_1, D3D_FEATURE_LEVEL_11_0]),
            D3D11_SDK_VERSION,
            Some(&mut device),
            None,
            Some(&mut ctx),
        )?;
        let device = device.unwrap();
        let ctx = ctx.unwrap();

        let d2d: ID2D1Factory1 = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
        let dc = d2d.CreateDevice(&device.cast::<IDXGIDevice>()?)?.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?;

        let hinst = GetModuleHandleW(None)?;
        let class = w!("3rdScreenOutput");
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(wndproc),
            hInstance: hinst.into(),
            lpszClassName: class,
            hIcon: LoadIconW(Some(hinst.into()), PCWSTR(1 as _)).unwrap_or_default(),
            hCursor: LoadCursorW(None, IDC_SIZEALL).unwrap_or_default(),
            ..Default::default()
        };
        RegisterClassExW(&wc); // fails harmlessly when already registered by a previous run
        // WS_POPUP + WS_EX_APPWINDOW: borderless but still a normal app window, so meeting
        // apps list it in their window picker.
        let hwnd = CreateWindowExW(
            WS_EX_APPWINDOW,
            class,
            w!("3rdScreen Output"),
            WS_POPUP | WS_VISIBLE,
            60,
            60,
            w,
            h,
            None,
            None,
            Some(hinst.into()),
            None,
        )?;

        let desc = DXGI_SWAP_CHAIN_DESC1 {
            Width: w as u32,
            Height: h as u32,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
            BufferCount: 2,
            SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
            Flags: DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT.0 as u32,
            ..Default::default()
        };
        let sc = factory.CreateSwapChainForHwnd(&device, hwnd, &desc, None, None)?;
        let sc2: IDXGISwapChain2 = sc.cast()?;
        sc2.SetMaximumFrameLatency(1)?; // never queue frames
        let waitable = sc2.GetFrameLatencyWaitableObject();
        let target = dc.CreateBitmapFromDxgiSurface(
            &sc.GetBuffer::<IDXGISurface>(0)?,
            Some(&bmp_props(D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW)),
        )?;
        dc.SetTarget(&target);

        let timer = CreateWaitableTimerExW(None, None, CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, TIMER_ALL_ACCESS.0)?;
        let mut dups: HashMap<MonInfo, Dup> = HashMap::new();
        let mut failed: HashMap<MonInfo, Instant> = HashMap::new();
        let mut last_slots: Vec<Slot> = Vec::new();
        let mut last_sharpen = !SHARPEN.load(Ordering::Relaxed);
        let mut dirty = true;
        let mut next_due = Instant::now();
        let mut result = Ok(());
        let mut closing = false;

        'outer: loop {
            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                if msg.message == WM_QUIT {
                    break 'outer;
                }
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            if stop.load(Ordering::Relaxed) && !closing {
                closing = true;
                let _ = DestroyWindow(hwnd); // -> WM_QUIT on the next pump
                continue;
            }

            let cur = slots.lock().unwrap().clone();
            let sharpen = SHARPEN.load(Ordering::Relaxed);
            if cur != last_slots || sharpen != last_sharpen {
                dirty = true;
                last_slots = cur.clone();
                last_sharpen = sharpen;
            }
            dups.retain(|m, _| cur.iter().any(|s| s.mon == *m));
            for s in &cur {
                if dups.contains_key(&s.mon) || failed.get(&s.mon).is_some_and(|t| t.elapsed() < Duration::from_secs(1)) {
                    continue;
                }
                match make_dup(&f1, &device, &dc, s.mon) {
                    Ok(d) => {
                        dups.insert(s.mon, d);
                        failed.remove(&s.mon);
                        dirty = true;
                    }
                    Err(_) => {
                        failed.insert(s.mon, Instant::now());
                    }
                }
            }

            let mut lost = Vec::new();
            for (m, d) in &dups {
                let mut info = DXGI_OUTDUPL_FRAME_INFO::default();
                let mut res = None;
                match d.dup.AcquireNextFrame(0, &mut info, &mut res) {
                    Ok(()) => {
                        // LastPresentTime == 0 means only the mouse moved; the image is unchanged.
                        if info.LastPresentTime != 0 {
                            if let Some(t) = res.and_then(|r| r.cast::<ID3D11Texture2D>().ok()) {
                                ctx.CopyResource(&d.tex, &t);
                                dirty = true;
                            }
                        }
                        let _ = d.dup.ReleaseFrame();
                    }
                    Err(e) if e.code() == DXGI_ERROR_WAIT_TIMEOUT => {}
                    Err(_) => lost.push(*m), // ACCESS_LOST: mode change, UAC prompt, etc. Recreated next tick.
                }
            }
            for m in lost {
                dups.remove(&m);
            }

            let now = Instant::now();
            if dirty && now >= next_due {
                WaitForSingleObjectEx(waitable, 100, true);
                dc.BeginDraw();
                dc.Clear(Some(&D2D1_COLOR_F { r: 0.0, g: 0.0, b: 0.0, a: 1.0 }));
                for s in &cur {
                    if let Some(d) = dups.get(&s.mon) {
                        let (sx, sy) = (s.w / d.size.0, s.h / d.size.1);
                        if sx == 1.0 && sy == 1.0 {
                            // Native size: copy pixels 1:1, nothing to filter.
                            let dest = D2D_RECT_F { left: s.x, top: s.y, right: s.x + s.w, bottom: s.y + s.h };
                            dc.DrawBitmap(&d.bmp, Some(&dest), 1.0, D2D1_INTERPOLATION_MODE_NEAREST_NEIGHBOR, None, None);
                        } else {
                            // Shrunk/grown: high-quality cubic (pre-filters on downscale so text
                            // doesn't alias), then optionally sharpen. Placed on whole pixels.
                            let _ = set_prop(&d.scale, D2D1_SCALE_PROP_SCALE.0 as u32, D2D1_PROPERTY_TYPE_VECTOR2, &[sx, sy]);
                            let img = if sharpen { d.sharpen.GetOutput() } else { d.scale.GetOutput() };
                            if let Ok(img) = img {
                                let at = windows_numerics::Vector2 { x: s.x, y: s.y };
                                // clip to the slot so the cubic kernel can't bleed into neighbors
                                let clip = D2D_RECT_F { left: s.x, top: s.y, right: s.x + s.w, bottom: s.y + s.h };
                                dc.PushAxisAlignedClip(&clip, D2D1_ANTIALIAS_MODE_ALIASED);
                                dc.DrawImage(&img, Some(&at), None, D2D1_INTERPOLATION_MODE_NEAREST_NEIGHBOR, D2D1_COMPOSITE_MODE_SOURCE_OVER);
                                dc.PopAxisAlignedClip();
                            }
                        }
                    }
                }
                if let Err(e) = dc.EndDraw(None, None) {
                    result = Err(e);
                    let _ = DestroyWindow(hwnd);
                    continue;
                }
                let _ = sc.Present(0, DXGI_PRESENT(0));
                PRESENTS.fetch_add(1, Ordering::Relaxed);
                dirty = false;
                // Stay on a 30fps grid; if we were idle, restart the grid from now.
                next_due = if now > next_due + FRAME { now + FRAME } else { next_due + FRAME };
            }

            let due = -POLL_100NS;
            let _ = SetWaitableTimer(timer, &due, 0, None, None, false);
            MsgWaitForMultipleObjectsEx(Some(&[timer]), INFINITE, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
        }
        let _ = CloseHandle(timer);
        result
    }
}

thread_local! {
    /// (cursor at press, window rect at press) while the user drags the output window.
    static DRAG: Cell<Option<(POINT, RECT)>> = const { Cell::new(None) };
}

const WM_RESTORE_BOTTOM: u32 = WM_APP + 1;

extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            // Our own drag instead of HTCAPTION: the system move loop would block rendering.
            WM_LBUTTONDOWN => {
                let mut p = POINT::default();
                let mut r = RECT::default();
                let _ = GetCursorPos(&mut p);
                let _ = GetWindowRect(hwnd, &mut r);
                DRAG.set(Some((p, r)));
                SetCapture(hwnd);
                LRESULT(0)
            }
            WM_MOUSEMOVE => {
                if let Some((p0, r)) = DRAG.get() {
                    let mut p = POINT::default();
                    let _ = GetCursorPos(&mut p);
                    let _ = SetWindowPos(
                        hwnd,
                        Some(HWND_BOTTOM),
                        r.left + p.x - p0.x,
                        r.top + p.y - p0.y,
                        0,
                        0,
                        SWP_NOSIZE | SWP_NOACTIVATE,
                    );
                }
                LRESULT(0)
            }
            WM_LBUTTONUP => {
                DRAG.set(None);
                let _ = ReleaseCapture();
                LRESULT(0)
            }
            WM_CAPTURECHANGED => {
                DRAG.set(None);
                LRESULT(0)
            }
            WM_KEYDOWN if wp.0 == VK_ESCAPE.0 as usize => {
                let _ = DestroyWindow(hwnd);
                LRESULT(0)
            }
            // Pinned under every other window: any z-order change is rewritten to the bottom.
            WM_WINDOWPOSCHANGING => {
                let pos = &mut *(lp.0 as *mut WINDOWPOS);
                if (pos.flags & SWP_NOZORDER).0 == 0 {
                    pos.hwndInsertAfter = HWND_BOTTOM;
                }
                DefWindowProcW(hwnd, msg, wp, lp)
            }
            // A minimized window stops being composed, so meeting apps freeze it.
            // Swallow minimize; just push it to the back instead.
            WM_SYSCOMMAND if (wp.0 & 0xFFF0) == SC_MINIMIZE as usize => {
                let _ = SetWindowPos(hwnd, Some(HWND_BOTTOM), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
                LRESULT(0)
            }
            WM_SIZE if wp.0 == SIZE_MINIMIZED as usize => {
                // Minimized anyway (Win+D, taskbar): restore without activating.
                let _ = PostMessageW(Some(hwnd), WM_RESTORE_BOTTOM, WPARAM(0), LPARAM(0));
                LRESULT(0)
            }
            WM_RESTORE_BOTTOM => {
                let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                LRESULT(0)
            }
            WM_DESTROY => {
                PostQuitMessage(0);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }
}
