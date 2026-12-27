use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use cat_core::{CatAction, CatWorld, DotMode, GlobalInput, MouseButton, tr, tr_format};
use cat_render::{CatRenderer, DotStyle, SkinSource};
use crossbeam_channel::{Receiver, Sender, unbounded};
use tracing::{info, warn};
use winit::{
    application::ApplicationHandler,
    dpi::{PhysicalPosition, PhysicalSize},
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    window::{Window, WindowAttributes, WindowId, WindowLevel},
};

use crate::config::AppConfig;
use crate::settings::{SettingsCommand, SettingsState};
use crate::sound::{Sfx, SoundPlayer};
use crate::tray::{TrayCommand, TrayController};

#[cfg(target_os = "windows")]
mod layered;
#[cfg(target_os = "macos")]
mod macos_display;
#[cfg(target_os = "windows")]
mod windows_renderer;
#[cfg(any(target_os = "windows", test))]
mod windows_startup;
#[cfg(target_os = "windows")]
use windows_renderer::WindowsRenderer as DesktopRenderer;
#[cfg(target_os = "macos")]
type DesktopRenderer = CatRenderer<'static>;

static UPDATE_VERSION: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

fn spawn_update_check() {
    std::thread::spawn(|| {
        let out = std::process::Command::new("powershell")
            .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command",
                "$r=Invoke-RestMethod -Uri 'https://api.github.com/repos/wellpan891014-UI/cursorpets/releases/latest' -Headers @{'User-Agent'='CursorPets'}; if($r){$r.tag_name}"])
            .output();
        if let Ok(out) = out {
            let tag = String::from_utf8_lossy(&out.stdout).trim().trim_start_matches('v').to_string();
            let newer = tag.split('.').filter_map(|s| s.parse::<u32>().ok()).collect::<Vec<_>>()
                > vec![1, 3, 0];
            if newer && !tag.is_empty() {
                *UPDATE_VERSION.lock().unwrap() = Some(tag);
            }
        }
    });
}

struct WinMacApp {
    config: AppConfig,
    config_path: Option<PathBuf>,
    world: CatWorld,
    dot_style: DotStyle,
    sound: SoundPlayer,
    last_action: CatAction,
    last_progress: f32,
    sleep_since: Option<std::time::Instant>,
    sleep_purred: bool,
    f9_was_down: bool,
    last_middle: Option<Instant>,
    middle_was_down: bool,
    user_show: bool,
    typing_hide_until: Option<Instant>,
    vol_was_down: bool,
    altc_was_down: bool,
    battery_check: Instant,
    was_charging: Option<bool>,
    drag_since: Option<Instant>,
    last_drag_paw: Option<Instant>,
    input_tx: Sender<GlobalInput>,
    input_rx: Receiver<GlobalInput>,
    settings_rx: Receiver<SettingsCommand>,
    settings_state: Arc<Mutex<SettingsState>>,
    settings_port: Option<u16>,

    fatal_error: Option<String>,
    window: Option<Arc<Window>>,
    renderer: Option<DesktopRenderer>,
    tray: Option<TrayController>,
    #[cfg(target_os = "windows")]
    window_origin_logical: (f32, f32),
    #[cfg(target_os = "macos")]
    active_display: Option<macos_display::Display>,
    scale_factor: f32,
    last_tick: Instant,

    #[cfg(target_os = "macos")]
    _mac_monitor: Option<macos_native::GlobalMouseMonitor>,
}

impl WinMacApp {
    fn new(config: AppConfig, config_path: Option<PathBuf>) -> Self {
        let (input_tx, input_rx) = unbounded();
        let mut world = CatWorld::new(config.to_physics_params());
        world.show_cat = config.display.show_cat;
        world.dot_mode = config.resolved_dot_mode();
        world.coat = config.resolved_coat();
        let dot_style = config.to_dot_style();
        let sound = SoundPlayer::new(config.sound.enabled, config.sound.volume);
        spawn_update_check();
        let settings_state = Arc::new(Mutex::new(SettingsState {
            show: config.display.show_cat,
            companion: config.cat.companion,
            typing_hide: config.display.typing_hide,
            fullscreen_hide: config.display.fullscreen_hide,
            sound: config.sound.enabled,
            volume: (config.sound.volume * 100.0).round() as u32,
            volume_meow: config.display.volume_meow,
            scale: (config.cat.scale * 100.0).round() as u32,
            coat: config.resolved_coat().id().replace('_', ""),
            dot: config.resolved_dot_mode() == DotMode::Always,
        }));
        let (settings_tx, settings_rx) = unbounded();
        let settings_port = crate::settings::spawn(Arc::clone(&settings_state), settings_tx);
        Self {
            sound,
            last_action: CatAction::Idle,
            last_progress: 0.0,
            sleep_since: None,
            sleep_purred: false,
            f9_was_down: false,
            last_middle: None,
            middle_was_down: false,
            user_show: config.display.show_cat,
            typing_hide_until: None,
            vol_was_down: false,
            altc_was_down: false,
            battery_check: Instant::now(),
            was_charging: None,
            drag_since: None,
            last_drag_paw: None,
            config,
            config_path,
            world,
            dot_style,
            input_tx,
            input_rx,
            settings_rx,
            settings_state,
            settings_port,
            fatal_error: None,
            window: None,
            renderer: None,
            tray: None,
            #[cfg(target_os = "windows")]
            window_origin_logical: (0.0, 0.0),
            #[cfg(target_os = "macos")]
            active_display: None,
            scale_factor: 1.0,
            last_tick: Instant::now(),
            #[cfg(target_os = "macos")]
            _mac_monitor: None,
        }
    }

