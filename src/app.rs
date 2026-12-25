// Окно калькулятора: xdg-toplevel, shm, мышь и клавиатура.

use crate::view::{Act, Fx, Ui, V};
use crate::font::Fonts;
use crate::gfx::Canvas;
use crate::icons::Icons;
use calloop::channel::{self, Sender};
use calloop::timer::{TimeoutAction, Timer};
use calloop::{EventLoop, LoopHandle};
use calloop_wayland_source::WaylandSource;
use smithay_client_toolkit::{
    compositor::{CompositorHandler, CompositorState, Region},
    delegate_compositor, delegate_keyboard, delegate_output, delegate_pointer, delegate_registry, delegate_seat, delegate_shm, delegate_xdg_shell, delegate_xdg_window,
    output::{OutputHandler, OutputState},
    registry::{ProvidesRegistryState, RegistryState},
    registry_handlers,
    seat::{
        keyboard::{KeyEvent, KeyboardHandler, Keysym, Modifiers, RawModifiers},
        pointer::{cursor_shape::CursorShapeManager, PointerEvent, PointerEventKind, PointerHandler},
        Capability, SeatHandler, SeatState,
    },
    shell::{
        xdg::{
            window::{Window, WindowConfigure, WindowDecorations, WindowHandler},
            XdgShell,
        },
        WaylandSurface,
    },
    shm::{slot::SlotPool, Shm, ShmHandler},
};
use std::time::Duration;
use wayland_client::{
    globals::registry_queue_init,
    protocol::{wl_keyboard, wl_output, wl_pointer, wl_seat, wl_shm, wl_surface},
    Connection, Dispatch, QueueHandle,
};
use wayland_protocols::ext::background_effect::v1::client::{ext_background_effect_manager_v1, ext_background_effect_surface_v1};
use wayland_protocols::wp::cursor_shape::v1::client::wp_cursor_shape_device_v1::{Shape, WpCursorShapeDeviceV1};
use wayland_protocols::wp::fractional_scale::v1::client::{wp_fractional_scale_manager_v1 as frac_mgr, wp_fractional_scale_v1 as frac};
use wayland_protocols::wp::viewporter::client::{wp_viewport, wp_viewporter};

pub enum Ev {
    /// the screen reader asked to focus (false) or press (true) the control with this index
    A11y(usize, bool),
}

pub struct App {
    conn: Connection,
    qh: QueueHandle<App>,
    handle: LoopHandle<'static, App>,
    tx: Sender<Ev>,
    /// the controls of the last frame for the screen reader (neri_px::a11y_bridge)
    reader: neri_px::a11y_bridge::Reader,
    registry: RegistryState,
    seat: SeatState,
    outputs: OutputState,
    compositor: CompositorState,
    shm: Shm,
    window: Window,
    cursor_mgr: Option<CursorShapeManager>,
    cursor_dev: Option<WpCursorShapeDeviceV1>,
    cursor_now: Option<Shape>,
    enter_serial: u32,
    fx_mgr: Option<ext_background_effect_manager_v1::ExtBackgroundEffectManagerV1>,
    fx: Option<ext_background_effect_surface_v1::ExtBackgroundEffectSurfaceV1>,
    /// HiDPI: буфер в физических пикселях (wp_fractional_scale + viewport), холст — логический
    scale: f64,
    hidpi: Option<(frac::WpFractionalScaleV1, wp_viewport::WpViewport)>,
    scratch: Vec<u32>,
    blur_on: bool,
    pointer: Option<wl_pointer::WlPointer>,
    keyboard: Option<wl_keyboard::WlKeyboard>,
    mods: Modifiers,
    press_act: Option<Act>,
    pool: Option<SlotPool>,
    configured: bool,
    dirty: bool,
    frame_pending: bool,
    anim: bool,
    zones: Vec<neri_px::ui::Zone<Act>>,
    fonts: Fonts,
    icons: Icons,
    v: V,
    quit: bool,
    title: String,
}

