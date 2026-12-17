//! FNAF 2 presentation in the original 1024x768 coordinate system.
//! Scene geometry, animation handles, and counter digit banks are taken from
//! the local Fusion dump (`Five Nights at Freddys 2`).
//! The host populates the self-contained view structs and owns viewport/audio/input.

use crate::assets::Assets;
use macroquad::prelude::*;

pub const SCREEN_W: f32 = 1024.0;
pub const SCREEN_H: f32 = 768.0;
pub const OFFICE_WORLD_W: f32 = 1600.0;
pub const OFFICE_MAX_PAN: f32 = OFFICE_WORLD_W - SCREEN_W; // 576.0

/// Camera IDs (`1..=12`), labels, and button centers on the monitor map (`Layer 4`).
pub const CAMERAS: [(u8, &str, f32, f32); 12] = [
    (1, "01", 602.0, 557.0),
    (2, "02", 734.0, 558.0),
    (3, "03", 602.0, 491.0),
    (4, "04", 737.0, 491.0),
    (5, "05", 608.0, 651.0),
    (6, "06", 723.0, 651.0),
    (7, "07", 758.0, 431.0),
    (8, "08", 603.0, 420.0),
    (9, "09", 915.0, 390.0),
    (10, "10", 847.0, 509.0),
    (11, "11", 950.0, 465.0),
    (12, "12", 933.0, 558.0),
];

/// Map button label sprites (`Active 3`, `Active 2`, `Active 4..13`).
const CAMERA_LABELS: [u32; 12] = [19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30];

/// Positions `(x, y)` of the 12 map button label sprites (`hot = (-1, 0)`).
const CAMERA_LABEL_POS: [(f32, f32); 12] = [
    (578.0, 544.0),
    (710.0, 545.0),
    (578.0, 478.0),
    (713.0, 478.0),
    (584.0, 638.0),
    (699.0, 638.0),
    (734.0, 416.0),
    (579.0, 407.0),
    (891.0, 376.0),
    (823.0, 495.0),
    (926.0, 452.0),
    (909.0, 546.0),
];

/// Room title text sprites (`Active 14`, `hot = (-1, 0)`) at `(552.0, 307.0)`.
const CAMERA_ROOM_TITLES: [u32; 12] = [46, 47, 48, 49, 52, 53, 54, 55, 56, 57, 60, 61];

/// Static overlay frames (`obj 8 "static"`, `59.4 fps` loop).
pub const STATIC_FRAMES: [u32; 6] = [332, 334, 328, 329, 330, 331];

/// `night` (`obj 123`) & `time of the night` (`obj 166`) `22x28` bitmap digits (`0..=9`).
pub const NIGHT_TIME_DIGITS: [u32; 10] = [101, 124, 126, 131, 146, 147, 149, 150, 167, 169];

/// Title `night number` (`obj 16`) `14x17` bitmap digits (`0..=9`).
pub const TITLE_NIGHT_DIGITS: [u32; 10] = [230, 231, 232, 233, 234, 235, 236, 237, 238, 239];

/// Custom Night `freddy AI..golden freddy AI` (`obj 181..190`) `20x45` bitmap digits (`0..=9`).
pub const AI_DIGITS: [u32; 10] = [547, 548, 549, 550, 552, 553, 554, 580, 581, 582];

/// Give Gifts Give Life (`obj 421..424`) `59x77` bitmap score digits (`0..=9`).
pub const SCORE_DIGITS: [u32; 10] = [725, 764, 766, 767, 768, 769, 770, 771, 772, 773];

/// `battery life` (`obj 107`) 6-frame `100x50` animation counter (`min=0, max=5500`).
pub const BATTERY_FRAMES: [u32; 6] = [145, 144, 142, 141, 132, 132];

/// `music box counter` (`obj 174`) 22-frame `54x54` circular meter (`min=0, max=2000`).
pub const MUSIC_BOX_FRAMES: [u32; 22] = [
    502, 525, 526, 527, 528, 529, 530, 531, 532, 533, 534, 535, 536, 537, 538, 539, 540, 541, 542,
    543, 544, 545,
];

/// Desk trophy sprites (`c2..=c10`) in Layer 2 order from `FrameLayout/frame_3_Frame 1.txt`.
const DESK_TROPHIES: [(usize, u32, f32, f32); 9] = [
    (5, 601, 712.0, 554.0),  // c7: freddy plush
    (1, 603, 812.0, 558.0),  // c3: bonnie
    (4, 604, 740.0, 584.0),  // c6: chica
    (3, 606, 876.0, 592.0),  // c5: foxy
    (0, 608, 1096.0, 562.0), // c2: toy bonnie
    (6, 555, 1164.0, 582.0), // c8: cupcake
    (2, 610, 1052.0, 590.0), // c4: BB
    (8, 611, 1282.0, 600.0), // c10: golden fred
    (7, 612, 988.0, 656.0),  // c9: mic
];

/// Parameters for Fusion's `Perspective` (`tksp`) horizontal panorama warp.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PerspectiveParams {
    pub obj_w: f32,
    pub obj_h: f32,
    pub zoom: f32,
}

impl PerspectiveParams {
    /// Frame 3 (`"Frame 1"`, `obj 82 "frame"`): `1028x772` at `(0, 0)`, `zoom = 200`.
    pub const NIGHT: Self = Self {
        obj_w: 1028.0,
        obj_h: 772.0,
        zoom: 200.0,
    };

    /// Frame 13 (`"dream"`, `obj 300 "Perspective"`): `1024x768` at `(0, 0)`, `zoom = 200`.
    pub const DREAM: Self = Self {
        obj_w: 1024.0,
        obj_h: 768.0,
        zoom: 200.0,
    };
}

/// GPU shader material implementing Fusion's `Perspective.mfx` horizontal panorama
/// parabola warp on an offscreen `1024x768` `RenderTarget`.
pub struct PerspectiveMaterial {
    material: Material,
}

impl PerspectiveMaterial {
    /// Compiles the `#version 100` GLSL shader material.
    pub fn new() -> Option<Self> {
        const VERTEX: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;

varying vec2 uv;
varying vec4 color;

uniform mat4 Model;
uniform mat4 Projection;

void main() {
    gl_Position = Projection * Model * vec4(position, 1.0);
    color = color0 / 255.0;
    uv = texcoord;
}"#;
        const FRAGMENT: &str = r#"#version 100
#ifdef GL_ES
precision highp float;
#endif
varying vec2 uv;
varying vec4 color;

uniform sampler2D Texture;
uniform float u_obj_w;
uniform float u_obj_h;
uniform float u_zoom;

void main() {
    float u = (uv.x * 1024.0) / u_obj_w;
    float d = u - 0.5;
    float c = max(1.0 - (u_zoom / u_obj_h) * 4.0 * d * d, 0.02);
    float center_y = u_obj_h * 0.5;
    float v = (center_y * (1.0 - c)) / 768.0 + uv.y * c;
    gl_FragColor = color * texture2D(Texture, vec2(uv.x, v));
}"#;
        let material = load_material(
            ShaderSource::Glsl {
                vertex: VERTEX,
                fragment: FRAGMENT,
            },
            MaterialParams {
                uniforms: vec![
                    UniformDesc::new("u_obj_w", UniformType::Float1),
                    UniformDesc::new("u_obj_h", UniformType::Float1),
                    UniformDesc::new("u_zoom", UniformType::Float1),
                ],
                ..Default::default()
            },
        )
        .ok()?;
        material.set_uniform("u_obj_w", PerspectiveParams::NIGHT.obj_w);
        material.set_uniform("u_obj_h", PerspectiveParams::NIGHT.obj_h);
        material.set_uniform("u_zoom", PerspectiveParams::NIGHT.zoom);
        Some(Self { material })
    }
}