    fn create_overlay(
        &self,
        event_loop: &ActiveEventLoop,
        attrs: WindowAttributes,
    ) -> Result<(Arc<Window>, DesktopRenderer), String> {
        let create_window = || -> Result<Arc<Window>, String> {
            let window = event_loop.create_window(attrs.clone()).map_err(|err| {
                tr_format!(
                    "创建透明悬浮窗口失败：{err}",
                    "透明なオーバーレイウィンドウを作成できませんでした：{err}",
                    "Could not create the transparent overlay window: {err}"
                )
            })?;
            window.set_cursor_hittest(false).map_err(|err| {
                tr_format!(
                    "无法启用鼠标穿透：{err}",
                    "マウスのクリック透過を有効にできませんでした：{err}",
                    "Could not enable mouse click-through: {err}"
                )
            })?;
            #[cfg(target_os = "macos")]
            macos_native::configure_overlay_window(&window);
            Ok(Arc::new(window))
        };
        let window = create_window()?;
        let base_dir = self.config_path.as_deref().and_then(Path::parent);
        let load_skin = || self.config.load_skin(base_dir);
        let gpu = create_gpu_renderer(&window, load_skin);
        #[cfg(target_os = "macos")]
        return Ok((window, gpu?));

        #[cfg(target_os = "windows")]
        match gpu {
            Ok(renderer) => Ok((window, DesktopRenderer::Gpu(Box::new(renderer)))),
            Err(err) => {
                // A Vulkan/GL probe can leave a child surface on the HWND.
                // A layered bitmap needs its own clean window for per-pixel color.
                warn!(%err, "{}", tr!(
                    "改用 Windows 分层窗口绘制桌宠",
                    "Windows のレイヤードウィンドウで描画します",
                    "Using a Windows layered bitmap for transparency"
                ));
                let fresh = create_window()?;
                let renderer = DesktopRenderer::layered(&fresh, load_skin())?;
                Ok((fresh, renderer))
            }
        }
    }

    fn reload_config(&mut self) {
        let (reloaded, path) = AppConfig::load(self.config_path.as_deref());
        self.config_path = path;
        self.config = reloaded;
        self.world.params = self.config.to_physics_params();
        self.world.set_scale(self.world.params.cat_scale);
        self.world.show_cat = self.config.display.show_cat;
        self.world.dot_mode = self.config.resolved_dot_mode();
        self.world.coat = self.config.resolved_coat();
        self.dot_style = self.config.to_dot_style();
        if let Some(renderer) = self.renderer.as_mut() {
            let base_dir = self.config_path.as_deref().and_then(Path::parent);
            renderer.reload_skin(self.config.load_skin(base_dir));
        }
        if let Some(tray) = self.tray.as_ref() {
            tray.set_active_coat(self.world.coat);
            tray.set_active_dot_mode(self.world.dot_mode);
            tray.set_active_language(self.config.display.language, self.world.params.cat_scale);
        }
    }

    fn sync_settings_state(&self) {
        if let Ok(mut st) = self.settings_state.lock() {
            st.show = self.user_show;
            st.companion = self.config.cat.companion;
            st.typing_hide = self.config.display.typing_hide;
            st.fullscreen_hide = self.config.display.fullscreen_hide;
            st.sound = self.config.sound.enabled;
            st.volume = (self.config.sound.volume * 100.0).round() as u32;
            st.volume_meow = self.config.display.volume_meow;
            st.scale = (self.config.cat.scale * 100.0).round() as u32;
            st.coat = self.world.coat.id().replace('_', "");
            st.dot = self.world.dot_mode == DotMode::Always;
        }
    }

    fn apply_settings_command(&mut self, key: &str, value: &str) {
        let on = value == "1" || value.eq_ignore_ascii_case("true");
        match key {
            "show" => {
                self.user_show = on;
                self.config.set_show_cat(on, &mut self.config_path);
            }
            "companion" => {
                self.config.set_companion(on, &mut self.config_path);
                self.world.params.anchor_offset = if on { (90.0, 60.0) } else { (0.0, 0.0) };
            }
            "typing_hide" => self.config.set_typing_hide(on, &mut self.config_path),
            "fullscreen_hide" => self.config.set_fullscreen_hide(on, &mut self.config_path),
            "volume_meow" => self.config.set_volume_meow(on, &mut self.config_path),
            "sound" => {
                self.sound.enabled = on;
                self.config.set_sound(on, &mut self.config_path);
                if on {
                    self.sound.play(Sfx::Meow);
                }
            }
            "volume" => {
                if let Ok(v) = value.parse::<f32>() {
                    let volume = (v / 100.0).clamp(0.0, 1.0);
                    self.sound.volume = volume;
                    self.config.set_volume(volume, &mut self.config_path);
                }
            }
            "scale" => {
                if let Ok(v) = value.parse::<f32>() {
                    let active =
                        self.config.set_scale(v / 100.0, &mut self.config_path);
                    self.world.set_scale(active);
                    if let Some(tray) = self.tray.as_ref() {
                        tray.set_active_scale(active);
                    }
                }
            }
            "coat" => {
                let coat = cat_core::CatCoat::from_name(value);
                self.world.coat = coat;
                self.config.set_coat_preset(coat.id(), &mut self.config_path);
                if let Some(renderer) = self.renderer.as_mut() {
                    renderer.reload_skin(SkinSource::ProceduralVector);
                }
                if let Some(tray) = self.tray.as_ref() {
                    tray.set_active_coat(coat);
                }
            }
            "dot" => {
                let mode = if on || value == "on" {
                    DotMode::Always
                } else {
                    DotMode::Off
                };
                self.world.dot_mode = mode;
                self.config.set_dot_mode(mode, &mut self.config_path);
                if let Some(tray) = self.tray.as_ref() {
                    tray.set_active_dot_mode(mode);
                }
            }
            "feed" => self.world.push_input(GlobalInput::Feed),
            "scene" => match value {
                "feed" => self.world.push_input(GlobalInput::Feed),
                "pawboth" => self
                    .world
                    .push_input(GlobalInput::MouseDown(MouseButton::Middle)),
                "roll" => self.world.push_input(GlobalInput::Scroll {
                    delta_x: 0.0,
                    delta_y: -120.0,
                }),
                "stretch" => self.world.push_input(GlobalInput::Stretch),
                "sleep" => self.world.push_input(GlobalInput::Sleep),
                "purr" => self.world.push_input(GlobalInput::Purr),
                _ => {}
            },
            "update" => check_update(),
            _ => {}
        }
        self.sync_settings_state();
    }

