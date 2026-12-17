#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
mod assets;
mod render;
mod subtitles;

use assets::Assets;
use fnaf_rust::presentation::{MonitorTransition, TitleVisual};
use fnaf_rust::simulation::{Event, Game, Killer, Status};
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[cfg(custom_window_icon)]
fn window_icon() -> macroquad::miniquad::conf::Icon {
    macroquad::miniquad::conf::Icon {
        small: *include_bytes!("../art/armored-bear-16.rgba"),
        medium: *include_bytes!("../art/armored-bear-32.rgba"),
        big: *include_bytes!("../art/armored-bear-64.rgba"),
    }
}

fn window_conf() -> Conf {
    Conf {
        window_title: "FNAF Rust".into(),
        window_width: 1280,
        window_height: 720,
        window_resizable: true,
        high_dpi: true,
        #[cfg(custom_window_icon)]
        icon: Some(window_icon()),
        platform: macroquad::miniquad::conf::Platform {
            swap_interval: Some(1),
            ..Default::default()
        },
        ..Default::default()
    }
}

#[cfg(windows)]
mod frame_pace {
    use std::ffi::c_void;
    use std::time::Duration;

    const CREATE_WAITABLE_TIMER_HIGH_RESOLUTION: u32 = 0x0000_0002;
    const TIMER_ALL_ACCESS: u32 = 0x001F_0003;

    #[link(name = "kernel32")]
    extern "system" {
        fn CreateWaitableTimerExW(
            lp_timer_attributes: *const c_void,
            lp_timer_name: *const u16,
            dw_flags: u32,
            dw_desired_access: u32,
        ) -> *mut c_void;
        fn SetWaitableTimer(
            h_timer: *mut c_void,
            lp_due_time: *const i64,
            l_period: i32,
            pfn_completion_routine: *const c_void,
            lp_arg_to_completion_routine: *const c_void,
            f_resume: i32,
        ) -> i32;
        fn WaitForSingleObject(h_handle: *mut c_void, dw_milliseconds: u32) -> u32;
        fn CloseHandle(h_object: *mut c_void) -> i32;
    }

    pub struct HighResTimer(*mut c_void);

    impl HighResTimer {
        pub fn new() -> Self {
            let handle = unsafe {
                CreateWaitableTimerExW(
                    std::ptr::null(),
                    std::ptr::null(),
                    CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,
                    TIMER_ALL_ACCESS,
                )
            };
            Self(handle)
        }

        pub fn sleep(&self, dur: Duration) {
            if dur.is_zero() {
                return;
            }
            if !self.0.is_null() {
                let due: i64 = -((dur.as_nanos() / 100).max(1) as i64);
                unsafe {
                    if SetWaitableTimer(self.0, &due, 0, std::ptr::null(), std::ptr::null(), 0) != 0
                    {
                        WaitForSingleObject(self.0, 0xFFFF_FFFF);
                        return;
                    }
                }
            }
            std::thread::sleep(dur);
        }
    }

    impl Drop for HighResTimer {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe {
                    CloseHandle(self.0);
                }
            }
        }
    }
}

#[cfg(not(windows))]
mod frame_pace {
    use std::time::Duration;

    pub struct HighResTimer;

    impl HighResTimer {
        pub fn new() -> Self {
            Self
        }