/// A calculator is a small window. Without a maximum niri hands it the default column width (a big share of the screen), so the app
/// states its limits: a pocket-sized pad in normal mode, a moderate one for the scientific keypad.
pub fn limits(window: &Window, math: bool) {
    // the height is exact (min = max): niri only honours a height limit that way, otherwise a lone window takes the whole column
    let (min, max) = if math { ((crate::view::MATH_W as u32, 520), (760, 520)) } else { ((300, 440), (360, 440)) };
    window.set_min_size(Some(min));
    window.set_max_size(Some(max));
}

pub fn run(v: V) {
    // из TTY или по ssh: понятная строка вместо паники
    let Ok(conn) = Connection::connect_to_env() else {
        eprintln!("neri-calc: no Wayland display (start it inside niri, or set WAYLAND_DISPLAY)");
        std::process::exit(1);
    };
    let (globals, mut queue) = registry_queue_init::<App>(&conn).expect("wayland registry");
    let qh = queue.handle();
    let mut ev: EventLoop<'static, App> = EventLoop::try_new().expect("event loop");
    let handle = ev.handle();
    let (tx, rx) = channel::channel::<Ev>();
    handle
        .insert_source(rx, |e, _, app: &mut App| {
            if let channel::Event::Msg(m) = e {
                app.on_ev(m);
            }
        })
        .expect("channel");
    let compositor = CompositorState::bind(&globals, &qh).expect("wl_compositor");
    let xdg = XdgShell::bind(&globals, &qh).expect("xdg_shell");
    let shm = Shm::bind(&globals, &qh).expect("wl_shm");
    let surface = compositor.create_surface(&qh);
    let window = xdg.create_window(surface, WindowDecorations::RequestServer, &qh);
    window.set_app_id("neri-calc");
    window.set_title(v.title());
    limits(&window, v.math());
    window.commit();
    let hidpi = {
        let fm: Option<frac_mgr::WpFractionalScaleManagerV1> = globals.bind(&qh, 1..=1, ()).ok();
        let vpr: Option<wp_viewporter::WpViewporter> = globals.bind(&qh, 1..=1, ()).ok();
        match (fm, vpr) {
            (Some(fm), Some(vpr)) => Some((fm.get_fractional_scale(window.wl_surface(), &qh, ()), vpr.get_viewport(window.wl_surface(), &qh, ()))),
            _ => None,
        }
    };
    let mut app = App {
        conn: conn.clone(),
        qh: qh.clone(),
        handle: handle.clone(),
        tx,
        reader: Default::default(),
        registry: RegistryState::new(&globals),
        seat: SeatState::new(&globals, &qh),
        outputs: OutputState::new(&globals, &qh),
        compositor,
        shm,
        window,
        cursor_mgr: CursorShapeManager::bind(&globals, &qh).ok(),
        cursor_dev: None,
        cursor_now: None,
        enter_serial: 0,
        fx_mgr: globals.bind(&qh, 1..=1, ()).ok(),
        fx: None,
        scale: 1.0,
        hidpi,
        scratch: vec![],
        blur_on: false,
        pointer: None,
        keyboard: None,
        mods: Modifiers::default(),
        press_act: None,
        pool: None,
        configured: false,
        dirty: true,
        frame_pending: false,
        anim: false,
        zones: vec![],
        fonts: Fonts::with(v.look.font("calc")),
        icons: Icons::new(""),
        v,
        quit: false,
        title: String::new(),
    };
    handle
        .insert_source(Timer::from_duration(Duration::from_millis(50)), |_, _, app: &mut App| {
            if app.v.tick() {
                app.dirty = true;
            }
            if app.v.look.stale() {
                let font = app.v.look.font("calc").to_string();
                app.v.look = crate::look::Look::load("calc");
                neri_px::motion::set_enabled(app.v.look.motion.enabled);
                if app.v.look.font("calc") != font {
                    app.fonts = Fonts::with(app.v.look.font("calc"));
                }
                crate::i18n::set(&app.v.look.lang);
                app.dirty = true;
            }
            app.flush();
            TimeoutAction::ToDuration(Duration::from_millis(if app.v.toast.is_some() { 100 } else { 1000 }))
        })
        .expect("timer");
    let _ = queue.roundtrip(&mut app);
    WaylandSource::new(conn.clone(), queue).insert(handle.clone()).expect("wayland source");
    loop {
        if ev.dispatch(Some(Duration::from_secs(2)), &mut app).is_err() {
            break;
        }
        app.flush();
        if app.quit {
            break;
        }
    }
    // история пишется сразу после каждого «=», но на выходе ещё раз: вдруг запись не вышла
    app.save_history();
}