    fn poll_platform_input(&mut self) {
        // Deliver the event's own position before its button state, even
        // when a click and the crossing land in the same redraw interval.
        while let Ok(input) = self.input_rx.try_recv() {
            match input {
                GlobalInput::PointerMove { x, y } => self.pointer_moved(x, y),
                GlobalInput::MouseDown(button) => {
                    // Tap sound fires on the physical click itself so rapid
                    // clicking always sounds, independent of paw animation.
                    match button {
                        MouseButton::Right => self.sound.play(Sfx::TapRight),
                        _ => self.sound.play(Sfx::TapLeft),
                    }
                    // Windows detects middle double-click via GetAsyncKeyState
                    // polling below; handling it here too counts one physical
                    // click twice and turns a single click into a feed.
                    #[cfg(not(target_os = "windows"))]
                    if button == MouseButton::Middle {
                        let now = Instant::now();
                        if self.last_middle.is_some_and(|t| now.duration_since(t).as_millis() < 400) {
                            self.world.push_input(GlobalInput::Feed);
                            self.last_middle = None;
                        } else {
                            self.last_middle = Some(now);
                        }
                    }
                    self.world.push_input(GlobalInput::MouseDown(button));
                }
                other => self.world.push_input(other),
            }
        }
        #[cfg(target_os = "macos")]
        let pos = macos_native::query_cursor_top_left_logical();
        #[cfg(target_os = "windows")]
        {
            let f9 = unsafe {
                windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState(0x12) < 0
                    && windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState(0x46) < 0
            };
            if f9 && !self.f9_was_down {
                self.world.push_input(GlobalInput::Feed);
            }
            self.f9_was_down = f9;
            let mid = unsafe { windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState(0x04) < 0 };
            if mid && !self.middle_was_down {
                let now = Instant::now();
                if self.last_middle.is_some_and(|t| now.duration_since(t).as_millis() < 400) {
                    self.world.push_input(GlobalInput::Feed);
                    self.last_middle = None;
                } else {
                    self.last_middle = Some(now);
                }
            }
            self.middle_was_down = mid;
            // Volume keys: meow.
            let vol = unsafe {
                windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState(0xAF) < 0
                    || windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState(0xAE) < 0
            };
            if vol && !self.vol_was_down && self.config.display.volume_meow {
                self.world.push_input(GlobalInput::Meow);
            }
            self.vol_was_down = vol;
            // Alt+C toggles the cat.
            let altc = unsafe {
                windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState(0x12) < 0
                    && windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState(0x43) < 0
            };
            if altc && !self.altc_was_down {
                self.user_show = !self.user_show;
            }
            self.altc_was_down = altc;
            // Typing hides the cat briefly so it never covers text.
            let typing = (0x41..=0x5A).chain([0x20, 0x08]).any(|k| unsafe {
                windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState(k) < 0
            });
            if typing && self.config.display.typing_hide {
                self.typing_hide_until =
                    Some(Instant::now() + std::time::Duration::from_millis(1500));
            }
            let typing_hidden = self
                .typing_hide_until
                .is_some_and(|t| Instant::now() < t);
            // Fullscreen foreground app hides the cat.
            let fullscreen = unsafe {
                use windows_sys::Win32::Foundation::RECT;
                use windows_sys::Win32::UI::WindowsAndMessaging::{
                    GetForegroundWindow, GetSystemMetrics, GetWindowRect, SM_CXSCREEN,
                    SM_CYSCREEN,
                };
                let hwnd = GetForegroundWindow();
                let mut rect: RECT = std::mem::zeroed();
                !hwnd.is_null()
                    && GetWindowRect(hwnd, &mut rect) != 0
                    && rect.left <= 0
                    && rect.top <= 0
                    && rect.right >= GetSystemMetrics(SM_CXSCREEN)
                    && rect.bottom >= GetSystemMetrics(SM_CYSCREEN)
            };
            self.world.show_cat = self.user_show
                && !(self.config.display.typing_hide && typing_hidden)
                && !(self.config.display.fullscreen_hide && fullscreen);
            // Drag hold: left button held while moving, cat clings with both paws.
            let left = unsafe {
                windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState(0x01) < 0
            };
            if left {
                if self.drag_since.is_none() {
                    self.drag_since = Some(Instant::now());
                }
                if self.drag_since.is_some_and(|t| t.elapsed().as_millis() > 350)
                    && self.last_drag_paw.is_none_or(|t| t.elapsed().as_millis() > 600)
                {
                    self.world.push_input(GlobalInput::MouseDown(MouseButton::Middle));
                    self.last_drag_paw = Some(Instant::now());
                }
            } else {
                self.drag_since = None;
            }
            // Battery moods, checked every 30s.
            if self.battery_check.elapsed().as_secs() >= 30 {
                self.battery_check = Instant::now();
                #[repr(C)]
                struct PowerStatus {
                    ac: u8,
                    battery_flag: u8,
                    battery_percent: u8,
                    system_status: u8,
                    battery_life_time: u32,
                    battery_full_life_time: u32,
                }
                unsafe extern "system" {
                    fn GetSystemPowerStatus(status: *mut PowerStatus) -> i32;
                }
                let mut st = PowerStatus {
                    ac: 255,
                    battery_flag: 255,
                    battery_percent: 255,
                    system_status: 0,
                    battery_life_time: 0,
                    battery_full_life_time: 0,
                };
                if unsafe { GetSystemPowerStatus(&mut st) } != 0 && st.ac != 255 {
                    let charging = st.ac == 1;
                    if self.was_charging == Some(false) && charging {
                        self.world.push_input(GlobalInput::Meow);
                    } else if !charging && st.battery_percent <= 20 {
                        self.world.push_input(GlobalInput::Stretch);
                    }
                    self.was_charging = Some(charging);
                }
            }
        }
        #[cfg(target_os = "windows")]
        let pos = windows_native::query_cursor_physical();
        if let Some((x, y)) = pos {
            self.pointer_moved(x, y);
        }
    }

    #[cfg(target_os = "windows")]
    fn pointer_moved(&mut self, x: f32, y: f32) {
        self.world.push_input(GlobalInput::PointerMove {
            x: x / self.scale_factor - self.window_origin_logical.0,
            y: y / self.scale_factor - self.window_origin_logical.1,
        });
    }

    #[cfg(target_os = "macos")]
    fn pointer_moved(&mut self, x: f32, y: f32) {
        let Some(hit) = macos_display::at(x, y) else {
            return;
        };
        let (Some(window), Some(renderer)) = (&self.window, &mut self.renderer) else {
            return;
        };
        let display = hit.display;
        let (x, y) = hit.local;
        // A single transparent window and Metal surface follow the active
        // screen. Avoid a virtual desktop texture spanning different DPIs.
        macos_native::fit_overlay(window, display.frame);
        self.scale_factor = display.scale;
        let (width, height) = display.pixel_size();
        renderer.resize(width, height, display.scale);
        let (left, top, w, h) = hit.safe_area;
        renderer.set_safe_area(left, top, w, h);

        if self.active_display != Some(display) {
            self.active_display = Some(display);
            let (w, h) = renderer.viewport_logical();
            self.world.switch_screen(w, h, x, y);
            renderer.reset_motion();
        } else {
            self.world.push_input(GlobalInput::PointerMove { x, y });
        }
    }
}