        pub fn sleep(&self, dur: Duration) {
            if !dur.is_zero() {
                std::thread::sleep(dur);
            }
        }
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
enum Screen {
    Warning,
    Title,
    Ad,
    Card,
    Play,
    Win,
    Died,
    GameOver,
    Ending,
    Custom,
    Options,
    CreepyStart,
    CreepyEnd,
}
fn default_true() -> bool {
    true
}
#[derive(Serialize, Deserialize)]
#[serde(default)]
struct Progress {
    level: u8,
    unlocked: u8,
    #[serde(default = "default_true")]
    subtitles: bool,
    dub_ptbr: bool,
}
impl Default for Progress {
    fn default() -> Self {
        Self {
            level: 1,
            unlocked: 1,
            subtitles: true,
            dub_ptbr: false,
        }
    }
}
impl Progress {
    fn load(path: &PathBuf) -> Self {
        std::fs::read(path)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .map(|mut p: Self| {
                p.level = p.level.clamp(1, 5);
                p.unlocked = p.unlocked.clamp(1, 8);
                p
            })
            .unwrap_or_default()
    }
    fn save(&self, path: &PathBuf) {
        if let Ok(b) = serde_json::to_vec_pretty(self) {
            let tmp = path.with_extension("json.tmp");
            if std::fs::write(&tmp, b).is_ok() {
                if let Err(e) = std::fs::rename(&tmp, path) {
                    eprintln!("Save: {e}");
                }
            }
        }
    }
}
fn asset_root() -> PathBuf {
    if let Some(root) = std::env::args().skip_while(|a| a != "--assets").nth(1) {
        return root.into();
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            return dir.join("assets");
        }
    }
    PathBuf::from("assets")
}
fn camera(target: Option<RenderTarget>) -> Camera2D {
    Camera2D {
        render_target: target,
        ..Camera2D::from_display_rect(Rect::new(0., 0., 1280., 720.))
    }
}
fn inside(p: Vec2, x: f32, y: f32, w: f32, h: f32) -> bool {
    Rect::new(x, y, w, h).contains(p)
}
fn center(text: &str, y: f32, size: f32) {
    let m = measure_text(text, None, size as u16, 1.);
    draw_text(text, 640. - m.width / 2., y, size, WHITE);
}
fn wrap_two_lines_with<F>(text: &str, max_width: f32, measure: F) -> (String, Option<String>)
where
    F: Fn(&str) -> f32,
{
    let trimmed = text.trim();
    if measure(trimmed) <= max_width {
        return (trimmed.to_string(), None);
    }
    let words: Vec<&str> = trimmed.split_whitespace().collect();
    if words.len() <= 1 {
        return (trimmed.to_string(), None);
    }
    let mut best_split = 1usize;
    let mut best_max = f32::INFINITY;
    for i in 1..words.len() {
        let l1 = words[..i].join(" ");
        let l2 = words[i..].join(" ");
        let w = measure(&l1).max(measure(&l2));
        if w < best_max {
            best_max = w;
            best_split = i;
        }
    }
    (
        words[..best_split].join(" "),
        Some(words[best_split..].join(" ")),
    )
}
fn load_ui_font() -> Option<Font> {
    for path in [
        r"C:\Windows\Fonts\segoeui.ttf",
        r"C:\Windows\Fonts\arial.ttf",
        r"C:\Windows\Fonts\consola.ttf",
    ] {
        if let Ok(bytes) = std::fs::read(path) {
            if let Ok(font) = load_ttf_font_from_bytes(&bytes) {
                return Some(font);
            }
        }
    }
    None
}
fn phone_sample(night: u8, dub_ptbr: bool) -> &'static str {
    let idx = night.clamp(1, 5) as usize - 1;
    if dub_ptbr {
        [
            "dub-ptbr/voiceover1c.flac",
            "dub-ptbr/voiceover2a.flac",
            "dub-ptbr/voiceover3.flac",
            "dub-ptbr/voiceover4.flac",
            "dub-ptbr/voiceover5.flac",
        ][idx]
    } else {
        [
            "voiceover1c",
            "voiceover2a",
            "voiceover3",
            "voiceover4",
            "voiceover5",
        ][idx]
    }
}
fn draw_subtitle_box(text: &str, monitor: bool, font: Option<&Font>) {
    let font_size = 22u16;
    let max_width = if monitor { 520. } else { 560. };
    let center_x = if monitor { 435. } else { 640. };
    let bottom_y = if monitor { 624. } else { 630. };
    let (line1, line2) = wrap_two_lines_with(text, max_width, |s| {
        measure_text(s, font, font_size, 1.).width
    });
    let m1 = measure_text(&line1, font, font_size, 1.);
    let m2 = line2
        .as_deref()
        .map(|s| measure_text(s, font, font_size, 1.));
    let text_w = m1.width.max(m2.as_ref().map(|m| m.width).unwrap_or(0.));
    let line_h = 26f32;
    let lines = if line2.is_some() { 2. } else { 1. };
    let pad_x = 16f32;
    let pad_y = 8f32;
    let box_w = text_w + pad_x * 2.;
    let box_h = lines * line_h + pad_y * 2.;
    let box_x = center_x - box_w / 2.;
    let box_y = bottom_y - box_h;
    draw_rectangle(box_x, box_y, box_w, box_h, Color::new(0., 0., 0., 0.78));
    draw_rectangle_lines(box_x, box_y, box_w, box_h, 1., Color::new(1., 1., 1., 0.22));
    let baseline1 = box_y + pad_y + m1.offset_y + 2.;
    let params = TextParams {
        font,
        font_size,
        color: WHITE,
        ..Default::default()
    };
    draw_text_ex(&line1, center_x - m1.width / 2., baseline1, params.clone());
    if let (Some(l2), Some(m2)) = (line2.as_deref(), m2) {
        draw_text_ex(
            l2,
            center_x - m2.width / 2.,
            baseline1 + line_h,
            params,
        );
    }
}
#[cfg(windows)]
fn is_halloween() -> bool {
    #[repr(C)]
    struct SystemTime {
        year: u16,
        month: u16,
        day_of_week: u16,
        day: u16,
        hour: u16,
        minute: u16,
        second: u16,
        milliseconds: u16,
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetLocalTime(lp_system_time: *mut SystemTime);
    }
    let mut st = std::mem::MaybeUninit::<SystemTime>::uninit();
    unsafe {
        GetLocalTime(st.as_mut_ptr());
        let st = st.assume_init();
        st.month == 10 && st.day == 31
    }
}
#[cfg(not(windows))]
fn is_halloween() -> bool {
    false
}
fn on_screen(screen: Screen, prev: Screen, a: &Assets) {
    if matches!(screen, Screen::Ad | Screen::Custom | Screen::Options) {
        return;
    }
    if screen == Screen::Title && prev == Screen::Options {
        a.play_channel("blip3", 3, 100, false);
        return;
    }
    a.stop_all();
    match screen {
        Screen::Title => {
            a.play_channel("static2", 1, 100, false);
            a.play_channel("darkness music", 2, 100, true);
            a.play_channel("blip3", 3, 100, false);
        }
        Screen::Card => a.play_channel("blip3", 1, 100, false),
        Screen::Died => a.play_channel("static", 1, 100, false),
        Screen::Win => a.play_channel("chimes 2", 1, 100, false),
        Screen::Ending => a.play_channel("music box", 1, 100, true),
        Screen::CreepyEnd => a.play_channel("XSCREAM2", 29, 100, false),
        _ => {}
    }
}