impl App {
    fn on_ev(&mut self, e: Ev) {
        match e {
            Ev::A11y(i, press) => {
                // a press from the screen reader is a click on the control under the centre of that node
                let act = self.reader.node(i).and_then(|n| neri_px::a11y::zone_for(&self.zones, n)).map(|z| z.act.clone());
                if let (true, Some(a)) = (press, act) {
                    self.v.act(a);
                }
            }
        }
        self.effects();
        self.dirty = true;
    }

    fn save_history(&mut self) {
        if let Err(e) = crate::hist::save(&self.v.pad.hist) {
            eprintln!("neri-calc: history was not saved: {e}");
        }
    }

    fn effects(&mut self) {
        for f in std::mem::take(&mut self.v.fx) {
            match f {
                Fx::Close => self.quit = true,
                Fx::Copy(text) => neri_px::ui::copy(&text),
                Fx::SaveHistory => self.save_history(),
                Fx::SaveState => {
                    if let Err(e) = crate::state::save(&self.v.settings()) {
                        eprintln!("neri-calc: settings were not saved: {e}");
                    }
                }
                Fx::MinSize(w, _) => limits(&self.window, w >= crate::view::MATH_W),
            }
        }
        let t = self.v.title();
        if t != self.title {
            self.window.set_title(t.clone());
            self.title = t;
        }
    }

    fn flush(&mut self) {
        if self.dirty && self.configured && !self.frame_pending {
            self.draw();
        }
        let _ = self.conn.flush();
    }