fn create_gpu_renderer(
    window: &Arc<Window>,
    load_skin: impl FnOnce() -> SkinSource,
) -> Result<CatRenderer<'static>, String> {
    let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor::default());
    let surface = instance.create_surface(Arc::clone(window)).map_err(|err| {
        tr_format!(
            "创建 wgpu 表面失败：{err}",
            "wgpu サーフェスを作成できませんでした：{err}",
            "Could not create the wgpu surface: {err}"
        )
    })?;
    let size = window.inner_size();
    CatRenderer::with_skin_loader(
        &instance,
        surface,
        size.width,
        size.height,
        window.scale_factor() as f32,
        load_skin,
    )
}

impl ApplicationHandler for WinMacApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let monitor = event_loop
            .primary_monitor()
            .or_else(|| event_loop.available_monitors().next());
        let (pos, size, _scale) = match monitor {
            Some(m) => (m.position(), m.size(), m.scale_factor() as f32),
            None => (
                PhysicalPosition::new(0, 0),
                PhysicalSize::new(1920, 1080),
                1.0,
            ),
        };

        let attrs = WindowAttributes::default()
            .with_title("CursorPets")
            .with_transparent(true)
            .with_decorations(false)
            .with_resizable(false)
            .with_window_level(WindowLevel::AlwaysOnTop)
            .with_position(pos)
            .with_inner_size(size);

        #[cfg(target_os = "windows")]
        let attrs = windows_startup::attributes(attrs);

        #[cfg(target_os = "macos")]
        let attrs = {
            use winit::platform::macos::WindowAttributesExtMacOS;
            attrs.with_has_shadow(false).with_active(false)
        };

        let (window, renderer) = match self.create_overlay(event_loop, attrs) {
            Ok(overlay) => overlay,
            Err(err) => {
                self.fatal_error = Some(err);
                event_loop.exit();
                return;
            }
        };
        let inner = window.inner_size();
        self.scale_factor = window.scale_factor() as f32;
        #[cfg(target_os = "windows")]
        {
            let inner_pos = window.inner_position().unwrap_or(pos);
            self.window_origin_logical = (
                inner_pos.x as f32 / self.scale_factor,
                inner_pos.y as f32 / self.scale_factor,
            );
        }

        #[cfg(target_os = "macos")]
        {
            self._mac_monitor = Some(macos_native::GlobalMouseMonitor::install(
                self.input_tx.clone(),
            ));
        }

        self.tray = Some(TrayController::try_new(
            self.world.coat,
            self.world.dot_mode,
            self.world.params.cat_scale,
            self.config.display.language,
        ));
        #[cfg(target_os = "windows")]
        {
            if let Err(err) = windows_startup::present_then_show(
                |reconfigure| {
                    if reconfigure {
                        renderer.reconfigure_surface();
                    }
                    renderer.present_transparent_frame()
                },
                || window.set_visible(true),
                || windows_native::configure_overlay_window(&window),
            ) {
                self.fatal_error = Some(tr_format!(
                    "无法提交首帧透明画面：{err}",
                    "透明な初期フレームを表示できませんでした：{err}",
                    "Could not present the first transparent frame: {err}"
                ));
                event_loop.exit();
                return;
            }
            windows_native::spawn_rdev_listener(self.input_tx.clone());
        }
        self.renderer = Some(renderer);
        self.window = Some(window);
        self.last_tick = Instant::now();
        info!(
            width = inner.width,
            height = inner.height,
            scale = self.scale_factor,
            "{}",
            tr!(
                "CursorPets 透明置顶穿透窗口已启动",
                "CursorPets のクリックを透過する最前面ウィンドウを表示しました",
                "Opened the always-on-top, click-through CursorPets overlay"
            )
        );
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        // Ignore queued events belonging to a discarded GPU probe window.
        if self.window.as_ref().is_none_or(|win| win.id() != id) {
            return;
        }
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            // AppKit delivers pending geometry events after setFrame. On macOS
            // the current NSScreen geometry is applied together at redraw.
            #[cfg(target_os = "windows")]
            WindowEvent::Moved(new_pos) => {
                self.window_origin_logical = (
                    new_pos.x as f32 / self.scale_factor,
                    new_pos.y as f32 / self.scale_factor,
                );
            }
            #[cfg(target_os = "windows")]
            WindowEvent::Resized(new_size) => {
                if let Some(renderer) = self.renderer.as_mut()
                    && let Err(err) =
                        renderer.resize(new_size.width, new_size.height, self.scale_factor)
                {
                    self.fatal_error = Some(err);
                    event_loop.exit();
                }
            }
            #[cfg(target_os = "windows")]
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                self.scale_factor = scale_factor as f32;
                if let (Some(win), Some(renderer)) = (self.window.as_ref(), self.renderer.as_mut())
                {
                    if let Ok(pos) = win.inner_position() {
                        self.window_origin_logical = (
                            pos.x as f32 / self.scale_factor,
                            pos.y as f32 / self.scale_factor,
                        );
                    }
                    let s = win.inner_size();
                    if let Err(err) = renderer.resize(s.width, s.height, self.scale_factor) {
                        self.fatal_error = Some(err);
                        event_loop.exit();
                        return;
                    }
                    windows_native::configure_overlay_window(win);
                }
            }
            WindowEvent::RedrawRequested => {
                #[cfg(target_os = "windows")]
                if let Some(renderer) = self.renderer.as_ref() {
                    let (width, height) = renderer.viewport_logical();
                    self.world.set_bounds(width, height);
                }
                self.poll_platform_input();
                if let Some(v) = UPDATE_VERSION.lock().unwrap().take() {
                    if let Some(tray) = self.tray.as_ref() {
                        tray.set_update_available(&v);
                    }
                }
                let cmds = self
                    .tray
                    .as_ref()
                    .map(|t| t.poll_commands())
                    .unwrap_or_default();
                for cmd in cmds {
                    match cmd {
                        TrayCommand::OpenSettings => {
                            if let Some(port) = self.settings_port {
                                crate::settings::open_browser(port);
                            }
                        }
                        TrayCommand::ToggleCat => self.user_show = !self.user_show,
                        TrayCommand::SetSound(enabled) => {
                            self.sound.enabled = enabled;
                            self.config.set_sound(enabled, &mut self.config_path);
                            if enabled { self.sound.play(Sfx::Meow); }
                        }
                        TrayCommand::SetVolume(volume) => {
                            self.sound.volume = volume;
                            self.config.set_volume(volume, &mut self.config_path);
                            self.sound.play(Sfx::Meow);
                        }
                        TrayCommand::SetCompanion(companion) => {
                            self.config.set_companion(companion, &mut self.config_path);
                            self.world.params.anchor_offset =
                                if companion { (90.0, 60.0) } else { (0.0, 0.0) };
                        }
                        TrayCommand::Preview(input) => self.world.push_input(input),
                        TrayCommand::CheckUpdate => check_update(),
                        TrayCommand::SetLanguage(language) => {
                            self.config.set_language(language, &mut self.config_path);
                            if let Some(tray) = &self.tray {
                                tray.set_active_language(language, self.world.params.cat_scale);
                            }
                        }
                        TrayCommand::SetScale(scale) => {
                            let active = self.config.set_scale(scale, &mut self.config_path);
                            self.world.set_scale(active);
                            if let Some(tray) = self.tray.as_ref() {
                                tray.set_active_scale(active);
                            }
                        }
                        TrayCommand::SetDotMode(mode) => {
                            self.world.dot_mode = mode;
                            self.config.set_dot_mode(mode, &mut self.config_path);
                            if let Some(tray) = self.tray.as_ref() {
                                tray.set_active_dot_mode(mode);
                            }
                            info!(
                                ?mode,
                                "{}",
                                tr!(
                                    "切换定位圆点模式",
                                    "カーソルマーカーの表示方法を変更しました",
                                    "Changed the cursor marker mode"
                                )
                            );
                        }
                        TrayCommand::SetCoat(coat) => {
                            self.world.coat = coat;
                            if let Some(renderer) = self.renderer.as_mut() {
                                renderer.reload_skin(SkinSource::ProceduralVector);
                            }
                            if let Some(tray) = self.tray.as_ref() {
                                tray.set_active_coat(coat);
                            }
                            info!(
                                coat = coat.id(),
                                "{}",
                                tr!(
                                    "切换猫咪皮肤",
                                    "猫の種類を変更しました",
                                    "Changed the cat’s coat"
                                )
                            );
                        }
                        TrayCommand::ReloadConfig => self.reload_config(),
                        TrayCommand::Quit => {
                            event_loop.exit();
                            return;
                        }
                    }
                }

                while let Ok((key, value)) = self.settings_rx.try_recv() {
                    self.apply_settings_command(&key, &value);
                }

                let now = Instant::now();
                let dt = (now - self.last_tick).as_secs_f32();
                self.last_tick = now;
                self.world.step(dt);

                let snap = self.world.snapshot();
                // Retrigger paw taps on every swing restart, not just on
                // action change, so rapid clicking sounds every time.
                let paw_restart = matches!(
                    snap.action,
                    CatAction::PawLeft | CatAction::PawRight | CatAction::PawBoth
                ) && snap.action_progress < self.last_progress;
                self.last_progress = snap.action_progress;
                if snap.action != self.last_action {
                    match snap.action {
                        CatAction::SpinFall => self.sound.play(Sfx::Fall),
                        CatAction::Meow => self.sound.play(Sfx::Meow),
                        CatAction::Purr360 => self.sound.play(Sfx::Purr),
                        CatAction::Feed => { self.sound.play(Sfx::Meow); self.sound.play(Sfx::Purr); }
                        CatAction::Roll => self.sound.play(Sfx::Roll),
                        _ => {}
                    }
                    self.last_action = snap.action;
                }
                // Sleep purr only after 30s of continuous sleep.
                if snap.action == CatAction::Sleep {
                    let since = *self.sleep_since.get_or_insert_with(std::time::Instant::now);
                    if !self.sleep_purred && since.elapsed().as_secs() >= 30 {
                        self.sound.play(Sfx::Purr);
                        self.sleep_purred = true;
                    }
                } else {
                    self.sleep_since = None;
                    self.sleep_purred = false;
                }
                if let Some(renderer) = self.renderer.as_mut() {
                    match renderer.render(&snap, &self.dot_style, self.world.params.cat_scale) {
                        Ok(()) => {}
                        Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                            // On Windows, Resized already updates dimensions. Rebuild
                            // even when the swapchain was lost at the same size.
                            #[cfg(target_os = "windows")]
                            renderer.reconfigure_surface();
                            #[cfg(target_os = "macos")]
                            if let Some(win) = self.window.as_ref() {
                                let s = win.inner_size();
                                renderer.resize(s.width, s.height, self.scale_factor);
                            }
                        }
                        Err(wgpu::SurfaceError::Timeout) => {}
                        Err(err) => {
                            warn!(%err, "{}", tr!(
                                "渲染帧异常",
                                "フレームを描画できませんでした",
                                "Could not render the frame",
                            ))
                        }
                    }
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let fps = self.config.display.fps_limit.clamp(15, 240) as f64;
        let interval = Duration::from_secs_f64(1.0 / fps);
        let mut next = self.last_tick + interval;
        let now = Instant::now();
        if now >= next
            && let Some(win) = self.window.as_ref()
        {
            win.request_redraw();
            next = now + interval;
        }
        event_loop.set_control_flow(ControlFlow::WaitUntil(next));
    }
}