/// Creates the `PerspectiveMaterial` shader for `1024x768` offscreen targets.
pub fn create_perspective_material() -> Option<PerspectiveMaterial> {
    PerspectiveMaterial::new()
}

/// Draws `texture` through Fusion's horizontal `Perspective` panorama warp (with a
/// 2px-strip fallback when the GLSL shader is unavailable).
pub fn draw_perspective(
    material: Option<&PerspectiveMaterial>,
    texture: &Texture2D,
    params: PerspectiveParams,
) {
    if let Some(mat) = material {
        mat.material.set_uniform("u_obj_w", params.obj_w);
        mat.material.set_uniform("u_obj_h", params.obj_h);
        mat.material.set_uniform("u_zoom", params.zoom);
        gl_use_material(&mat.material);
        draw_texture_ex(
            texture,
            0.0,
            0.0,
            WHITE,
            DrawTextureParams {
                flip_y: true,
                ..Default::default()
            },
        );
        gl_use_default_material();
        return;
    }
    let center_y = params.obj_h * 0.5;
    for x in (0..1024).step_by(2) {
        let u = (x as f32 + 1.0) / params.obj_w;
        let d = u - 0.5;
        let c = (1.0 - (params.zoom / params.obj_h) * 4.0 * d * d).max(0.02);
        draw_texture_ex(
            texture,
            x as f32,
            0.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(2.0, SCREEN_H)),
                source: Some(Rect::new(x as f32, center_y * (1.0 - c), 2.0, SCREEN_H * c)),
                flip_y: true,
                ..Default::default()
            },
        );
    }
}

/// Draws a Fusion `Active` sprite anchored by its hotspot `(x - hot_x, y - hot_y)`.
pub fn instance(a: &mut Assets, id: u32, x: f32, y: f32, alpha: f32) {
    let (hx, hy) = a.hotspot(id);
    a.sprite(id, x - hx, y - hy, alpha);
}

/// Draws a Fusion `Backdrop` sprite directly at top-left `(x, y)` (Backdrops do not
/// apply image hotspot offsets at runtime).
pub fn backdrop(a: &mut Assets, id: u32, x: f32, y: f32, alpha: f32) {
    a.sprite(id, x, y, alpha);
}

/// Draws an image stretched/placed across the `1024x768` viewport.
pub fn fullscreen(a: &mut Assets, id: u32, alpha: f32) {
    a.image(id, 0.0, 0.0, SCREEN_W, SCREEN_H, alpha);
}

/// Draws the looping camera/title static overlay (`obj 8`, `59.4 fps`).
pub fn static_overlay(a: &mut Assets, t: f64, alpha: f32) {
    let idx = ((t.max(0.0) * 59.4) as usize) % STATIC_FRAMES.len();
    fullscreen(a, STATIC_FRAMES[idx], alpha);
}

/// Resolves digits of `value` into a fixed `[u32; 10]` stack buffer (least-significant
/// digit first) without heap allocation, returning the active slice length.
fn resolve_counter_digits(mut value: u32, bank: &[u32; 10], out: &mut [u32; 10]) -> usize {
    let mut len = 0usize;
    loop {
        out[len] = bank[(value % 10) as usize];
        len += 1;
        value /= 10;
        if value == 0 || len == out.len() {
            break;
        }
    }
    len
}

/// Draws a Fusion numeric counter anchored at `(right, bottom)` using a zero-alloc
/// stack buffer.
pub fn counter(a: &mut Assets, value: u32, bank: &[u32; 10], right: f32, bottom: f32) {
    let mut handles = [0u32; 10];
    let len = resolve_counter_digits(value, bank, &mut handles);
    let slice = &handles[..len];
    let width: f32 = slice.iter().map(|&id| a.size(id).0).sum();
    let mut x = right - width;
    for &id in slice.iter().rev() {
        let (w, h) = a.size(id);
        a.sprite(id, x, bottom - h, 1.0);
        x += w;
    }
}

/// Maps `battery` (`0..=5500` visual clamp) to the 6-frame `BATTERY_FRAMES` index.
pub fn battery_bar_frame(battery: i32) -> u32 {
    let clamped = battery.clamp(0, 5500) as usize;
    let idx = (clamped * (BATTERY_FRAMES.len() - 1)) / 5500;
    BATTERY_FRAMES[idx]
}

/// Draws the flashlight battery bar (`obj 107`) at `(39.0, 37.0)`.
pub fn draw_battery_bar(a: &mut Assets, battery: i32) {
    a.sprite(battery_bar_frame(battery), 39.0, 37.0, 1.0);
}

/// Maps `music_box` (`0..=2000`) to the 22-frame `MUSIC_BOX_FRAMES` index.
pub fn music_box_frame(music_box: i32) -> u32 {
    let clamped = music_box.clamp(0, 2000) as usize;
    let idx = (clamped * (MUSIC_BOX_FRAMES.len() - 1)) / 2000;
    MUSIC_BOX_FRAMES[idx]
}

/// Draws the circular music box meter (`obj 174`) at `(292.0, 590.0)`.
pub fn draw_music_box_meter(a: &mut Assets, music_box: i32) {
    a.sprite(music_box_frame(music_box), 292.0, 590.0, 1.0);
}

// ============================================================================
// Render View Structs
// ============================================================================

/// View descriptor for `frame_1 "title"`.
#[derive(Clone, Copy, Debug)]
pub struct TitleView {
    pub background: u32,
    pub background_alpha: f32,
    pub noise_alpha: f32,
    pub band_visible: bool,
    pub band_alpha: f32,
    pub static_elapsed: f64,
    pub blip_elapsed: f64,
    /// Selected option (`0=New Game, 1=Continue, 2=6th Night, 3=Custom Night`,
    /// or `options_idx` for the English Options button).
    pub selected: usize,
    pub continue_night: u8,
    pub show_continue_night: bool,
    pub sixth_unlocked: bool,
    pub custom_unlocked: bool,
    pub stars: [bool; 3],
    pub is_demo: bool,
}