fn fade_in(screen: Screen) -> f64 {
    match screen {
        Screen::Warning | Screen::Win | Screen::GameOver => 1.01,
        Screen::Ad | Screen::Ending => 2.,
        Screen::Custom => 0.56,
        _ => 0.,
    }
}
fn fade_out(screen: Screen) -> f64 {
    match screen {
        Screen::Warning | Screen::Card => 1.01,
        Screen::Win => 0.9,
        Screen::Ad | Screen::Ending => 2.,
        _ => 0.,
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    let smoke = args.iter().any(|a| a == "--smoke-test");
    let muted = args.iter().any(|a| a == "--mute");
    let golden_test = args.iter().any(|a| a == "--golden-exit-test");
    if args.iter().any(|a| a == "--licenses") {
        let folder = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()))
            .unwrap_or_default();
        let _ = std::fs::write(
            folder.join("THIRD_PARTY_NOTICES.md"),
            include_str!("../THIRD_PARTY_NOTICES.md"),
        );
        return;
    }
    let root = asset_root();
    let opened = if args.iter().any(|a| a == "--assets") {
        Assets::open(&root)
    } else {
        Assets::embedded(&root)
    };
    let mut assets = match opened {
        Ok(a) => a,
        Err(err) => loop {
            clear_background(BLACK);
            draw_text("Missing game assets", 30., 70., 36., WHITE);
            draw_text(&err, 30., 120., 18., WHITE);
            draw_text(
                "Run tools/prepare_assets.py, then start again. ESC closes.",
                30.,
                170.,
                22.,
                WHITE,
            );
            if is_key_pressed(KeyCode::Escape) {
                return;
            }
            next_frame().await;
        },
    };
    if muted {
        assets.toggle_audio();
    }
    if !muted {
        assets.load_audio().await;
        if smoke && assets.loaded_audio_count() != assets.manifest.sounds.len() {
            std::process::exit(2);
        }
    }
    let save_path = root.parent().unwrap_or(&root).join("save.json");
    let mut progress = Progress::load(&save_path);
    let mut voices = [false; 5];
    let halloween = is_halloween();
    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(1);
    let mut title_visual = TitleVisual::new(seed as u16);
    let mut game = Game::new(1, seed, [0; 4]);
    let mut custom = [1u8, 3, 3, 1];
    let mut selected = 0usize;
    let mut opt_selected = 0usize;
    let mut custom_selected = 0usize;
    let mut custom_show_selection = false;
    let mut screen = Screen::Warning;
    if golden_test {
        screen = Screen::Play;
        game = Game::new(7, 1, [1, 9, 8, 7]);
    }
    let mut phase = 0.;
    let mut fade_in_elapsed = 0.;
    let mut t = 0.;
    let mut pan = 0f32;
    let mut paused = false;
    let mut fullscreen = false;
    let mut show_help = false;
    let mut flip_elapsed = 1f64;
    let mut flipping_up = false;
    let mut camera_flash = 1f64;
    let mut old_monitor = false;
    let mut transition = MonitorTransition::default();
    let mut old_camera = 1;
    let mut phone_started = false;
    let mut phone_muted = false;
    let mut phone_elapsed = 0f64;
    let mut toast: Option<(&'static str, f64)> = None;
    let mut flip_armed = true;
    let mut click_cooldown = 0f64;
    let mut delete_hold = 0f64;
    let mut delete_fired = false;
    let mut title_confirm: Option<(usize, f64)> = None;
    let mut gameover_next_roll = 1.0f64;
    let mut gameover_roll = 0u32;
    let mut win_cheered = false;
    let mut win_saved = false;
    let mut frames = 0u32;
    let mut pending_fade: Option<(Screen, f64)> = None;
    let target = render_target(1280, 720);
    target.texture.set_filter(FilterMode::Linear);
    let scene_target = render_target(1280, 720);
    scene_target.texture.set_filter(FilterMode::Linear);
    let perspective_material = render::create_perspective_material();
    let ui_font = load_ui_font();
    let frame_timer = frame_pace::HighResTimer::new();
    let frame_budget = std::time::Duration::from_nanos(16_666_667);
    let mut next_frame_at = std::time::Instant::now() + frame_budget;
    let smoke_names = [
        "title",
        "office",
        "camera",
        "custom",
        "scare",
        "powerout",
        "night",
        "ending",
        "cam1a",
        "cam1b",
        "cam1c",
        "cam2a",
        "cam2b",
        "cam3",
        "cam4a",
        "cam4b",
        "cam5",
        "cam6",
        "cam7",
        "left-door",
        "right-door",
        "left-light",
        "right-light",
        "hallucination",
        "golden",
        "powerout-static",
    ];
    let smoke_dir = root.parent().unwrap_or(&root).join("analysis/screenshots");
    if smoke {
        let _ = std::fs::create_dir_all(&smoke_dir);
    }
    loop {
        let dt = if smoke {
            1. / 60.
        } else {
            (get_frame_time() as f64).min(0.1)
        };
        t += dt;
        if !paused && !show_help {
            assets.update_audio(dt);
        }
        assets.begin_frame();
        let scale = (screen_width() / 1280.).min(screen_height() / 720.);
        let offset = vec2(
            (screen_width() - 1280. * scale) / 2.,
            (screen_height() - 720. * scale) / 2.,
        );
        let (mx, my) = mouse_position();
        let mouse = (vec2(mx, my) - offset) / scale;
        let click = is_mouse_button_pressed(MouseButton::Left);
        let enter = is_key_pressed(KeyCode::Enter);
        let mut next = None;
        if let Some((destination, time)) = pending_fade.as_mut() {
            *time += dt;
            if *time >= fade_out(screen) {
                next = Some(*destination);
            }
        }
        if is_key_pressed(KeyCode::F11) {
            fullscreen = !fullscreen;
            set_fullscreen(fullscreen);
        }
        if is_key_pressed(KeyCode::F1) {
            show_help = !show_help;
        }
        if is_key_pressed(KeyCode::M) {
            assets.toggle_audio();
        }
        if !smoke && is_key_pressed(KeyCode::L) {
            progress.subtitles = !progress.subtitles;
            progress.save(&save_path);
            toast = Some((
                if progress.subtitles {
                    "PT-BR Subtitles: ON"
                } else {
                    "PT-BR Subtitles: OFF"
                },
                2.0,
            ));
        }
        if !smoke && is_key_pressed(KeyCode::P) {
            progress.dub_ptbr = !progress.dub_ptbr;
            progress.save(&save_path);
            if screen == Screen::Play
                && phone_started
                && !phone_muted
                && game.night <= 5
                && assets.channel_playing(19)
            {
                let vol = if game.monitor { 50 } else { 100 };
                assets.play_channel_at(
                    phone_sample(game.night, progress.dub_ptbr),
                    19,
                    vol,
                    phone_elapsed,
                );
            }
            toast = Some((
                if progress.dub_ptbr {
                    "PT-BR Phone Voice: ON"
                } else {
                    "PT-BR Phone Voice: OFF"
                },
                2.0,
            ));
        }
        if let Some((_, remaining)) = toast.as_mut() {
            *remaining -= dt;
            if *remaining <= 0. {
                toast = None;
            }
        }
        if is_key_pressed(KeyCode::Escape) {
            if matches!(screen, Screen::Title | Screen::Warning) {
                break;
            }
            if screen == Screen::Play {
                paused = !paused;
            } else if screen == Screen::Ad {
                next = Some(Screen::Card);
            } else {
                next = Some(Screen::Title);
            }
        }
        assets.set_paused(paused || show_help);
        let fade_in_done = smoke || fade_in_elapsed >= fade_in(screen);
        if !paused && !show_help {
            if matches!(screen, Screen::Title | Screen::Options) {
                title_visual.tick(dt);
            }
            if !fade_in_done {
                fade_in_elapsed += dt;
            } else {
                phase += dt;
            }
        }
        if smoke {
            if frames.is_multiple_of(8) {
                game = Game::new(1, 1, [0; 4]);
                game.drain_events();
            }
            match frames / 8 {
                0 => screen = Screen::Title,
                1 => {
                    screen = Screen::Play;
                    game.monitor = false;
                    game.lights = [false; 2];
                }
                2 => {
                    screen = Screen::Play;
                    game.monitor = true;
                    game.camera = 1;
                }
                3 => screen = Screen::Custom,
                4 => {
                    screen = Screen::Play;
                    game.status = Status::Jumpscare;
                    game.jumpscare = Some(fnaf_rust::simulation::Killer::Bonnie);
                    game.state_time = 0.2;
                }
                5 => {
                    screen = Screen::Play;
                    game.status = Status::PowerOut;
                    game.power_phase = 1;
                    game.power_face_lit = true;
                    game.monitor = false;
                }
                6 => screen = Screen::Card,
                7 => screen = Screen::Ending,
                i if (8..=18).contains(&i) => {
                    screen = Screen::Play;
                    game.monitor = true;
                    game.camera = render::CAMERAS[(i - 8) as usize].0;
                }
                19 => {
                    screen = Screen::Play;
                    pan = 0.;
                    game.doors[0] = true;
                }
                20 => {
                    screen = Screen::Play;
                    pan = 320.;
                    game.doors[1] = true;
                }
                21 => {
                    screen = Screen::Play;
                    pan = 0.;
                    game.lights[0] = true;
                    game.rooms[1] = 100;
                }
                22 => {
                    screen = Screen::Play;
                    pan = 320.;
                    game.lights[1] = true;
                    game.rooms[2] = 101;
                }
                23 => {
                    screen = Screen::Play;
                    game.hallucination_visible = true;
                }
                24 => {
                    screen = Screen::Play;
                    pan = 160.;
                    game.golden_present = true;
                }
                _ => {
                    screen = Screen::Play;
                    game.status = Status::Jumpscare;
                    game.jumpscare = Some(Killer::PowerOut);
                    game.state_time = 1.;
                }
            }
        } else if !paused && !show_help && pending_fade.is_none() && fade_in_done {
            match screen {
                Screen::CreepyStart => {
                    if phase >= 10. {
                        next = Some(Screen::Title);
                    }
                }
                Screen::CreepyEnd => {
                    if phase >= 1. {
                        assets.stop_all();
                        return;
                    }
                }
                Screen::Warning => {
                    if phase >= 2. || enter || click {
                        next = Some(Screen::Title);
                    }
                }
                Screen::Title => {
                    let count = if progress.unlocked >= 7 {
                        4
                    } else if progress.unlocked >= 6 {
                        3
                    } else {
                        2
                    };
                    let total_count = count + 1;
                    if let Some((chosen, elapsed)) = title_confirm.as_mut() {
                        *elapsed += dt;
                        if *elapsed >= 21. / 60. {
                            let night = match *chosen {
                                0 => 1,
                                1 => progress.level,
                                2 => 6,
                                _ => 7,
                            };
                            game = Game::new(night, fnaf_rust::rng::clock_seed() as u64, custom);
                            win_saved = false;
                            win_cheered = false;
                            next = Some(if *chosen == 3 {
                                Screen::Custom
                            } else if *chosen == 0 {
                                progress.level = 1;
                                progress.save(&save_path);
                                voices = [false; 5];
                                Screen::Ad
                            } else {
                                Screen::Card
                            });
                            title_confirm = None;
                        }
                    } else {
                        let prev_selected = selected;
                        if is_key_pressed(KeyCode::Down) {
                            selected = (selected + 1) % total_count;
                        }
                        if is_key_pressed(KeyCode::Up) {
                            selected = (selected + total_count - 1) % total_count;
                        }
                        let option_rects = [
                            (174., 404., 203., 33.),
                            (173., 475., 204., 34.),
                            (172., 549., 227., 44.),
                            (171., 617., 306., 44.),
                        ];
                        let mut clicked_option = None;
                        for (i, &(rx, ry, rw, rh)) in option_rects.iter().take(count).enumerate() {
                            if inside(mouse, rx, ry, rw, rh) {
                                selected = i;
                                if click {
                                    clicked_option = Some(i);
                                }
                            }
                        }
                        if inside(mouse, 1000., 610., 220., 44.) {
                            selected = count;
                            if click {
                                clicked_option = Some(count);
                            }
                        }
                        if selected != prev_selected {
                            assets.play_channel("blip3", 3, 100, false);
                        }
                        if is_key_down(KeyCode::Delete) {
                            if !delete_fired {
                                delete_hold += dt;
                                if delete_hold >= 1.0 {
                                    progress = Progress {
                                        subtitles: progress.subtitles,
                                        dub_ptbr: progress.dub_ptbr,
                                        ..Progress::default()
                                    };
                                    progress.save(&save_path);
                                    selected = 0;
                                    delete_fired = true;
                                    assets.play_channel("blip3", 1, 100, false);
                                }
                            }
                        } else {
                            delete_hold = 0.;
                            delete_fired = false;
                        }
                        let activated = if enter {
                            Some(selected)
                        } else {
                            clicked_option
                        };
                        if let Some(choice) = activated {
                            if choice == count {
                                opt_selected = 0;
                                next = Some(Screen::Options);
                            } else {
                                title_confirm = Some((choice, 0.));
                            }
                        }
                    }
                }
                Screen::Options => {
                    let prev_opt = opt_selected;
                    if is_key_pressed(KeyCode::Down) {
                        opt_selected = (opt_selected + 1) % 3;
                    }
                    if is_key_pressed(KeyCode::Up) {
                        opt_selected = (opt_selected + 2) % 3;
                    }
                    let mut clicked_row = None;
                    for (i, &(rx, ry, rw, rh)) in [
                        (300., 272., 680., 52.),
                        (300., 352., 680., 52.),
                        (300., 452., 220., 52.),
                    ]
                    .iter()
                    .enumerate()
                    {
                        if inside(mouse, rx, ry, rw, rh) {
                            opt_selected = i;
                            if click {
                                clicked_row = Some(i);
                            }
                        }
                    }
                    if opt_selected != prev_opt {
                        assets.play_channel("blip3", 3, 100, false);
                    }
                    let lr = is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::Right);
                    if (opt_selected == 0 && (lr || enter)) || clicked_row == Some(0) {
                        progress.dub_ptbr = !progress.dub_ptbr;
                        progress.save(&save_path);
                        assets.play_channel("blip3", 3, 100, false);
                    } else if (opt_selected == 1 && (lr || enter)) || clicked_row == Some(1) {
                        progress.subtitles = !progress.subtitles;
                        progress.save(&save_path);
                        assets.play_channel("blip3", 3, 100, false);
                    } else if (opt_selected == 2 && enter) || clicked_row == Some(2) {
                        next = Some(Screen::Title);
                    }
                }
                Screen::Ad => {
                    if phase >= 5. || enter || click {
                        next = Some(Screen::Card);
                    }
                }
                Screen::Card => {
                    if phase >= 131. / 60. {
                        next = Some(Screen::Play);
                        phone_started = false;
                        phone_muted = false;
                        phone_elapsed = 0.;
                        pan = 0.;
                        old_camera = 1;
                        camera_flash = 1.;
                        flip_elapsed = 1.;
                        transition = MonitorTransition::default();
                    }
                }
                Screen::Custom => {
                    if is_key_pressed(KeyCode::Tab) {
                        custom_selected = (custom_selected + 1) % 4;
                        custom_show_selection = true;
                    }
                    if is_key_pressed(KeyCode::Left) {
                        custom[custom_selected] = custom[custom_selected].saturating_sub(1);
                        custom_show_selection = true;
                    }
                    if is_key_pressed(KeyCode::Right) {
                        custom[custom_selected] = (custom[custom_selected] + 1).min(20);
                        custom_show_selection = true;
                    }
                    for (i, (lx, rx)) in [(117., 283.), (401., 565.), (685., 848.), (964., 1126.)]
                        .iter()
                        .enumerate()
                    {
                        if click && inside(mouse, *lx, 470., 34., 52.) {
                            custom_selected = i;
                            custom[i] = custom[i].saturating_sub(1);
                        }
                        if click && inside(mouse, *rx, 470., 34., 52.) {
                            custom_selected = i;
                            custom[i] = (custom[i] + 1).min(20);
                        }
                    }
                    if enter || click && inside(mouse, 1049., 628., 186., 58.) {
                        game = Game::new(7, fnaf_rust::rng::clock_seed() as u64, custom);
                        win_saved = false;
                        win_cheered = false;
                        phone_started = false;
                        phone_muted = false;
                        phone_elapsed = 0.;
                        pan = 0.;
                        next = Some(if custom == [1, 9, 8, 7] {
                            Screen::CreepyEnd
                        } else {
                            Screen::Card
                        });
                    }
                }
                Screen::Play => {
                    click_cooldown = (click_cooldown - dt).max(0.);
                    let monitor_committed = transition.tick(dt) && game.status == Status::Playing;
                    if monitor_committed {
                        game.toggle_monitor();
                        camera_flash = 0.;
                        old_monitor = game.monitor;
                    }
                    if game.status == Status::Playing && !transition.busy() {
                        if !game.monitor {
                            let mouse_pan = if mouse.x <= 153. {
                                -720.
                            } else if mouse.x <= 315. {
                                -420.
                            } else if mouse.x <= 539. {
                                -120.
                            } else if mouse.x >= 1143. {
                                720.
                            } else if mouse.x >= 999. {
                                420.
                            } else if mouse.x >= 759. {
                                120.
                            } else {
                                0.
                            };
                            let keys = is_key_down(KeyCode::Right) as i32
                                - is_key_down(KeyCode::Left) as i32;
                            pan = (pan + (mouse_pan + keys as f32 * 420.) * dt as f32)
                                .clamp(0., 320.);
                            if is_key_pressed(KeyCode::A) {
                                game.toggle_door(0);
                            }
                            if is_key_pressed(KeyCode::D) {
                                game.toggle_door(1);
                            }
                            let world = mouse.x + pan;
                            if click && click_cooldown <= 0. {
                                if inside(vec2(world, mouse.y), 25., 251., 62., 120.) {
                                    game.toggle_door(0);
                                    click_cooldown = 10. / 60.;
                                } else if inside(vec2(world, mouse.y), 1519., 267., 62., 120.) {
                                    game.toggle_door(1);
                                    click_cooldown = 10. / 60.;
                                } else if inside(vec2(world, mouse.y), 25., 393., 62., 120.) {
                                    game.set_light(0, !game.lights[0]);
                                    click_cooldown = 10. / 60.;
                                } else if inside(vec2(world, mouse.y), 1519., 398., 62., 120.) {
                                    game.set_light(1, !game.lights[1]);
                                    click_cooldown = 10. / 60.;
                                }
                            }
                            if is_key_pressed(KeyCode::Q) {
                                game.set_light(0, true);
                            }
                            if is_key_released(KeyCode::Q) {
                                game.set_light(0, false);
                            }
                            if is_key_pressed(KeyCode::E) {
                                game.set_light(1, true);
                            }
                            if is_key_released(KeyCode::E) {
                                game.set_light(1, false);
                            }
                            if click && inside(vec2(world, mouse.y), 674., 236., 8., 8.) {
                                assets.play_channel("PartyFavorraspyPart_AC01__3", 9, 100, false);
                            }
                        } else {
                            for &(id, _, x, y) in &render::CAMERAS {
                                if click && inside(mouse, x - 31., y - 21., 62., 42.) {
                                    game.select_camera(id);
                                }
                            }
                            for (key, id) in [
                                (KeyCode::Key1, 1),
                                (KeyCode::Key2, 2),
                                (KeyCode::Key3, 99),
                                (KeyCode::Key4, 3),
                                (KeyCode::Key5, 22),
                                (KeyCode::Key6, 33),
                                (KeyCode::Key7, 4),
                                (KeyCode::Key8, 42),
                                (KeyCode::Key9, 5),
                                (KeyCode::Key0, 6),
                                (KeyCode::Minus, 7),
                            ] {
                                if is_key_pressed(key) {
                                    game.select_camera(id);
                                }
                            }
                        }
                        let over_up = inside(mouse, 75., 653., 792., 82.);
                        let over_down = inside(mouse, 93., 561., 1070., 82.);
                        if !over_up || over_down {
                            flip_armed = true;
                        }
                        if (is_key_pressed(KeyCode::Space) || (over_up && flip_armed))
                            && flip_elapsed >= 11. / 30.
                        {
                            flip_armed = false;
                            transition.start(!game.monitor);
                            flipping_up = !game.monitor;
                            flip_elapsed = 0.;
                            if game.monitor {
                                game.toggle_monitor();
                                old_monitor = false;
                            } else {
                                assets.play_channel("CAMERA_VIDEO_LOA_60105303", 7, 100, false);
                            }
                        }
                        if click
                            && phone_started
                            && !phone_muted
                            && inside(mouse, 27., 22., 121., 31.)
                        {
                            phone_muted = true;
                            assets.set_channel_volume(19, 0);
                            for s in [
                                "voiceover1c",
                                "voiceover2a",
                                "voiceover3",
                                "voiceover4",
                                "voiceover5",
                            ] {
                                assets.stop(s);
                            }
                        }
                        if !phone_started {
                            phone_started = true;
                            phone_elapsed = 0.;
                            if game.night <= 5 && !voices[game.night as usize - 1] {
                                assets.play_channel(
                                    phone_sample(game.night, progress.dub_ptbr),
                                    19,
                                    100,
                                    false,
                                );
                                voices[game.night as usize - 1] = true;
                            } else {
                                phone_muted = true;
                            }
                        }
                    }
                    if phone_started && !phone_muted && assets.channel_playing(19) {
                        phone_elapsed += dt;
                        let volume = if game.monitor { 50 } else { 100 };
                        if assets.channel_volume(19) != volume {
                            assets.set_channel_volume(19, volume);
                        }
                    }
                    if game.monitor != old_monitor {
                        flipping_up = game.monitor;
                        transition.start(game.monitor);
                        flip_elapsed = 0.;
                        camera_flash = 0.;
                        old_monitor = game.monitor;
                    }
                    if game.camera != old_camera {
                        old_camera = game.camera;
                        camera_flash = 0.;
                    }
                    game.tick(dt);
                    if game.status != Status::Playing {
                        transition.cancel();
                    }
                    for event in game.drain_events() {
                        match event {
                            Event::Sample(name) => {
                                if name == "CAMERA_VIDEO_LOA_60105303" && monitor_committed {
                                    assets.play_channel("blip3", 9, 100, false);
                                    assets.play_channel("MiniDV_Tape_Eject_1", 6, 100, false);
                                    continue;
                                }
                                let (channel, volume) = match name {
                                    "SFXBible_12478" => (4, 100),
                                    "error" => (12, 100),
                                    "windowscare" => (9, 100),
                                    "CAMERA_VIDEO_LOA_60105303" | "put down" => (7, 100),
                                    "XSCREAM2" => (29, 100),
                                    "XSCREAM" => (
                                        if game.jumpscare == Some(Killer::PowerOut) {
                                            1
                                        } else {
                                            9
                                        },
                                        100,
                                    ),
                                    "blip3" => (9, 100),
                                    "static" => (1, 100),
                                    "knock2" => (9, 100),
                                    "run" => (16, 100),
                                    "Laugh_Giggle_Girl_1"
                                    | "Laugh_Giggle_Girl_2"
                                    | "Laugh_Giggle_Girl_8d" => (27, 100),
                                    _ => (12, 100),
                                };
                                assets.play_channel(name, channel, volume, name == "music box");
                            }
                            Event::StopAll => assets.stop_all(),
                            Event::PlayChannel {
                                sample,
                                channel,
                                volume,
                                looped,
                            } => assets.play_channel(sample, channel, volume, looped),
                            Event::ChannelVolume { channel, volume } => {
                                assets.set_channel_volume(channel, volume)
                            }
                            Event::PowerOutStatic => {}
                            Event::ExitApplication => {
                                assets.stop_all();
                                return;
                            }
                            Event::Win => {}
                            Event::Moved { .. } => {}
                        }
                    }
                    if game.status == Status::Dead {
                        next = Some(if game.jumpscare == Some(Killer::PowerOut) {
                            Screen::GameOver
                        } else {
                            Screen::Died
                        });
                    }
                    if game.status == Status::Won {
                        next = Some(Screen::Win);
                    }
                }
                Screen::Died => {
                    if phase >= 10. {
                        next = Some(Screen::GameOver);
                    }
                }
                Screen::GameOver => {
                    while gameover_next_roll <= phase {
                        gameover_roll = 1 + title_visual.random(10000);
                        gameover_next_roll += 1.0;
                    }
                    if phase >= 10. {
                        next = Some(if gameover_roll == 1 {
                            Screen::CreepyEnd
                        } else {
                            Screen::Title
                        });
                    }
                }
                Screen::Win => {
                    if !win_saved {
                        win_saved = true;
                        if game.night < 5 {
                            progress.level = game.night + 1;
                        }
                        if game.night == 5 {
                            progress.unlocked = progress.unlocked.max(6);
                        }
                        if game.night == 6 {
                            progress.unlocked = progress.unlocked.max(7);
                        }
                        if game.night == 7 && custom == [20; 4] {
                            progress.unlocked = 8;
                        }
                        progress.save(&save_path);
                    }
                    if phase >= 112. / 22.5 && !win_cheered {
                        win_cheered = true;
                        assets.play_channel("CROWD_SMALL_CHIL_EC049202", 2, 100, false);
                    }
                    if phase >= 112. / 22.5 + 201. / 60. {
                        if game.night < 5 {
                            game = Game::new(
                                game.night + 1,
                                fnaf_rust::rng::clock_seed() as u64,
                                custom,
                            );
                            win_saved = false;
                            win_cheered = false;
                            next = Some(Screen::Card);
                        } else {
                            next = Some(Screen::Ending);
                        }
                    }
                }
                Screen::Ending => {
                    if phase >= 15. {
                        next = Some(Screen::Title);
                    }
                }
            }
        }
        flip_elapsed += dt;
        camera_flash += dt;
        if let Some(s) = next {
            if !smoke && pending_fade.is_none() && fade_out(screen) > 0. {
                pending_fade = Some((s, 0.));
            } else {
                pending_fade = None;
                let prev_screen = screen;
                screen = s;
                if screen == Screen::Title && prev_screen != Screen::Options {
                    title_visual = TitleVisual::new(seed.wrapping_add(frames as u64) as u16);
                    if title_visual.rare_start {
                        screen = Screen::CreepyStart;
                    }
                }
                phase = 0.;
                fade_in_elapsed = 0.;
                paused = false;
                flip_armed = true;
                old_monitor = false;
                click_cooldown = 0.;
                title_confirm = None;
                gameover_next_roll = 1.0;
                gameover_roll = 0;
                win_cheered = false;
                custom_show_selection = false;
                on_screen(screen, prev_screen, &assets);
            }
        }
        set_camera(&camera(Some(target.clone())));
        clear_background(BLACK);
        match screen {
            Screen::CreepyStart => {
                render::fullscreen(&mut assets, 545, 1.);
                if phase >= 9.5 {
                    render::instance(&mut assets, 547, 510., 192., 1.);
                    render::instance(&mut assets, 547, 804., 196., 1.);
                }
            }
            Screen::CreepyEnd => render::fullscreen(&mut assets, 548, 1.),
            Screen::Warning => render::instance(&mut assets, 605, 388., 242., 1.),
            Screen::Title => {
                render::draw_title(
                    &mut assets,
                    t,
                    selected,
                    progress.unlocked,
                    &title_visual,
                    ui_font.as_ref(),
                );
                if selected == 1 {
                    render::draw_title_continue(&mut assets, progress.level);
                }
            }
            Screen::Options => render::draw_options(
                &mut assets,
                t,
                &title_visual,
                opt_selected,
                progress.dub_ptbr,
                progress.subtitles,
                ui_font.as_ref(),
            ),
            Screen::Ad => render::fullscreen(&mut assets, 574, 1.),
            Screen::Card => {
                render::draw_night_card(&mut assets, game.night);
                if !smoke && phase < 11. / 45. {
                    let id = assets.anim(35, 0, phase, false);
                    render::fullscreen(&mut assets, id, 1.);
                }
            }
            Screen::Custom => {
                render::draw_custom(&mut assets, custom, custom_selected, custom_show_selection)
            }
            Screen::Play => {
                set_camera(&camera(Some(scene_target.clone())));
                clear_background(BLACK);
                if game.status == Status::Jumpscare {
                    if game.jumpscare == Some(Killer::PowerOut) {
                        render::draw_post_power_scare(&mut assets, game.state_time);
                    } else {
                        render::draw_scare(&mut assets, &game);
                    }
                } else if game.monitor && !transition.busy() {
                    render::draw_camera_scene(&mut assets, &game, t);
                } else {
                    render::draw_office_scene(
                        &mut assets,
                        &game,
                        t,
                        pan,
                        !smoke
                            && halloween
                            && !game.monitor
                            && !transition.busy()
                            && game.status == Status::Playing,
                    );
                }
                set_camera(&camera(Some(target.clone())));
                if game.status == Status::Jumpscare
                    && matches!(game.jumpscare, Some(Killer::PowerOut | Killer::Golden))
                {
                    draw_texture_ex(
                        &scene_target.texture,
                        0.,
                        0.,
                        WHITE,
                        DrawTextureParams {
                            flip_y: true,
                            ..Default::default()
                        },
                    );
                } else {
                    render::draw_perspective(perspective_material.as_ref(), &scene_target.texture);
                }
                if game.status != Status::Jumpscare {
                    if game.monitor && !transition.busy() {
                        render::draw_camera_overlay(&mut assets, &game, t);
                    } else {
                        render::draw_office_overlay(&mut assets, &game);
                    }
                    if transition.busy() {
                        let oid = if flipping_up { 68 } else { 73 };
                        let id = assets.anim(oid, 0, flip_elapsed, false);
                        render::fullscreen(&mut assets, id, 1.);
                    }
                    if game.monitor && camera_flash < 9. / 42. {
                        let id = assets.anim(46, 0, camera_flash, false);
                        render::fullscreen(&mut assets, id, 1.);
                    }
                    if phone_started
                        && !phone_muted
                        && game.night <= 5
                        && assets.channel_playing(19)
                    {
                        render::draw_mute_call(&mut assets);
                        if !smoke && progress.subtitles {
                            if let Some(cue) = subtitles::cue_at(game.night, phone_elapsed) {
                                draw_subtitle_box(cue, game.monitor, ui_font.as_ref());
                            }
                        }
                    }
                }
            }
            Screen::Died => render::draw_died(&mut assets, phase),
            Screen::GameOver => render::fullscreen(&mut assets, 358, 1.),
            Screen::Win => render::draw_win(&mut assets, (phase as f32 * 22.5).min(112.)),
            Screen::Ending => render::fullscreen(
                &mut assets,
                if game.night == 5 {
                    210
                } else if game.night == 6 {
                    522
                } else {
                    523
                },
                1.,
            ),
        }
        if screen == Screen::Play {
            render::draw_hallucination(&mut assets, &game);
        }
        if !smoke {
            let alpha_in = if fade_in(screen) > 0. {
                (1. - fade_in_elapsed / fade_in(screen)).clamp(0., 1.)
            } else {
                0.
            };
            let alpha_out = pending_fade
                .map(|(_, elapsed)| (elapsed / fade_out(screen)).clamp(0., 1.))
                .unwrap_or(0.);
            let fade_alpha = alpha_in.max(alpha_out) as f32;
            if fade_alpha > 0. {
                draw_rectangle(0., 0., 1280., 720., Color::new(0., 0., 0., fade_alpha));
            }
        }
        if paused {
            draw_rectangle(0., 0., 1280., 720., Color::new(0., 0., 0., 0.75));
            center("PAUSED", 310., 50.);
            center("ESC to resume    ENTER to return to menu", 370., 25.);
            if enter {
                let prev_screen = screen;
                screen = Screen::Title;
                phase = 0.;
                fade_in_elapsed = 0.;
                paused = false;
                assets.set_paused(show_help);
                on_screen(screen, prev_screen, &assets);
            }
        }
        if show_help {
            draw_rectangle(190., 100., 900., 490., Color::new(0., 0., 0., 0.94));
            center("CONTROLS", 160., 36.);
            for (i, s) in [
                "Mouse / arrows: look left and right",
                "A / D: left and right door",
                "Hold Q / E: left and right light",
                "Space / bottom bar: security monitor",
                "Click map / 1..0 and -: select camera",
                "ESC: pause    M: audio    F11: fullscreen",
                "F1: close this help    Delete on title: reset progress",
            ]
            .iter()
            .enumerate()
            {
                center(s, 220. + i as f32 * 45., 25.);
            }
        }
        if let Some((msg, _)) = toast {
            let m = measure_text(msg, ui_font.as_ref(), 22, 1.);
            let bx = 640. - m.width / 2. - 14.;
            draw_rectangle(bx, 16., m.width + 28., 34., Color::new(0., 0., 0., 0.8));
            draw_rectangle_lines(bx, 16., m.width + 28., 34., 1., Color::new(1., 1., 1., 0.25));
            draw_text_ex(
                msg,
                640. - m.width / 2.,
                39.,
                TextParams {
                    font: ui_font.as_ref(),
                    font_size: 22,
                    color: WHITE,
                    ..Default::default()
                },
            );
        }
        set_default_camera();
        clear_background(BLACK);
        draw_texture_ex(
            &target.texture,
            offset.x,
            offset.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(1280. * scale, 720. * scale)),
                flip_y: true,
                ..Default::default()
            },
        );
        if smoke && frames % 8 == 7 {
            let index = (frames / 8) as usize;
            let file = smoke_dir.join(format!("{}.png", smoke_names[index]));
            get_screen_data().export_png(file.to_string_lossy().as_ref());
        }
        frames += 1;
        if smoke && frames >= smoke_names.len() as u32 * 8 {
            break;
        }
        next_frame().await;
        if !smoke {
            let now = std::time::Instant::now();
            if now + std::time::Duration::from_millis(1) < next_frame_at {
                frame_timer.sleep(next_frame_at - now);
                next_frame_at += frame_budget;
            } else {
                next_frame_at = now + frame_budget;
            }
        }
    }
    assets.stop_all();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_defaults_enable_subtitles_and_keep_english_audio_default() {
        let p = Progress::default();
        assert!(p.subtitles);
        assert!(!p.dub_ptbr);
        let parsed: Progress = serde_json::from_str(r#"{"level":2,"unlocked":6}"#).unwrap();
        assert_eq!(parsed.level, 2);
        assert_eq!(parsed.unlocked, 6);
        assert!(parsed.subtitles);
        assert!(!parsed.dub_ptbr);
    }

    #[test]
    fn subtitle_wrapping_keeps_short_lines_and_balances_long_lines() {
        let (l1, l2) = wrap_two_lines_with("Alô? Alô, alô?", 500., |s| s.len() as f32 * 10.);
        assert_eq!(l1, "Alô? Alô, alô?");
        assert!(l2.is_none());

        let (l1, l2) = wrap_two_lines_with(
            "É, eu quis gravar uma mensagem para você para te ajudar",
            300.,
            |s| s.len() as f32 * 10.,
        );
        assert!(!l1.is_empty());
        assert!(l2.as_deref().is_some_and(|s| !s.is_empty()));
    }
}