pub fn run(config: AppConfig, config_path: Option<PathBuf>) -> Result<(), String> {
    let mut builder = EventLoop::builder();
    #[cfg(target_os = "macos")]
    {
        use winit::platform::macos::{ActivationPolicy, EventLoopBuilderExtMacOS};
        builder.with_activation_policy(ActivationPolicy::Accessory);
    }
    let event_loop = builder.build().map_err(|e| {
        tr_format!(
            "创建事件循环失败: {e}",
            "イベントループを作成できませんでした: {e}",
            "Could not create the event loop: {e}"
        )
    })?;
    let mut app = WinMacApp::new(config, config_path);
    event_loop.run_app(&mut app).map_err(|e| {
        tr_format!(
            "运行事件循环失败: {e}",
            "イベントループを実行できませんでした: {e}",
            "Could not run the event loop: {e}"
        )
    })?;
    match app.fatal_error {
        Some(err) => Err(err),
        None => Ok(()),
    }
}

#[cfg(target_os = "windows")]
mod windows_native {
    use crate::platform::mouse::{self, Buttons, NOTCH};
    use cat_core::{GlobalInput, MouseButton, tr};
    use crossbeam_channel::Sender;
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use tracing::{info, warn};
    use windows_sys::Win32::{
        Foundation::{HWND, POINT},
        UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_CONTROL},
        UI::WindowsAndMessaging::{
            GWL_EXSTYLE, GetCursorPos, GetWindowLongPtrW, HWND_TOPMOST, SWP_FRAMECHANGED,
            SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SetWindowLongPtrW, SetWindowPos,
            WS_EX_APPWINDOW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
            WS_EX_TRANSPARENT,
        },
    };
    use winit::window::Window;

    /// 设置 WS_EX_TOOLWINDOW（隐藏任务栏和 Alt-Tab）与 WS_EX_TRANSPARENT | WS_EX_LAYERED（穿透）
    pub fn configure_overlay_window(window: &Window) {
        let Ok(handle) = window.window_handle() else {
            return;
        };
        let RawWindowHandle::Win32(win32) = handle.as_raw() else {
            return;
        };
        let hwnd = win32.hwnd.get() as HWND;
        unsafe {
            let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            let next = (ex & !(WS_EX_APPWINDOW as isize))
                | (WS_EX_TOOLWINDOW
                    | WS_EX_LAYERED
                    | WS_EX_TRANSPARENT
                    | WS_EX_TOPMOST
                    | WS_EX_NOACTIVATE) as isize;
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, next);
            SetWindowPos(
                hwnd,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            );
        }
        info!(
            "{}",
            tr!(
                "Windows 扩展样式已设置（WS_EX_TOOLWINDOW + 置顶穿透）",
                "Windows の拡張スタイルを設定しました（WS_EX_TOOLWINDOW、最前面表示、クリック透過）",
                "Applied Windows extended styles (WS_EX_TOOLWINDOW, always on top, click-through)"
            )
        );
    }

    pub fn query_cursor_physical() -> Option<(f32, f32)> {
        let mut pt = POINT { x: 0, y: 0 };
        let ok = unsafe { GetCursorPos(&mut pt) };
        (ok != 0).then_some((pt.x as f32, pt.y as f32))
    }

    fn ctrl_pressed() -> bool {
        unsafe { GetAsyncKeyState(i32::from(VK_CONTROL)) < 0 }
    }

    pub fn spawn_rdev_listener(tx: Sender<GlobalInput>) {
        std::thread::Builder::new()
            .name("cat-rdev-win".into())
            .spawn(move || {
                let buttons = Buttons::default();
                let res = rdev::listen(move |event| match event.event_type {
                    rdev::EventType::MouseMove { x, y } => {
                        let _ = tx.send(GlobalInput::PointerMove {
                            x: x as f32,
                            y: y as f32,
                        });
                    }
                    rdev::EventType::ButtonPress(b) => {
                        if let Some(btn) = map_button(b) {
                            if let Some((x, y)) = query_cursor_physical() {
                                let _ = tx.send(GlobalInput::PointerMove { x, y });
                            }
                            let _ = tx.send(buttons.event(btn, true, ctrl_pressed()));
                        }
                    }
                    rdev::EventType::ButtonRelease(b) => {
                        if let Some(btn) = map_button(b) {
                            let _ = tx.send(buttons.event(btn, false, false));
                        }
                    }
                    rdev::EventType::Wheel { delta_x, delta_y } => {
                        if let Some(input) = mouse::wheel(
                            delta_x as f32 * NOTCH,
                            delta_y as f32 * NOTCH,
                            ctrl_pressed(),
                        ) {
                            let _ = tx.send(input);
                        }
                    }
                    rdev::EventType::KeyPress(rdev::Key::F9) => {
                        let _ = tx.send(GlobalInput::Feed);
                    }
                    _ => {}
                });
                if let Err(err) = res {
                    warn!(
                        ?err,
                        "{}",
                        tr!(
                            "rdev::listen 退出，已保留 GetCursorPos 光标同步",
                            "rdev::listen が終了しました。GetCursorPos でカーソルの追跡を続けます",
                            "rdev::listen stopped. Cursor tracking continues with GetCursorPos"
                        )
                    );
                }
            })
            .ok();
    }

    fn map_button(b: rdev::Button) -> Option<MouseButton> {
        match b {
            rdev::Button::Left => Some(MouseButton::Left),
            rdev::Button::Right => Some(MouseButton::Right),
            rdev::Button::Middle => Some(MouseButton::Middle),
            _ => None,
        }
    }

    #[test]
    fn only_the_three_primary_windows_buttons_are_mapped() {
        assert_eq!(map_button(rdev::Button::Left), Some(MouseButton::Left));
        assert_eq!(map_button(rdev::Button::Right), Some(MouseButton::Right));
        assert_eq!(map_button(rdev::Button::Middle), Some(MouseButton::Middle));
        assert_eq!(map_button(rdev::Button::Unknown(1)), None);
        assert_eq!(map_button(rdev::Button::Unknown(2)), None);
    }
}