    fn draw(&mut self) {
        self.dirty = false;
        let (w, h) = (self.v.w, self.v.h);
        // HiDPI: буфер в физических пикселях, холст логический, увеличение ближайшим соседом
        let (pw, ph) = if self.hidpi.is_none() || self.scale == 1.0 { (w, h) } else { neri_px::gfx::phys(w, h, self.scale) };
        // Orbit draws straight into the physical buffer (Canvas::scaled): text in the screen's own resolution, sharp at 1.25, 1.5 and 2
        let direct = (pw, ph) != (w, h) && neri_px::orbit::on();
        let up = (pw, ph) != (w, h) && !direct;
        let need = (pw * ph * 4) as usize;
        if self.pool.as_ref().map(|p| p.len() < need).unwrap_or(true) {
            self.pool = SlotPool::new(need * 2, &self.shm).ok();
        }
        let Some(pool) = self.pool.as_mut() else { return };
        let Ok((buffer, bytes)) = pool.create_buffer(pw, ph, pw * 4, wl_shm::Format::Argb8888) else { return };
        let (out_ptr, out_len) = (bytes.as_mut_ptr() as *mut u32, bytes.len() / 4);
        let mut scratch = std::mem::take(&mut self.scratch);
        let buf: &mut [u32] = if up {
            scratch.clear();
            scratch.resize((w * h) as usize, 0);
            &mut scratch
        } else {
            // SAFETY: out_ptr/out_len describe the shm buffer of this frame, which outlives `buf`; nothing else touches it until the commit below.
            unsafe { std::slice::from_raw_parts_mut(out_ptr, out_len) }
        };
        {
            let mut ui = Ui { cv: if direct { Canvas::scaled(buf, w, h, self.scale as f32) } else { Canvas::new(buf, w, h) }, f: &mut self.fonts, ic: &mut self.icons, t: self.v.look.theme, zones: vec![], ptr: self.v.ptr, down: self.press_act.is_some(), anim: false, blink: true, tr: crate::i18n::tr };
            self.reader.begin();
            crate::view::draw(&mut ui, &self.v, w, h);
            self.zones = std::mem::take(&mut ui.zones);
            self.anim = ui.anim;
        }
        {
            let tx = self.tx.clone();
            let title = self.v.title();
            self.reader.end("", &title, move || {
                Box::new(move |i, press| {
                    let _ = tx.send(Ev::A11y(i, press));
                })
            });
        }
        if up {
            neri_px::gfx::upscale(&scratch, w, h, unsafe { std::slice::from_raw_parts_mut(out_ptr, out_len) }, pw, ph);
        }
        self.scratch = scratch;
        let surf = self.window.wl_surface().clone();
        if let Some((_, vp)) = &self.hidpi {
            vp.set_destination(w, h);
        }
        surf.damage_buffer(0, 0, pw, ph);
        // стекло под окном, пока фон темы полупрозрачный
        let want_blur = self.v.look.blur;
        if want_blur != self.blur_on {
            if let Some(mgr) = &self.fx_mgr {
                let fx = self.fx.get_or_insert_with(|| mgr.get_background_effect(&surf, &self.qh, ()));
                if want_blur {
                    if let Ok(r) = Region::new(&self.compositor) {
                        r.add(0, 0, i32::MAX / 2, i32::MAX / 2);
                        fx.set_blur_region(Some(r.wl_region()));
                    }
                } else {
                    fx.set_blur_region(None);
                }
            }
            self.blur_on = want_blur;
        }
        if self.anim {
            surf.frame(&self.qh, surf.clone());
            self.frame_pending = true;
        }
        let _ = buffer.attach_to(&surf);
        surf.commit();
    }

    fn zone_at(&self, x: f64, y: f64) -> Option<neri_px::ui::Zone<Act>> {
        self.zones.iter().rev().find(|z| z.r.contains(x, y)).cloned()
    }

    fn set_cursor(&mut self, c: Shape) {
        if self.cursor_now == Some(c) {
            return;
        }
        self.cursor_now = Some(c);
        if let Some(d) = &self.cursor_dev {
            d.set_shape(self.enter_serial, c);
        }
    }

    fn key(&mut self, e: &KeyEvent) {
        let c = self.mods.ctrl;
        let v = &mut self.v;
        // the danger card owns the keyboard while it is open
        if let Some(cf) = v.confirm.as_mut() {
            use neri_px::states::{Key, Verdict};
            let k = match e.keysym {
                Keysym::Escape => Some(Key::Esc),
                Keysym::Return | Keysym::KP_Enter => Some(Key::Enter),
                Keysym::Tab | Keysym::ISO_Left_Tab => Some(Key::Tab),
                Keysym::Left => Some(Key::Left),
                Keysym::Right => Some(Key::Right),
                _ => None,
            };
            match k.map(|k| cf.key(k)) {
                Some(Verdict::Cancel) => v.act(crate::view::Act::HistClearNo),
                Some(Verdict::Accept) => v.act(crate::view::Act::HistClearYes),
                _ => {}
            }
            self.effects();
            self.dirty = true;
            return;
        }
        match e.keysym {
            Keysym::Escape => v.escape(),
            Keysym::Return | Keysym::KP_Enter => v.enter(),
            Keysym::BackSpace => v.backspace(),
            Keysym::Delete => v.clear(),
            Keysym::Tab | Keysym::ISO_Left_Tab => v.toggle_page(),
            _ => match e.raw_code {
                // по физическим клавишам — и в русской раскладке
                46 if c => v.copy(),                      // ctrl+c
                16 if c => self.quit = true,              // ctrl+q
                35 if c => v.act(Act::Hist),              // ctrl+h
                50 if c => v.toggle_mode(),               // ctrl+m: обычный ↔ математика
                7 if self.mods.shift && !c => v.type_text("^"), // shift+6
                _ if c => {}
                _ => {
                    if let Some(t) = &e.utf8 {
                        v.type_text(t);
                    }
                }
            },
        }
        self.effects();
        self.dirty = true;
    }