impl Default for TitleView {
    fn default() -> Self {
        Self {
            background: 321,
            background_alpha: 1.0,
            noise_alpha: 0.7,
            band_visible: false,
            band_alpha: 0.2,
            static_elapsed: 0.0,
            blip_elapsed: 0.0,
            selected: 0,
            continue_night: 1,
            show_continue_night: false,
            sixth_unlocked: false,
            custom_unlocked: false,
            stars: [false; 3],
            is_demo: false,
        }
    }
}

/// View descriptor for the English `Options` menu overlay.
#[derive(Clone, Copy, Debug)]
pub struct OptionsView {
    pub noise_alpha: f32,
    pub band_visible: bool,
    pub band_alpha: f32,
    pub static_elapsed: f64,
    pub blip_elapsed: f64,
    pub selected: usize,
    pub dub_ptbr: bool,
    pub subtitles: bool,
    pub stretch_fullscreen: bool,
}

/// View descriptor for `frame_12 "customize"` (Custom Night).
#[derive(Clone, Copy, Debug)]
pub struct CustomNightView {
    /// AI levels (`0..=20`) in Fusion order: Freddy, Bonnie, Chica, Foxy, BB,
    /// Toy Freddy, Toy Bonnie, Toy Chica, Mangle, Golden Freddy.
    pub ai: [u8; 10],
    pub mode_name: &'static str,
    pub doing_custom: bool,
    pub challenge_completed: bool,
    pub selected_slot: Option<usize>,
}

/// View descriptor for Night HUD (`Frame 1`, Layers 4..6).
#[derive(Clone, Copy, Debug)]
pub struct HudView {
    pub night: u8,
    /// `12` or `1..=6`.
    pub hour: u8,
    pub battery: i32,
    pub battery_visible: bool,
    pub flashlight_label_visible: bool,
    pub mask_off: bool,
    pub flip_panel_button_visible: bool,
    pub flip_mask_button_visible: bool,
    pub press_ctrl_visible: bool,
    /// `0` = hidden, `1` = yellow (`201..=400`), `2` = red (`<= 200`).
    pub danger_office_level: u8,
    /// `0` = hidden, `1` = yellow (`201..=400`), `2` = red (`<= 200`).
    pub danger_monitor_level: u8,
    pub danger_elapsed: f64,
    pub mute_call_visible: bool,
}

/// View descriptor for the Night Office (`Frame 1`, `viewing == 0`).
#[derive(Clone, Copy, Debug)]
pub struct OfficeView {
    /// `Active 16` (`obj 80`) animation sequence for the office/hallway/vent view.
    pub scene_seq: u32,
    /// Horizontal camera pan offset in `[0.0, 576.0]` (plus any jumpscare shake).
    pub pan_x: f32,
    pub t: f64,
    pub fan_visible: bool,
    pub left_light_on: bool,
    pub right_light_on: bool,
    pub halloween: bool,
    /// `c2..=c10` unlock flags for desk plushies/trophies.
    pub unlocked_trophies: [bool; 9],
    pub freddy_under_table: bool,
    pub balloon_boy_in_office: bool,
    pub mangle_in_office: bool,
    pub paperpal_in_office: bool,
    pub jj_under_desk: bool,
    pub yellowbear_in_office: bool,
    pub shadow_bonnie_in_office: bool,
    pub puppet_in_office: bool,
    /// World coordinates `(x, y)` of Toy Bonnie's blackout slide (`Active 19`).
    pub toy_bonnie_slide: Option<(f32, f32)>,
    /// World coordinates `(x, y)` of Toy Chica's unused slide (`chicalookatyou`).
    pub chica_look_at_you: Option<(f32, f32)>,
    /// `0.0` = clear, `1.0` = solid black (`obj 150 "blackout"`).
    pub blackout_alpha: f32,
    /// `Some(image_id)` when mask transition (`140..88`) or full mask (`125`) is shown.
    pub mask_image: Option<u32>,
    /// Breathing sway offset for full mask overlay (`125`).
    pub mask_offset: (f32, f32),
    /// `Some(image_id)` when monitor raise/lower animation (`114..113`) is active.
    pub monitor_flip_image: Option<u32>,
    /// `Some((seq, elapsed))` for `attack animation` (`obj 156`, seq `12..=21`).
    pub jumpscare: Option<(u32, f64)>,
}

/// View descriptor for the Night Camera Monitor (`Frame 1`, `viewing == 1..=12`).
#[derive(Clone, Copy, Debug)]
pub struct CameraView {
    /// Active camera `1..=12`.
    pub camera: u8,
    /// `Active 16` (`obj 80`) animation sequence for the current camera feed.
    pub scene_seq: u32,
    /// Horizontal camera pan offset in `[0.0, 576.0]` for CAM 07..12 (`0.0` for 01..06).
    pub pan_x: f32,
    pub t: f64,
    /// Alpha of normal camera static (`0.0..=1.0`).
    pub static_alpha: f32,
    /// Optional Puppet camera interference static sequence (`12..=15`) and alpha.
    pub puppet_static: Option<(u32, f32)>,
    /// Elapsed seconds since camera switch for `blip 2` white flash (`None` when inactive).
    pub blip_elapsed: Option<f64>,
    pub signal_out: bool,
    /// `Active 20` (`obj 149`) sequence `0/12/13/14` when Mangle is visible on the viewed cam.
    pub mangle_cam_seq: Option<u32>,
    /// Present on CAM 11: `(music_box_value 0..=2000, wind_button_pressed)`.
    pub music_box: Option<(i32, bool)>,
    pub blackout_alpha: f32,
    pub monitor_flip_image: Option<u32>,
}

/// Self-contained sprite draw command for `dream` and the Death Minigames.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MinigameSprite {
    pub image: u32,
    pub x: i32,
    pub y: i32,
    pub hot_x: i32,
    pub hot_y: i32,
    pub alpha: f32,
    pub layer: u8,
    pub screen_locked: bool,
}

/// Render state for `dream` (`f13`), `error` (`f14/f15`), and Death Minigames (`f19..f25`).
#[derive(Clone, Copy, Debug)]
pub struct MinigameRenderState<'a> {
    pub camera_x: f32,
    pub sprites: &'a [MinigameSprite],
    /// Optional 4-digit score display for `minigame 2` (Give Gifts, Give Life).
    pub score_digits: Option<[u8; 4]>,
}

/// View descriptor for `frame_5 "next day"` (`6:00 AM`).
#[derive(Clone, Copy, Debug)]
pub struct NextDayView<'a> {
    pub elapsed: f64,
    pub confetti: &'a [(f32, f32, f64)],
}

/// Paycheck / Pink Slip / Demo endings (`f9`, `f10`, `f11`, `f26`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndingKind {
    Night5Check,
    Night6Overtime,
    Night7PinkSlip,
    DemoEnd,
}