#[cfg(target_os = "macos")]
mod macos_native {
    use crate::platform::mouse::{self, Buttons};
    use std::ptr::NonNull;

    use block2::RcBlock;
    use cat_core::{GlobalInput, MouseButton, tr};
    use crossbeam_channel::Sender;
    use objc2::rc::Retained;
    use objc2::runtime::AnyObject;
    use objc2_app_kit::{
        NSColor, NSEvent, NSEventMask, NSEventModifierFlags, NSEventType, NSScreen, NSView,
        NSWindow, NSWindowCollectionBehavior,
    };
    use objc2_foundation::MainThreadMarker;
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use tracing::info;
    use winit::window::Window;

    fn ns_window(window: &Window) -> Option<Retained<NSWindow>> {
        let handle = window.window_handle().ok()?;
        let RawWindowHandle::AppKit(appkit) = handle.as_raw() else {
            return None;
        };
        // SAFETY: winit owns the NSView for the lifetime of this handle.
        // Both callers run in the main-thread event loop.
        let view = unsafe { &*appkit.ns_view.cast::<NSView>().as_ptr() };
        view.window()
    }

    pub fn fit_overlay(window: &Window, frame: objc2_foundation::NSRect) {
        if let Some(window) = ns_window(window)
            && window.frame() != frame
        {
            window.setFrame_display(frame, false);
        }
    }