    fn on_pointer(&mut self, e: &PointerEvent) {
        let (x, y) = e.position;
        match e.kind {
            PointerEventKind::Enter { serial } => {
                self.enter_serial = serial;
                self.cursor_now = None;
                self.v.ptr = Some((x, y));
                self.set_cursor(Shape::Default);
            }
            PointerEventKind::Leave { .. } => {
                self.v.ptr = None;
                self.dirty = true;
            }
            PointerEventKind::Motion { .. } => {
                self.v.ptr = Some((x, y));
                let shape = match self.zone_at(x, y).map(|z| z.act) {
                    Some(Act::Block | Act::Bg) | None => Shape::Default,
                    Some(_) => Shape::Pointer,
                };
                self.set_cursor(shape);
                self.dirty = true;
            }
            PointerEventKind::Press { button, .. } => {
                if button == 0x110 {
                    if let Some(a) = self.zone_at(x, y).map(|z| z.act) {
                        if !matches!(a, Act::Block | Act::Bg) {
                            self.press_act = Some(a);
                        }
                    }
                }
                self.dirty = true;
            }
            PointerEventKind::Release { button, .. } => {
                if button == 0x110 {
                    if let Some(a) = self.press_act.take() {
                        if self.zone_at(x, y).map(|z| z.act == a).unwrap_or(false) {
                            self.v.act(a);
                        }
                    }
                }
                self.effects();
                self.dirty = true;
            }
            PointerEventKind::Axis { vertical, .. } => {
                let d = match neri_px::wheel::scroll_of(vertical.discrete, vertical.value120, vertical.absolute) {
                    Some(neri_px::wheel::Scroll::Notches(n)) => n,
                    Some(neri_px::wheel::Scroll::Pixels(p)) => p / 60.0,
                    None => 0.0,
                };
                if d.abs() < 0.01 {
                    return;
                }
                self.v.scroll(if d > 0.0 { 1 } else { -1 });
                self.dirty = true;
            }
        }
    }
}

impl CompositorHandler for App {
    fn scale_factor_changed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: i32) {}
    fn transform_changed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: wl_output::Transform) {}
    fn frame(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: u32) {
        self.frame_pending = false;
        if self.anim {
            self.dirty = true;
        }
    }
    fn surface_enter(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: &wl_output::WlOutput) {}
    fn surface_leave(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: &wl_output::WlOutput) {}
}

impl OutputHandler for App {
    fn output_state(&mut self) -> &mut OutputState {
        &mut self.outputs
    }
    fn new_output(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_output::WlOutput) {}
    fn update_output(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_output::WlOutput) {}
    fn output_destroyed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_output::WlOutput) {}
}

impl WindowHandler for App {
    fn request_close(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &Window) {
        self.quit = true;
    }
    fn configure(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &Window, c: WindowConfigure, _: u32) {
        if let (Some(w), Some(h)) = c.new_size {
            self.v.w = w.get() as i32;
            self.v.h = h.get() as i32;
        }
        self.configured = true;
        self.dirty = true;
        self.frame_pending = false;
        self.draw();
    }
}