/// Rare eyeless character screens (`f16`, `f17`, `f18`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RareScreenKind {
    ToyFreddy,
    ToyBonnie,
    Foxy,
}

// ============================================================================
// Non-Night Frame Draw Functions
// ============================================================================

/// Frame 0 (`"Frame 17"`): Epilepsy/Jumpscare warning screen.
pub fn draw_warning(a: &mut Assets) {
    backdrop(a, 574, 268.0, 278.0, 1.0);
}

fn draw_static_and_blip(
    a: &mut Assets,
    static_elapsed: f64,
    noise_alpha: f32,
    band_visible: bool,
    blip_elapsed: f64,
    band_alpha: f32,
) {
    static_overlay(a, static_elapsed, noise_alpha);
    if band_visible {
        let blip_frames = [68u32, 64, 70, 66, 67];
        let blip_id = blip_frames[((blip_elapsed.max(0.0) * 6.0) as usize) % blip_frames.len()];
        fullscreen(a, blip_id, band_alpha);
    }
}

/// Frame 1 (`"title"`): Animated static title screen, stars, menu, and Options button.
pub fn draw_title(a: &mut Assets, view: &TitleView, font: Option<&Font>) {
    fullscreen(a, view.background, view.background_alpha);
    draw_static_and_blip(
        a,
        view.static_elapsed,
        view.noise_alpha,
        view.band_visible,
        view.blip_elapsed,
        view.band_alpha,
    );

    // Logo, Demo badge, stars, menu items, and footer
    instance(a, 469, 90.0, 35.0, 1.0);
    if view.is_demo {
        instance(a, 487, 96.0, 342.0, 1.0);
    }
    if view.stars[0] {
        instance(a, 593, 122.0, 370.0, 1.0);
    }
    if view.stars[1] {
        instance(a, 593, 199.0, 370.0, 1.0);
    }
    if view.stars[2] {
        instance(a, 593, 274.0, 370.0, 1.0);
    }

    instance(a, 301, 197.0, 452.0, 1.0);
    instance(a, 303, 197.0, 524.0, 1.0);
    if view.show_continue_night {
        instance(a, 270, 96.0, 544.0, 1.0);
        counter(
            a,
            view.continue_night as u32,
            &TITLE_NIGHT_DIGITS,
            185.0,
            567.0,
        );
    }

    let mut options_idx = 2usize;
    if view.sixth_unlocked {
        instance(a, 298, 216.0, 603.0, 1.0);
        options_idx = 3;
    }
    if view.sixth_unlocked && view.custom_unlocked {
        instance(a, 438, 258.0, 671.0, 1.0);
        options_idx = 4;
    }

    // English "Options" button in bottom-right above Scott's copyright
    let opt_params = |color: Color| TextParams {
        font,
        font_size: 32,
        font_scale: 1.0,
        color,
        ..Default::default()
    };
    draw_text_ex(
        "Options",
        838.0,
        686.0,
        opt_params(Color::new(0.0, 0.0, 0.0, 0.75)),
    );
    draw_text_ex("Options", 836.0, 684.0, opt_params(WHITE));

    if view.selected >= options_idx {
        instance(a, 229, 804.0, 674.0, 1.0);
    } else {
        let row_y = [452.0, 524.0, 603.0, 671.0][view.selected];
        instance(a, 229, 54.0, row_y, 1.0);
    }

    instance(a, 294, 25.0, 733.0, 1.0);
    instance(a, 631, 334.0, 732.0, 1.0);
    instance(a, 253, 790.0, 730.0, 1.0);
}

/// English Options overlay menu (Phone Voice + PT-BR Subtitles + Fullscreen Scale + Back).
pub fn draw_options(a: &mut Assets, view: &OptionsView, font: Option<&Font>) {
    draw_static_and_blip(
        a,
        view.static_elapsed,
        view.noise_alpha,
        view.band_visible,
        view.blip_elapsed,
        view.band_alpha,
    );

    draw_rectangle(142.0, 138.0, 740.0, 500.0, Color::new(0.0, 0.0, 0.0, 0.84));
    draw_rectangle_lines(
        142.0,
        138.0,
        740.0,
        500.0,
        1.5,
        Color::new(1.0, 1.0, 1.0, 0.35),
    );

    let header = "OPTIONS";
    let hm = measure_text(header, font, 42, 1.0);
    draw_text_ex(
        header,
        512.0 - hm.width / 2.0,
        200.0,
        TextParams {
            font,
            font_size: 42,
            color: WHITE,
            ..Default::default()
        },
    );

    let voice_val = if view.dub_ptbr {
        "< Portuguese (PT-BR) >"
    } else {
        "< English (Original) >"
    };
    let sub_val = if view.subtitles { "< ON >" } else { "< OFF >" };
    let scale_val = if view.stretch_fullscreen {
        "< Stretched (Fill) >"
    } else {
        "< Original (4:3) >"
    };

    let rows: [(&str, Option<&str>, f32); 4] = [
        ("Phone Voice:", Some(voice_val), 286.0),
        ("PT-BR Subtitles:", Some(sub_val), 356.0),
        ("Fullscreen Scale:", Some(scale_val), 426.0),
        ("Back", None, 516.0),
    ];
    for (i, &(label, value, y)) in rows.iter().enumerate() {
        let active = i == view.selected;
        let color = if active {
            WHITE
        } else {
            Color::new(0.75, 0.75, 0.75, 1.0)
        };
        if active {
            instance(a, 229, 206.0, y - 9.0, 1.0);
        }
        draw_text_ex(
            label,
            242.0,
            y,
            TextParams {
                font,
                font_size: 28,
                color,
                ..Default::default()
            },
        );
        if let Some(val) = value {
            let vm = measure_text(val, font, 28, 1.0);
            draw_text_ex(
                val,
                828.0 - vm.width,
                y,
                TextParams {
                    font,
                    font_size: 28,
                    color: if active {
                        Color::new(1.0, 0.92, 0.55, 1.0)
                    } else {
                        color
                    },
                    ..Default::default()
                },
            );
        }
    }

    let hint = "Arrows / Click: adjust    ESC: Back";
    let htm = measure_text(hint, font, 20, 1.0);
    draw_text_ex(
        hint,
        512.0 - htm.width / 2.0,
        598.0,
        TextParams {
            font,
            font_size: 20,
            color: Color::new(0.7, 0.7, 0.7, 1.0),
            ..Default::default()
        },
    );
}

/// Frame 2 (`"what day"`): `12:00 AM / Nth Night` card with initial white blip flash.
pub fn draw_what_day(a: &mut Assets, night: u8, blip_elapsed: Option<f64>) {
    let card_id = [429u32, 430, 431, 436, 437, 426, 425][night.clamp(1, 7) as usize - 1];
    instance(a, card_id, 512.0, 374.0, 1.0);
    if let Some(elapsed) = blip_elapsed {
        if elapsed < 5.0 / 45.0 {
            let id = a.anim(43, 0, elapsed, false);
            fullscreen(a, id, 1.0);
        }
    }
}