    /// 配置 macOS NSWindow 跨所有 Space 与全屏应用置顶、完全透明、忽略鼠标事件
    pub fn configure_overlay_window(window: &Window) {
        if let Some(ns_window) = ns_window(window) {
            ns_window.setOpaque(false);
            ns_window.setBackgroundColor(Some(&NSColor::clearColor()));
            ns_window.setHasShadow(false);
            ns_window.setIgnoresMouseEvents(true);
            ns_window.setLevel(1000);
            ns_window.setCollectionBehavior(
                NSWindowCollectionBehavior::CanJoinAllSpaces
                    | NSWindowCollectionBehavior::FullScreenAuxiliary
                    | NSWindowCollectionBehavior::Stationary
                    | NSWindowCollectionBehavior::IgnoresCycle,
            );
            info!(
                "{}",
                tr!(
                    "macOS NSWindow 已启用跨 Space / 全屏置顶与完全鼠标穿透",
                    "macOS の全デスクトップとフルスクリーンで NSWindow の最前面表示とクリック透過を有効にしました",
                    "Enabled an always-on-top, click-through NSWindow across macOS Spaces and full-screen apps"
                )
            );
        }
    }

    /// 通过 AppKit NSEvent::mouseLocation 查询全局光标逻辑坐标（无需辅助功能权限即可零漂移对齐）
    pub fn query_cursor_top_left_logical() -> Option<(f32, f32)> {
        top_left(NSEvent::mouseLocation())
    }

    fn top_left(loc: objc2_foundation::NSPoint) -> Option<(f32, f32)> {
        let mtm = MainThreadMarker::new()?;
        let screens = NSScreen::screens(mtm);
        let primary = screens.firstObject()?;
        let primary_height = primary.frame().size.height;
        let x = loc.x as f32;
        let y = (primary_height - loc.y) as f32;
        Some((x, y))
    }

    fn physical_button(kind: NSEventType, number: isize) -> Option<(MouseButton, bool)> {
        match kind {
            NSEventType::LeftMouseDown => Some((MouseButton::Left, true)),
            NSEventType::LeftMouseUp => Some((MouseButton::Left, false)),
            NSEventType::RightMouseDown => Some((MouseButton::Right, true)),
            NSEventType::RightMouseUp => Some((MouseButton::Right, false)),
            NSEventType::OtherMouseDown if number == 2 => Some((MouseButton::Middle, true)),
            NSEventType::OtherMouseUp if number == 2 => Some((MouseButton::Middle, false)),
            _ => None,
        }
    }

    fn wheel(dx: f32, dy: f32, precise: bool, ctrl: bool) -> Option<GlobalInput> {
        // AppKit 横向增量向左为正。触控板直接给出点数，普通滚轮给出行数。
        let unit = if precise { 1.0 } else { 16.0 };
        mouse::wheel(-dx * unit, dy * unit, ctrl)
    }

    fn forward(event: &NSEvent, buttons: &Buttons, tx: &Sender<GlobalInput>) {
        let kind = event.r#type();
        let ctrl = event
            .modifierFlags()
            .contains(NSEventModifierFlags::Control);
        if kind == NSEventType::ScrollWheel {
            if let Some(input) = wheel(
                event.scrollingDeltaX() as f32,
                event.scrollingDeltaY() as f32,
                event.hasPreciseScrollingDeltas(),
                ctrl,
            ) {
                let _ = tx.send(input);
            }
        } else if let Some((button, down)) = physical_button(kind, event.buttonNumber()) {
            // 使用事件发生时的坐标，避免快速点击、拖动结束时取到下一帧的位置。
            let mut loc = event.locationInWindow();
            if let Some(mtm) = MainThreadMarker::new()
                && let Some(window) = event.window(mtm)
            {
                loc = window.convertPointToScreen(loc);
            }
            if let Some((x, y)) = top_left(loc) {
                let _ = tx.send(GlobalInput::PointerMove { x, y });
            }
            let _ = tx.send(buttons.event(button, down, ctrl));
        }
    }

    /// 使用 AppKit 主线程全局鼠标监听器捕获左/右/中键与滚轮（避免 rdev 在 macOS 后台线程触碰键盘 TSM 崩溃）
    pub struct GlobalMouseMonitor {
        token: Option<Retained<AnyObject>>,
    }

    impl GlobalMouseMonitor {
        pub fn install(tx: Sender<GlobalInput>) -> Self {
            let mask = NSEventMask::LeftMouseDown
                | NSEventMask::LeftMouseUp
                | NSEventMask::RightMouseDown
                | NSEventMask::RightMouseUp
                | NSEventMask::OtherMouseDown
                | NSEventMask::OtherMouseUp
                | NSEventMask::ScrollWheel;

            let buttons = Buttons::default();
            let block = RcBlock::new(move |event_ptr: NonNull<NSEvent>| {
                let event = unsafe { event_ptr.as_ref() };
                forward(event, &buttons, &tx);
            });

            let token = NSEvent::addGlobalMonitorForEventsMatchingMask_handler(mask, &block);
            if token.is_some() {
                info!(
                    "{}",
                    tr!(
                        "macOS 全局鼠标点击与滚轮监听已注册",
                        "macOS でグローバルなマウスクリックとスクロールの監視を開始しました",
                        "Registered global mouse click and scroll events on macOS"
                    )
                );
            }
            Self { token }
        }
    }