impl SeatHandler for App {
    fn seat_state(&mut self) -> &mut SeatState {
        &mut self.seat
    }
    fn new_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_seat::WlSeat) {}
    fn new_capability(&mut self, _: &Connection, qh: &QueueHandle<Self>, seat: wl_seat::WlSeat, cap: Capability) {
        if cap == Capability::Keyboard && self.keyboard.is_none() {
            let h = self.handle.clone();
            self.keyboard = self.seat.get_keyboard_with_repeat(qh, &seat, None, h, Box::new(|app: &mut App, _, e| app.key(&e))).ok();
        }
        if cap == Capability::Pointer && self.pointer.is_none() {
            if let Ok(p) = self.seat.get_pointer(qh, &seat) {
                if let Some(m) = &self.cursor_mgr {
                    self.cursor_dev = Some(m.get_shape_device(&p, qh));
                }
                self.pointer = Some(p);
            }
        }
    }
    fn remove_capability(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_seat::WlSeat, cap: Capability) {
        if cap == Capability::Keyboard {
            if let Some(k) = self.keyboard.take() {
                k.release();
            }
        }
        if cap == Capability::Pointer {
            if let Some(p) = self.pointer.take() {
                p.release();
            }
            self.cursor_dev = None;
        }
    }
    fn remove_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_seat::WlSeat) {}
}

impl KeyboardHandler for App {
    fn enter(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_keyboard::WlKeyboard, _: &wl_surface::WlSurface, _: u32, _: &[u32], _: &[Keysym]) {}
    fn leave(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_keyboard::WlKeyboard, _: &wl_surface::WlSurface, _: u32) {}
    fn press_key(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_keyboard::WlKeyboard, _: u32, e: KeyEvent) {
        self.key(&e);
    }
    fn repeat_key(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_keyboard::WlKeyboard, _: u32, e: KeyEvent) {
        self.key(&e);
    }
    fn release_key(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_keyboard::WlKeyboard, _: u32, _: KeyEvent) {}
    fn update_modifiers(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_keyboard::WlKeyboard, _: u32, m: Modifiers, _: RawModifiers, _: u32) {
        self.mods = m;
    }
}

impl PointerHandler for App {
    fn pointer_frame(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_pointer::WlPointer, events: &[PointerEvent]) {
        for e in events {
            self.on_pointer(e);
        }
    }
}

impl ShmHandler for App {
    fn shm_state(&mut self) -> &mut Shm {
        &mut self.shm
    }
}

impl ProvidesRegistryState for App {
    fn registry(&mut self) -> &mut RegistryState {
        &mut self.registry
    }
    registry_handlers![OutputState, SeatState];
}

impl Dispatch<frac_mgr::WpFractionalScaleManagerV1, ()> for App {
    fn event(_: &mut Self, _: &frac_mgr::WpFractionalScaleManagerV1, _: frac_mgr::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {}
}
impl Dispatch<wp_viewporter::WpViewporter, ()> for App {
    fn event(_: &mut Self, _: &wp_viewporter::WpViewporter, _: wp_viewporter::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {}
}
impl Dispatch<wp_viewport::WpViewport, ()> for App {
    fn event(_: &mut Self, _: &wp_viewport::WpViewport, _: wp_viewport::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {}
}
impl Dispatch<frac::WpFractionalScaleV1, ()> for App {
    fn event(app: &mut Self, _: &frac::WpFractionalScaleV1, e: frac::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let frac::Event::PreferredScale { scale } = e {
            let v = scale as f64 / 120.0;
            if v != app.scale {
                app.scale = v;
                app.dirty = true;
            }
        }
    }
}

impl Dispatch<ext_background_effect_manager_v1::ExtBackgroundEffectManagerV1, ()> for App {
    fn event(_: &mut Self, _: &ext_background_effect_manager_v1::ExtBackgroundEffectManagerV1, _: ext_background_effect_manager_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {}
}
impl Dispatch<ext_background_effect_surface_v1::ExtBackgroundEffectSurfaceV1, ()> for App {
    fn event(_: &mut Self, _: &ext_background_effect_surface_v1::ExtBackgroundEffectSurfaceV1, _: ext_background_effect_surface_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {}
}

delegate_compositor!(App);
delegate_output!(App);
delegate_shm!(App);
delegate_seat!(App);
delegate_keyboard!(App);
delegate_pointer!(App);
delegate_xdg_shell!(App);
delegate_xdg_window!(App);
delegate_registry!(App);