/// Frame 4 (`"static"`): Full-screen post-jumpscare static (`obj 221`, 30 fps).
pub fn draw_static_screen(a: &mut Assets, t: f64) {
    let id = a.anim(221, 0, t, true);
    fullscreen(a, id, 1.0);
}

/// Frame 5 (`"next day"`): `5 -> 6 AM` roll and celebratory confetti particles.
pub fn draw_next_day(a: &mut Assets, view: &NextDayView<'_>) {
    let digit_id = a.anim(224, 0, view.elapsed, false);
    instance(a, digit_id, 415.0, 363.0, 1.0);
    instance(a, 295, 595.0, 363.0, 1.0);
    for &(cx, cy, pelapsed) in view.confetti {
        let id = a.anim(230, 0, pelapsed, true);
        instance(a, id, cx, cy, 1.0);
    }
}

/// Frame 6 (`"gameover"`): Game Over background + semi-transparent static + text.
pub fn draw_gameover(a: &mut Assets, t: f64) {
    backdrop(a, 226, 0.0, 0.0, 1.0);
    let static_id = a.anim(235, 0, t, true);
    fullscreen(a, static_id, 1.0 - 87.0 / 255.0);
    instance(a, 228, 180.0, 700.0, 1.0);
}

/// Frame 7 (`"wait"`): Bottom-right loading icon (`366` at `(978, 721)`).
pub fn draw_wait(a: &mut Assets) {
    instance(a, 366, 978.0, 721.0, 1.0);
}

/// Frame 8 (`"ad"`): Help Wanted newspaper (`272`).
pub fn draw_ad(a: &mut Assets) {
    backdrop(a, 272, 0.0, 0.0, 1.0);
}

/// Frames 9, 10, 11 (`"the end*"`) and 26 (`"demo end"`).
pub fn draw_ending(a: &mut Assets, kind: EndingKind) {
    match kind {
        EndingKind::Night5Check => backdrop(a, 587, 0.0, 0.0, 1.0),
        EndingKind::Night6Overtime => backdrop(a, 590, 0.0, 0.0, 1.0),
        EndingKind::Night7PinkSlip => backdrop(a, 622, 0.0, 0.0, 1.0),
        EndingKind::DemoEnd => instance(a, 411, 144.0, 280.0, 1.0),
    }
}

/// Frames 16, 17, 18 (`"rare1"`): Eyeless Toy Freddy, Toy Bonnie, and Foxy.
pub fn draw_rare_screen(a: &mut Assets, kind: RareScreenKind) {
    let id = match kind {
        RareScreenKind::ToyFreddy => 625,
        RareScreenKind::ToyBonnie => 623,
        RareScreenKind::Foxy => 627,
    };
    backdrop(a, id, 0.0, 0.0, 1.0);
}

/// Frame 12 (`"customize"`): Custom Night screen with all 10 animatronics and presets.
pub fn draw_custom(a: &mut Assets, view: &CustomNightView, font: Option<&Font>) {
    instance(a, 524, 66.0, 7.0, 1.0);

    let icons: [(u32, f32, f32); 10] = [
        (551, 68.0, 78.0),
        (339, 252.0, 78.0),
        (338, 436.0, 78.0),
        (341, 622.0, 80.0),
        (344, 814.0, 80.0),
        (352, 64.0, 342.0),
        (346, 250.0, 340.0),
        (576, 432.0, 342.0),
        (577, 616.0, 340.0),
        (578, 806.0, 340.0),
    ];
    let name_backdrops: [(u32, f32, f32); 10] = [
        (575, 76.0, 225.0),
        (348, 262.0, 227.0),
        (349, 450.0, 227.0),
        (350, 648.0, 228.0),
        (351, 864.0, 231.0),
        (353, 76.0, 479.0),
        (354, 260.0, 485.0),
        (355, 452.0, 487.0),
        (356, 630.0, 489.0),
        (573, 818.0, 483.0),
    ];
    let left_arrows: [(f32, f32); 10] = [
        (62.0, 262.0),
        (247.0, 262.0),
        (432.0, 263.0),
        (625.0, 262.0),
        (817.0, 263.0),
        (67.0, 552.0),
        (251.0, 552.0),
        (433.0, 552.0),
        (619.0, 552.0),
        (811.0, 552.0),
    ];
    let right_arrows: [(f32, f32); 10] = [
        (192.0, 262.0),
        (375.0, 262.0),
        (559.0, 263.0),
        (751.0, 262.0),
        (943.0, 263.0),
        (193.0, 552.0),
        (377.0, 552.0),
        (559.0, 552.0),
        (745.0, 552.0),
        (937.0, 552.0),
    ];
    let ai_positions: [(f32, f32); 10] = [
        (153.0, 315.0),
        (337.0, 315.0),
        (520.0, 316.0),
        (714.0, 315.0),
        (904.0, 316.0),
        (154.0, 603.0),
        (337.0, 602.0),
        (522.0, 603.0),
        (708.0, 600.0),
        (900.0, 601.0),
    ];

    for i in 0..10 {
        let icon_alpha = if view.ai[i] > 0 {
            1.0
        } else {
            1.0 - 225.0 / 255.0
        };
        let (icon_id, ix, iy) = icons[i];
        instance(a, icon_id, ix, iy, icon_alpha);
        if view.selected_slot == Some(i) {
            draw_rectangle_lines(ix - 3.0, iy - 3.0, 131.0, 131.0, 2.0, WHITE);
        }
        let (nb_id, nbx, nby) = name_backdrops[i];
        backdrop(a, nb_id, nbx, nby, 1.0);
        instance(a, 557, left_arrows[i].0, left_arrows[i].1, 1.0);
        instance(a, 556, right_arrows[i].0, right_arrows[i].1, 1.0);
        counter(
            a,
            view.ai[i] as u32,
            &AI_DIGITS,
            ai_positions[i].0,
            ai_positions[i].1,
        );
    }

    // Difficulty legend `(0-2)easy (3-6)med (7-12)hard (13-20)extreme`
    backdrop(a, 558, 93.0, 625.0, 1.0);

    // Preset selector arrows + stars + mode label + READY
    instance(a, 602, 164.0, 700.0, 1.0);
    instance(a, 595, 724.0, 700.0, 1.0);
    if view.challenge_completed {
        instance(a, 593, 118.0, 726.0, 1.0);
        instance(a, 593, 769.0, 726.0, 1.0);
    }

    let mode_alpha = if view.doing_custom {
        1.0
    } else {
        1.0 - 225.0 / 255.0
    };
    let mode_measure = measure_text(view.mode_name, font, 40, 1.0);
    draw_text_ex(
        view.mode_name,
        447.0 - mode_measure.width * 0.5,
        732.0,
        TextParams {
            font,
            font_size: 40,
            color: Color::new(1.0, 1.0, 1.0, mode_alpha),
            ..Default::default()
        },
    );

    instance(a, 546, 818.0, 671.0, 1.0);
}