    impl Drop for GlobalMouseMonitor {
        fn drop(&mut self) {
            if let Some(token) = self.token.take() {
                unsafe {
                    NSEvent::removeMonitor(&token);
                }
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        use cat_core::{CatAction, CatWorld};
        use cat_render::rig::ProceduralCatRig;
        use objc2_core_graphics::{
            CGEvent, CGEventFlags, CGEventType, CGMouseButton, CGScrollEventUnit,
        };

        // CGEvent 保留了 OtherMouse 的真实键号。事件只在进程内转成 NSEvent，
        // 经实际监听回调、控制器和骨骼渲染器回放，不向桌面发出鼠标操作。
        #[test]
        fn appkit_button_events_reach_the_correct_paw_and_impact_frame() {
            let mut raised = Vec::new();
            for (button, ctrl, action, hit) in [
                (0, false, CatAction::PawLeft, 11),
                (1, false, CatAction::PawRight, 11),
                (2, false, CatAction::PawBoth, 13),
                (0, true, CatAction::PawRight, 11),
                (3, false, CatAction::Idle, 0),
                (4, false, CatAction::Idle, 0),
            ] {
                let (tx, rx) = crossbeam_channel::unbounded();
                let buttons = Buttons::default();
                let kinds = match button {
                    0 => [CGEventType::LeftMouseDown, CGEventType::LeftMouseUp],
                    1 => [CGEventType::RightMouseDown, CGEventType::RightMouseUp],
                    _ => [CGEventType::OtherMouseDown, CGEventType::OtherMouseUp],
                };
                for (i, kind) in kinds.into_iter().enumerate() {
                    let event = CGEvent::new_mouse_event(
                        None,
                        kind,
                        objc2_foundation::NSPoint::new(300., 300.),
                        CGMouseButton(button),
                    )
                    .unwrap();
                    CGEvent::set_flags(
                        Some(&event),
                        if i == 0 && ctrl {
                            CGEventFlags::MaskControl
                        } else {
                            CGEventFlags::empty()
                        },
                    );
                    forward(&NSEvent::eventWithCGEvent(&event).unwrap(), &buttons, &tx);
                }
                let mut world = CatWorld::new(Default::default());
                world.push_input(GlobalInput::PointerMove { x: 300., y: 300. });
                let mut rig = ProceduralCatRig::new();
                rig.render_frame(&world.snapshot());
                for input in rx.try_iter() {
                    world.push_input(input);
                }
                assert_eq!(
                    world.snapshot().action,
                    action,
                    "button {button}, ctrl {ctrl}"
                );
                if hit == 0 {
                    continue;
                }
                for frame in 1..=hit {
                    world.step(1. / 60.);
                    let state = world.snapshot();
                    assert_eq!(state.click_ripple.is_some(), frame == hit);
                    let image = rig.render_frame(&state);
                    if frame == 7 {
                        raised.push(image.to_vec());
                    }
                }
            }
            assert!(raised[0] != raised[1] && raised[0] != raised[2] && raised[1] != raised[2]);
            assert!(raised[1] == raised[3], "Ctrl+左键应和右键显示同一帧");
        }

        #[test]
        fn appkit_scroll_reverses_the_roll_and_excludes_zoom() {
            let (tx, rx) = crossbeam_channel::unbounded();
            let buttons = Buttons::default();
            for (dx, dy, ctrl, expected) in
                [(0, 90, false, -1.), (-90, 1, false, 1.), (0, 90, true, 0.)]
            {
                let e =
                    CGEvent::new_scroll_wheel_event2(None, CGScrollEventUnit::Pixel, 2, dy, dx, 0)
                        .unwrap();
                CGEvent::set_flags(
                    Some(&e),
                    if ctrl {
                        CGEventFlags::MaskControl
                    } else {
                        CGEventFlags::empty()
                    },
                );
                forward(&NSEvent::eventWithCGEvent(&e).unwrap(), &buttons, &tx);
                let mut world = CatWorld::new(Default::default());
                world.push_input(GlobalInput::PointerMove { x: 300., y: 300. });
                for input in rx.try_iter() {
                    world.push_input(input);
                }
                world.step(1. / 60.);
                assert_eq!(world.snapshot().roll_direction, expected);
            }
        }

        #[test]
        fn appkit_wheel_normalizes_direction_and_line_units() {
            assert_eq!(
                wheel(-1.0, 2.0, false, false),
                Some(GlobalInput::Scroll {
                    delta_x: 16.0,
                    delta_y: 32.0
                })
            );
            assert_eq!(
                wheel(1.0, -2.0, true, false),
                Some(GlobalInput::Scroll {
                    delta_x: -1.0,
                    delta_y: -2.0
                })
            );
            assert_eq!(wheel(0.0, 4.0, true, true), None);
        }
    }
}

/// 一键更新:查 GitHub Releases 最新版,下载 zip 替换 exe 后重启。
fn check_update() {
    std::thread::spawn(|| {
        let script = r#"
$ErrorActionPreference='SilentlyContinue'
$rel = Invoke-RestMethod -Uri 'https://api.github.com/repos/wellpan891014-UI/cursorpets/releases/latest' -Headers @{'User-Agent'='CursorPets'}
if (-not $rel) { [System.Windows.Forms.MessageBox]::Show('检查更新失败，请检查网络。','CursorPets'); exit }
$latest = $rel.tag_name.TrimStart('v')
$current = '1.3.0'
if ([version]$latest -le [version]$current) {
  Add-Type -AssemblyName System.Windows.Forms
  [System.Windows.Forms.MessageBox]::Show('已经是最新版本 v'+$current,'CursorPets'); exit
}
$asset = $rel.assets | Where-Object { $_.name -like '*.zip' } | Select-Object -First 1
if (-not $asset) { exit }
$dir = Split-Path (Get-Process -Id $PID).Path
$exeDir = [System.IO.Path]::GetDirectoryName([System.Diagnostics.Process]::GetCurrentProcess().MainModule.FileName)
$zip = Join-Path $env:TEMP 'CursorPets-update.zip'
Invoke-WebRequest -Uri $asset.browser_download_url -OutFile $zip
$tmp = Join-Path $env:TEMP 'CursorPets-update'
Expand-Archive -Path $zip -DestinationPath $tmp -Force
$newExe = Get-ChildItem -Path $tmp -Recurse -Filter 'CursorPets.exe' | Select-Object -First 1
if ($newExe) {
  $bat = Join-Path $env:TEMP 'cursorpets-update.bat'
  "@echo off`r`ntimeout /t 2 /nobreak >nul`r`ncopy /y `"$($newExe.FullName)`" `"$exeDir\CursorPets.exe`"`r`nstart `"`" `"$exeDir\CursorPets.exe`"`r`n" | Out-File -Encoding ascii $bat
  Start-Process $bat -WindowStyle Hidden
  Get-Process CursorPets | Stop-Process -Force
}
"#;
        let _ = std::process::Command::new("powershell")
            .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", script])
            .spawn();
    });
}