// ============================================================================
// Night Office & Camera Rendering (`Frame 3 "Frame 1"`)
// ============================================================================

/// Renders Night Office Layer 1 & Layer 2 into the `1024x768` offscreen target before
/// `PerspectiveMaterial` warping.
pub fn draw_office_scene(a: &mut Assets, view: &OfficeView) {
    let pan = view.pan_x.clamp(0.0, OFFICE_MAX_PAN);
    let bg_id = a.anim(80, view.scene_seq, 0.0, false);
    if bg_id != u32::MAX {
        a.sprite(bg_id, -pan, 0.0, 1.0);
    }

    if view.halloween {
        a.sprite(507, -pan, 0.0, 1.0);
    }

    // Vent light switches
    instance(
        a,
        if view.left_light_on { 91 } else { 90 },
        147.0 - pan,
        429.0,
        1.0,
    );
    instance(
        a,
        if view.right_light_on { 93 } else { 98 },
        1444.0 - pan,
        427.0,
        1.0,
    );

    // Ceiling ribbons (`obj 84`)
    let ribbon_id = a.anim(84, 0, view.t, true);
    instance(a, ribbon_id, 189.0 - pan, 166.0, 1.0);

    // Layer 1 animatronics & easter eggs
    if view.balloon_boy_in_office {
        instance(a, 221, 430.0 - pan, 466.0, 1.0);
    }
    if view.paperpal_in_office {
        instance(a, 326, 972.0 - pan, 192.0, 1.0);
    }
    if view.puppet_in_office {
        instance(a, 185, 1178.0 - pan, 0.0, 1.0);
    }
    if view.mangle_in_office {
        instance(a, 121, -pan, 0.0, 1.0);
    }
    if view.freddy_under_table {
        instance(a, 512, 1074.0 - pan, 769.0, 1.0);
    }
    if let Some((tx, ty)) = view.toy_bonnie_slide {
        instance(a, 187, tx - pan, ty, 1.0);
    }
    if let Some((cx, cy)) = view.chica_look_at_you {
        instance(a, 186, cx - pan, cy, 1.0);
    }
    if view.yellowbear_in_office {
        instance(a, 520, 562.0 - pan, 494.0, 1.0);
    }
    if view.shadow_bonnie_in_office {
        instance(a, 518, 414.0 - pan, 342.0, 1.0);
    }
    if view.jj_under_desk {
        instance(a, 681, 1106.0 - pan, 714.0, 1.0);
    }

    // Layer 2: table fan, Custom Night desk trophies, Halloween pumpkin
    if view.fan_visible {
        let fan_id = a.anim(95, 0, view.t, true);
        instance(a, fan_id, 568.0 - pan, 766.0, 1.0);
    }
    for &(idx, img, dx, dy) in &DESK_TROPHIES {
        if view.unlocked_trophies[idx] {
            instance(a, img, dx - pan, dy, 1.0);
        }
    }
    if view.halloween {
        instance(a, 503, 810.0 - pan, 605.0, 1.0);
    }
}

/// Renders Night Camera Layer 1 & Layer 2 into the `1024x768` offscreen target before
/// `PerspectiveMaterial` warping.
pub fn draw_camera_scene(a: &mut Assets, view: &CameraView) {
    let pan = if view.camera >= 7 {
        view.pan_x.clamp(0.0, OFFICE_MAX_PAN)
    } else {
        0.0
    };
    let bg_id = a.anim(80, view.scene_seq, 0.0, false);
    if bg_id != u32::MAX {
        a.sprite(bg_id, -pan, 0.0, 1.0);
    }

    if let Some(mangle_seq) = view.mangle_cam_seq {
        let img = a.anim(149, mangle_seq, 0.0, false);
        if img != u32::MAX {
            instance(a, img, -pan, 0.0, 1.0);
        }
    }

    // Scrolling camera scanlines (`inkEffect = 1`, `inkEffectValue = 120`)
    let scan_alpha = 1.0 - 120.0 / 255.0;
    let scanlines: [(u32, f32, f32); 3] = [(42, 755.0, 5.0), (59, 748.0, 30.0), (62, 748.0, 35.0)];
    for (img, sx, speed) in scanlines {
        let y = ((view.t.max(0.0) * speed as f64 * 7.5) % 865.0) as f32 - 82.0;
        instance(a, img, sx - pan, y, scan_alpha);
    }
}

/// Draws the Night HUD (night number, clock, battery, mute call, bottom buttons,
/// press CTRL hint, and warning triangles) on screen-locked Layers 4..6.
pub fn draw_hud(a: &mut Assets, hud: &HudView, is_monitor: bool) {
    if hud.mask_off {
        instance(a, 120, 862.0, 34.0, 1.0);
        counter(a, hud.night.max(1) as u32, &NIGHT_TIME_DIGITS, 996.0, 58.0);
        let hour = if hud.hour == 0 { 12 } else { hud.hour };
        counter(a, hour as u32, &NIGHT_TIME_DIGITS, 942.0, 102.0);
        instance(a, 327, 955.0, 78.0, 1.0);
    }

    if hud.flashlight_label_visible {
        instance(a, 690, 51.0, 23.0, 1.0);
    }
    if hud.battery_visible {
        draw_battery_bar(a, hud.battery);
    }
    if hud.mute_call_visible {
        instance(a, 191, 232.0, 57.0, 1.0 - 50.0 / 255.0);
    }
    if hud.press_ctrl_visible {
        instance(a, 594, 38.0, 672.0, 1.0);
    }

    if hud.flip_mask_button_visible {
        instance(a, 119, 251.0, 725.0, 1.0);
    }
    if hud.flip_panel_button_visible {
        instance(a, 95, 737.0, 724.0, 1.0);
    }

    if is_monitor {
        if hud.danger_monitor_level > 0 {
            let seq = if hud.danger_monitor_level >= 2 { 12 } else { 0 };
            let id = a.anim(171, seq, hud.danger_elapsed, true);
            instance(a, id, 900.0, 463.0, 1.0);
        }
    } else if hud.danger_office_level > 0 {
        let seq = if hud.danger_office_level >= 2 { 12 } else { 0 };
        let id = a.anim(170, seq, hud.danger_elapsed, true);
        instance(a, id, 946.0, 656.0, 1.0);
    }
}

/// Draws Night Jumpscare (`obj 156 "attack animation"`, seq `12..=21`) in screen-locked Layer 5.
pub fn draw_jumpscare(a: &mut Assets, seq: u32, elapsed: f64, shake_x: f32) {
    let looped = matches!(seq, 12 | 14 | 18);
    let id = a.anim(156, seq, elapsed, looped);
    if id != u32::MAX {
        a.sprite(id, shake_x, 0.0, 1.0);
    }
}

/// Renders Night Office screen-locked Layers 3..6 after `PerspectiveMaterial`.
pub fn draw_office_overlay(a: &mut Assets, view: &OfficeView, hud: &HudView) {
    if view.blackout_alpha > 0.0 {
        a.image(225, 0.0, 0.0, SCREEN_W, SCREEN_H, view.blackout_alpha);
    }
    if let Some((seq, elapsed)) = view.jumpscare {
        draw_jumpscare(a, seq, elapsed, 0.0);
        return;
    }
    if let Some(flip_id) = view.monitor_flip_image {
        fullscreen(a, flip_id, 1.0);
    }
    draw_hud(a, hud, false);
    if let Some(mask_id) = view.mask_image {
        if mask_id == 125 {
            a.sprite(
                mask_id,
                -100.0 + view.mask_offset.0,
                -66.0 + view.mask_offset.1,
                1.0,
            );
        } else {
            fullscreen(a, mask_id, 1.0);
        }
    }
}

/// Renders Night Camera screen-locked Layers 3..6 after `PerspectiveMaterial`.
pub fn draw_camera_overlay(a: &mut Assets, view: &CameraView, hud: &HudView) {
    if view.blackout_alpha > 0.0 {
        a.image(225, 0.0, 0.0, SCREEN_W, SCREEN_H, view.blackout_alpha);
    }
    static_overlay(a, view.t, view.static_alpha);
    if let Some((seq, alpha)) = view.puppet_static {
        let id = a.anim(8, seq, 0.0, false);
        if id != u32::MAX {
            fullscreen(a, id, alpha);
        }
    }
    if let Some(blip_elapsed) = view.blip_elapsed {
        if blip_elapsed < 5.0 / 30.0 {
            let id = a.anim(78, 0, blip_elapsed, false);
            fullscreen(a, id, 1.0);
        }
    }

    // White camera frame (`Active 15`), `REC`, `Signal Interrupted`, map, buttons, music box
    a.sprite(44, 0.0, 0.0, 1.0);
    let rec_id = a.anim(212, 0, view.t, true);
    instance(a, rec_id, 71.0, 117.0, 1.0);
    if view.signal_out {
        let sig_id = a.anim(162, 0, view.t, true);
        instance(a, sig_id, 340.0, 80.0, 1.0);
    }

    instance(a, 2, 727.0, 499.0, 1.0);
    let blink_on = ((view.t * 3.0) as usize).is_multiple_of(2);
    for (i, &(cam_id, _, cx, cy)) in CAMERAS.iter().enumerate() {
        let selected = cam_id == view.camera && blink_on;
        instance(a, if selected { 17 } else { 16 }, cx, cy, 1.0);
        instance(
            a,
            CAMERA_LABELS[i],
            CAMERA_LABEL_POS[i].0,
            CAMERA_LABEL_POS[i].1,
            1.0,
        );
    }
    if let Some(idx) = CAMERAS.iter().position(|c| c.0 == view.camera) {
        instance(a, CAMERA_ROOM_TITLES[idx], 552.0, 307.0, 1.0);
    }

    if let Some((music_box, pressed)) = view.music_box {
        draw_music_box_meter(a, music_box);
        instance(a, if pressed { 273 } else { 251 }, 435.0, 598.0, 1.0);
        instance(a, 472, 364.0, 577.0, 1.0);
        instance(a, 486, 356.0, 635.0, 1.0);
    }

    if let Some(flip_id) = view.monitor_flip_image {
        fullscreen(a, flip_id, 1.0);
    }
    draw_hud(a, hud, true);
}

// ============================================================================
// Dream Cutscenes (`f13..f15`) & Death Minigames (`f19..f25`)
// ============================================================================

fn draw_minigame_sprite(a: &mut Assets, s: &MinigameSprite, camera_x: f32) {
    let cam = if s.screen_locked { 0.0 } else { camera_x };
    let dx = (s.x - s.hot_x) as f32 - cam;
    let dy = (s.y - s.hot_y) as f32;
    a.sprite(s.image, dx, dy, s.alpha);
}

/// Renders Frame 13 (`"dream"`) Layer 0 into the `1024x768` offscreen target before
/// `PerspectiveMaterial` (`PerspectiveParams::DREAM`).
pub fn draw_dream_scene(a: &mut Assets, state: &MinigameRenderState<'_>) {
    for s in state.sprites {
        if s.layer == 0 {
            draw_minigame_sprite(a, s, state.camera_x);
        }
    }
}

/// Renders Frame 13 (`"dream"`) screen-locked Layers 1..2 after `PerspectiveMaterial`.
pub fn draw_dream_overlay(a: &mut Assets, state: &MinigameRenderState<'_>) {
    for s in state.sprites {
        if s.layer > 0 {
            draw_minigame_sprite(a, s, state.camera_x);
        }
    }
}

/// Renders `error` (`f14`), `error 2` (`f15`), `8bit` (`f19`), `end` (`f20`),
/// `load` (`f21`/`f22`), and `minigame 1..3` (`f23..f25`).
pub fn draw_minigame(a: &mut Assets, state: &MinigameRenderState<'_>) {
    for layer in 0..=2u8 {
        for s in state.sprites {
            if s.layer == layer {
                draw_minigame_sprite(a, s, state.camera_x);
            }
        }
        if layer == 0 {
            if let Some(digits) = state.score_digits {
                let xs = [128.0, 197.0, 266.0, 335.0];
                for (i, &d) in digits.iter().enumerate() {
                    counter(a, d as u32, &SCORE_DIGITS, xs[i], 96.0);
                }
            }
        }
    }
}

// ============================================================================
// Subtitles, Pause, F1 Help & Toast Overlays
// ============================================================================

/// Wraps `text` into at most two balanced lines within `max_width`.
pub fn wrap_two_lines_with<F>(text: &str, max_width: f32, measure: F) -> (String, Option<String>)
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

/// Draws the bottom PT-BR subtitle bar overlay in the `1024x768` viewport.
pub fn draw_subtitles(text: &str, monitor: bool, font: Option<&Font>) {
    let font_size = 20u16;
    let max_width = if monitor { 440.0 } else { 520.0 };
    let center_x = if monitor { 292.0 } else { 512.0 };
    let bottom_y = if monitor { 556.0 } else { 662.0 };
    let (line1, line2) = wrap_two_lines_with(text, max_width, |s| {
        measure_text(s, font, font_size, 1.0).width
    });
    let m1 = measure_text(&line1, font, font_size, 1.0);
    let m2 = line2
        .as_deref()
        .map(|s| measure_text(s, font, font_size, 1.0));
    let text_w = m1.width.max(m2.as_ref().map(|m| m.width).unwrap_or(0.0));
    let line_h = 24.0f32;
    let lines = if line2.is_some() { 2.0 } else { 1.0 };
    let pad_x = 14.0f32;
    let pad_y = 8.0f32;
    let box_w = text_w + pad_x * 2.0;
    let box_h = lines * line_h + pad_y * 2.0;
    let box_x = center_x - box_w / 2.0;
    let box_y = bottom_y - box_h;
    draw_rectangle(box_x, box_y, box_w, box_h, Color::new(0.0, 0.0, 0.0, 0.78));
    draw_rectangle_lines(
        box_x,
        box_y,
        box_w,
        box_h,
        1.0,
        Color::new(1.0, 1.0, 1.0, 0.22),
    );
    let baseline1 = box_y + pad_y + m1.offset_y + 2.0;
    let params = TextParams {
        font,
        font_size,
        color: WHITE,
        ..Default::default()
    };
    draw_text_ex(&line1, center_x - m1.width / 2.0, baseline1, params.clone());
    if let (Some(l2), Some(m2)) = (line2.as_deref(), m2) {
        draw_text_ex(l2, center_x - m2.width / 2.0, baseline1 + line_h, params);
    }
}

fn draw_centered_text(text: &str, y: f32, font_size: u16, font: Option<&Font>) {
    let m = measure_text(text, font, font_size, 1.0);
    draw_text_ex(
        text,
        512.0 - m.width / 2.0,
        y,
        TextParams {
            font,
            font_size,
            color: WHITE,
            ..Default::default()
        },
    );
}

/// Draws the pause overlay (`ESC` during gameplay).
pub fn draw_pause_overlay(font: Option<&Font>) {
    draw_rectangle(
        0.0,
        0.0,
        SCREEN_W,
        SCREEN_H,
        Color::new(0.0, 0.0, 0.0, 0.75),
    );
    draw_centered_text("PAUSED", 334.0, 48, font);
    draw_centered_text("ESC to resume    ENTER to return to menu", 394.0, 24, font);
}

/// Draws the `F1` Controls help overlay.
pub fn draw_help_overlay(font: Option<&Font>) {
    draw_rectangle(112.0, 104.0, 800.0, 560.0, Color::new(0.0, 0.0, 0.0, 0.94));
    draw_rectangle_lines(
        112.0,
        104.0,
        800.0,
        560.0,
        1.5,
        Color::new(1.0, 1.0, 1.0, 0.3),
    );
    draw_centered_text("CONTROLS", 162.0, 34, font);
    for (i, line) in [
        "Mouse / Left & Right arrows: look left and right",
        "Hold Ctrl: flashlight (hallway & cameras)",
        "Click / hold vent buttons: left & right vent lights",
        "Bottom-left bar / S: toggle Freddy Fazbear mask",
        "Bottom-right bar / Space: toggle camera monitor",
        "Hold Wind Up Music Box on CAM 11 to calm the Puppet",
        "W / A / S / D: move during death minigames",
        "L: PT-BR subtitles    P: PT-BR voice    M: mute    F11: fullscreen",
        "ESC: pause    F1: close help    Delete on title: reset save",
    ]
    .iter()
    .enumerate()
    {
        draw_centered_text(line, 218.0 + i as f32 * 44.0, 22, font);
    }
}

/// Draws a transient top-center status toast (e.g. `L` / `P` toggles).
pub fn draw_toast(msg: &str, font: Option<&Font>) {
    let m = measure_text(msg, font, 22, 1.0);
    let bx = 512.0 - m.width / 2.0 - 14.0;
    draw_rectangle(
        bx,
        16.0,
        m.width + 28.0,
        34.0,
        Color::new(0.0, 0.0, 0.0, 0.8),
    );
    draw_rectangle_lines(
        bx,
        16.0,
        m.width + 28.0,
        34.0,
        1.0,
        Color::new(1.0, 1.0, 1.0, 0.25),
    );
    draw_text_ex(
        msg,
        512.0 - m.width / 2.0,
        39.0,
        TextParams {
            font,
            font_size: 22,
            color: WHITE,
            ..Default::default()
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn digit_handles(value: u32, bank: &[u32; 10]) -> Vec<u32> {
        let mut buf = [0u32; 10];
        let len = resolve_counter_digits(value, bank, &mut buf);
        buf[..len].iter().rev().copied().collect()
    }

    #[test]
    fn counter_digit_banks_resolve_expected_image_handles() {
        assert_eq!(digit_handles(12, &NIGHT_TIME_DIGITS), vec![124, 126]);
        assert_eq!(digit_handles(0, &NIGHT_TIME_DIGITS), vec![101]);
        assert_eq!(digit_handles(6, &NIGHT_TIME_DIGITS), vec![149]);
        assert_eq!(digit_handles(5, &TITLE_NIGHT_DIGITS), vec![235]);
        assert_eq!(digit_handles(20, &AI_DIGITS), vec![549, 547]);
        assert_eq!(digit_handles(9, &AI_DIGITS), vec![582]);
        assert_eq!(digit_handles(7, &SCORE_DIGITS), vec![771]);
        assert_eq!(digit_handles(0, &SCORE_DIGITS), vec![725]);
    }

    #[test]
    fn battery_and_music_box_meters_map_bounds_cleanly() {
        assert_eq!(battery_bar_frame(-10), 145);
        assert_eq!(battery_bar_frame(0), 145);
        assert_eq!(battery_bar_frame(3000), 142);
        assert_eq!(battery_bar_frame(5500), 132);
        assert_eq!(battery_bar_frame(7000), 132);

        assert_eq!(music_box_frame(-5), 502);
        assert_eq!(music_box_frame(0), 502);
        assert_eq!(music_box_frame(1000), 534);
        assert_eq!(music_box_frame(2000), 545);
        assert_eq!(music_box_frame(2500), 545);
    }

    #[test]
    fn perspective_params_match_fusion_tksp_objects() {
        assert_eq!(PerspectiveParams::NIGHT.obj_w, 1028.0);
        assert_eq!(PerspectiveParams::NIGHT.obj_h, 772.0);
        assert_eq!(PerspectiveParams::NIGHT.zoom, 200.0);
        assert_eq!(PerspectiveParams::DREAM.obj_w, 1024.0);
        assert_eq!(PerspectiveParams::DREAM.obj_h, 768.0);
        assert_eq!(PerspectiveParams::DREAM.zoom, 200.0);
    }

    #[test]
    fn subtitle_wrapping_balances_long_lines() {
        let (l1, l2) = wrap_two_lines_with("Alô? Alô, alô!", 440.0, |s| s.len() as f32 * 10.0);
        assert_eq!(l1, "Alô? Alô, alô!");
        assert!(l2.is_none());

        let (l1, l2) = wrap_two_lines_with(
            "É, eu quis gravar uma mensagem para você para te ajudar",
            280.0,
            |s| s.len() as f32 * 10.0,
        );
        assert!(!l1.is_empty());
        assert!(l2.as_deref().is_some_and(|s| !s.is_empty()));
    }
}
