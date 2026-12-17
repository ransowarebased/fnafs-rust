//! FNAF 1 presentation in the original 1280x720 coordinate system.
//! Scene geometry and animation handles are taken from the local Fusion dump.
//! The host owns the viewport, audio, input, monitor transition and scene warp.
use crate::assets::Assets;
use fnaf_rust::simulation::{Game, Killer, Status, LEFT_DOOR, RIGHT_DOOR};
use macroquad::prelude::*;

/// Camera IDs and button centers in the original monitor map.
pub const CAMERAS: [(u16, &str, f32, f32); 11] = [
    (1, "1A", 983., 353.),
    (2, "1B", 963., 409.),
    (99, "1C", 931., 487.),
    (3, "2A", 983., 603.),
    (22, "2B", 983., 643.),
    (33, "3", 899., 585.),
    (4, "4A", 1089., 604.),
    (42, "4B", 1089., 644.),
    (5, "5", 857., 436.),
    (6, "6", 1186., 568.),
    (7, "7", 1195., 437.),
];
const LOCATIONS: [u32; 11] = [54, 72, 73, 74, 76, 50, 79, 75, 71, 78, 77];
const MAP_LABELS: [u32; 11] = [170, 171, 177, 172, 165, 168, 169, 173, 174, 175, 176];
const LABEL_POS: [(f32, f32); 11] = [
    (961., 341.),
    (939., 397.),
    (908., 475.),
    (960., 590.),
    (960., 630.),
    (877., 574.),
    (1066., 592.),
    (1066., 632.),
    (834., 424.),
    (1163., 556.),
    (1172., 424.),
];
const STATIC: [u32; 8] = [18, 20, 12, 13, 14, 15, 16, 17];
const DOOR_L: [u32; 16] = [
    103, 88, 105, 89, 91, 92, 93, 94, 95, 96, 97, 98, 99, 100, 101, 102,
];
const DOOR_R: [u32; 16] = [
    119, 104, 121, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118,
];

/// Builds the GPU shader material implementing Fusion's Perspective.mfx
/// vertical parabola warp (1324x754 at (-22,-22), zoom 300) in one draw call.
pub fn create_perspective_material() -> Option<Material> {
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

void main() {
    float u = (uv.x * 1280.0 + 22.0) / 1324.0;
    float d = u - 0.5;
    float c = max(1.0 - (300.0 / 754.0) * 4.0 * d * d, 0.02);
    float v = (365.0 * (1.0 - c)) / 720.0 + uv.y * c;
    gl_FragColor = color * texture2D(Texture, vec2(uv.x, v));
}"#;
    load_material(
        ShaderSource::Glsl {
            vertex: VERTEX,
            fragment: FRAGMENT,
        },
        MaterialParams::default(),
    )
    .ok()
}

pub fn draw_perspective(material: Option<&Material>, texture: &Texture2D) {
    if let Some(mat) = material {
        gl_use_material(mat);
        draw_texture_ex(
            texture,
            0.,
            0.,
            WHITE,
            DrawTextureParams {
                flip_y: true,
                ..Default::default()
            },
        );
        gl_use_default_material();
        return;
    }
    for x in (0..1280).step_by(2) {
        let u = (x as f32 + 23.) / 1324.;
        let c = (1. - 300. / 754. * 4. * (u - 0.5).powi(2)).max(0.02);
        draw_texture_ex(
            texture,
            x as f32,
            0.,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(2., 720.)),
                source: Some(Rect::new(x as f32, 365. * (1. - c), 2., 720. * c)),
                flip_y: true,
                ..Default::default()
            },
        );
    }
}

pub fn instance(a: &mut Assets, id: u32, x: f32, y: f32, alpha: f32) {
    let (hx, hy) = a.hotspot(id);
    a.sprite(id, x - hx, y - hy, alpha);
}
pub fn fullscreen(a: &mut Assets, id: u32, alpha: f32) {
    a.image(id, 0., 0., 1280., 720., alpha);
}
pub fn static_overlay(a: &mut Assets, t: f64, alpha: f32) {
    fullscreen(a, STATIC[(t * 59.4) as usize % 8], alpha);
}
pub fn draw_title(
    a: &mut Assets,
    t: f64,
    selection: usize,
    unlocked: u8,
    visual: &fnaf_rust::presentation::TitleVisual,
    font: Option<&Font>,
) {
    fullscreen(a, visual.background, visual.background_alpha);
    static_overlay(a, t, visual.noise_alpha);
    if visual.band_visible {
        let seq = [430, 435, 436, 434, 438, 439, 437, 22];
        fullscreen(a, seq[(t * 6.) as usize % 8], visual.band_alpha);
    }
    instance(a, 444, 172., 68., 1.);
    instance(a, 433, 1044., 686., 1.);
    instance(a, 588, 26., 682., 1.);
    instance(a, 448, 275., 420., 1.);
    instance(a, 449, 275., 492., 1.);
    let mut options_idx = 2usize;
    if unlocked >= 6 {
        instance(a, 443, 285., 571., 1.);
        options_idx = 3;
    }
    if unlocked >= 7 {
        instance(a, 526, 324., 639., 1.);
        options_idx = 4;
    }
    let title_opt_params = |color: Color| TextParams {
        font,
        font_size: 36,
        font_scale: 1.,
        color,
        ..Default::default()
    };
    draw_text_ex("Options", 1046., 644., title_opt_params(Color::new(0., 0., 0., 0.75)));
    draw_text_ex("Options", 1044., 642., title_opt_params(WHITE));
    if selection >= options_idx {
        instance(a, 450, 1012., 630., 1.);
    } else {
        let row = [420., 492., 571., 639.][selection];
        instance(a, 450, 132., row, 1.);
    }
    if unlocked >= 6 {
        instance(a, 432, 200., 338., 1.);
    }
    if unlocked >= 7 {
        instance(a, 432, 277., 338., 1.);
    }
    if unlocked >= 8 {
        instance(a, 432, 352., 338., 1.);
    }
}

pub fn draw_options(
    a: &mut Assets,
    t: f64,
    visual: &fnaf_rust::presentation::TitleVisual,
    selected: usize,
    dub_ptbr: bool,
    subtitles: bool,
    font: Option<&Font>,
) {
    static_overlay(a, t, visual.noise_alpha);
    if visual.band_visible {
        let seq = [430, 435, 436, 434, 438, 439, 437, 22];
        fullscreen(a, seq[(t * 6.) as usize % 8], visual.band_alpha);
    }
    draw_rectangle(240., 140., 800., 440., Color::new(0., 0., 0., 0.82));
    draw_rectangle_lines(240., 140., 800., 440., 1.5, Color::new(1., 1., 1., 0.35));

    let header = "OPTIONS";
    let hm = measure_text(header, font, 44, 1.);
    draw_text_ex(
        header,
        640. - hm.width / 2.,
        205.,
        TextParams {
            font,
            font_size: 44,
            color: WHITE,
            ..Default::default()
        },
    );

    let voice_val = if dub_ptbr {
        "< Portuguese (PT-BR) >"
    } else {
        "< English (Original) >"
    };
    let sub_val = if subtitles { "< ON >" } else { "< OFF >" };

    let rows: [(&str, Option<&str>, f32); 3] = [
        ("Phone Voice:", Some(voice_val), 305.),
        ("PT-BR Subtitles:", Some(sub_val), 385.),
        ("Back", None, 485.),
    ];
    for (i, &(label, value, y)) in rows.iter().enumerate() {
        let active = i == selected;
        let color = if active {
            WHITE
        } else {
            Color::new(0.75, 0.75, 0.75, 1.)
        };
        if active {
            instance(a, 450, 310., y - 9., 1.);
        }
        draw_text_ex(
            label,
            345.,
            y,
            TextParams {
                font,
                font_size: 28,
                color,
                ..Default::default()
            },
        );
        if let Some(val) = value {
            let vm = measure_text(val, font, 28, 1.);
            draw_text_ex(
                val,
                965. - vm.width,
                y,
                TextParams {
                    font,
                    font_size: 28,
                    color: if active {
                        Color::new(1., 0.92, 0.55, 1.)
                    } else {
                        color
                    },
                    ..Default::default()
                },
            );
        }
    }
    let hint = "Arrows / Click: adjust    ESC: Back";
    let htm = measure_text(hint, font, 20, 1.);
    draw_text_ex(
        hint,
        640. - htm.width / 2.,
        548.,
        TextParams {
            font,
            font_size: 20,
            color: Color::new(0.7, 0.7, 0.7, 1.),
            ..Default::default()
        },
    );
}

// Image-counter banks from application.json, objects 11, 105, 123, 141.
const NIGHT_DIGITS: [u32; 10] = [187, 191, 192, 193, 194, 195, 196, 197, 198, 199];
const POWER_DIGITS: [u32; 10] = [52, 81, 82, 84, 85, 86, 87, 123, 128, 146];
const HOUR_DIGITS: [u32; 10] = [249, 252, 253, 254, 255, 256, 257, 258, 259, 260];
const AI_DIGITS: [u32; 10] = [556, 557, 558, 559, 560, 561, 562, 563, 564, 565];

#[cfg(test)]
fn digit_handles(value: u32, bank: &[u32; 10]) -> Vec<u32> {
    value
        .to_string()
        .bytes()
        .map(|b| bank[(b - b'0') as usize])
        .collect()
}
/// Fusion numeric counters anchor the bottom right of their complete string.
fn counter(a: &mut Assets, mut value: u32, bank: &[u32; 10], right: f32, bottom: f32) {
    let mut handles = [0u32; 10];
    let mut len = 0usize;
    loop {
        handles[len] = bank[(value % 10) as usize];
        len += 1;
        value /= 10;
        if value == 0 || len == handles.len() {
            break;
        }
    }
    let slice = &handles[..len];
    let width: f32 = slice.iter().map(|&id| a.size(id).0).sum();
    let mut x = right - width;
    for &id in slice.iter().rev() {
        let (w, h) = a.size(id);
        a.sprite(id, x, bottom - h, 1.);
        x += w;
    }
}
pub fn draw_hud(a: &mut Assets, g: &Game) {
    if g.status == Status::PowerOut {
        return;
    }
    counter(
        a,
        if g.hour == 0 { 12 } else { g.hour as u32 },
        &HOUR_DIGITS,
        1185.,
        59.,
    );
    instance(a, 251, 1198., 31., 1.);
    instance(a, 447, 754., 74., 1.);
    counter(a, g.night as u32, &NIGHT_DIGITS, 1237., 89.);
    instance(a, 207, 106., 638., 1.);
    counter(a, (g.power / 10).max(0) as u32, &POWER_DIGITS, 221., 646.);
    instance(a, 208, -196., 632., 1.);
    instance(a, 189, 74., 674., 1.);
    // Picture-counter images contain the original complete coloured bars.
    if (1..=5).contains(&g.usage()) {
        a.sprite(
            [212, 213, 214, 456, 455][g.usage() as usize - 1],
            120.,
            657.,
            1.,
        );
    }
}
/// Title counter11 and its night-word sprite (groups51/52).
pub fn draw_title_continue(a: &mut Assets, night: u8) {
    instance(a, 475, 174., 512., 1.);
    counter(a, night as u32, &NIGHT_DIGITS, 263., 535.);
}
pub fn draw_night_card(a: &mut Assets, night: u8) {
    instance(
        a,
        [453, 454, 472, 473, 474, 446, 538][night.clamp(1, 7) as usize - 1],
        646.,
        318.,
        1.,
    );
}
/// Frame6 original digit positions and black scroll masks. Host supplies the
/// path movement offset; this avoids assuming an unobserved path-speed conversion.
pub fn draw_win(a: &mut Assets, roll_offset: f32) {
    let offset = roll_offset.clamp(0., 112.);
    instance(a, 350, 544., 298. - offset, 1.);
    instance(a, 352, 640., 296., 1.);
    instance(a, 351, 548., 408. - offset, 1.);
    instance(a, 357, 573., 440., 1.);
    instance(a, 357, 572., 224., 1.);
}
/// Frame4 static and its one-pass white blip sequence (object35 speed75).
pub fn draw_died(a: &mut Assets, t: f64) {
    static_overlay(a, t, 1.);
    let frames = 11.; // [23,23,23,4,25,6,8,9,10,21,22]
    if t < frames / 45. {
        let id = a.anim(35, 0, t, false);
        fullscreen(a, id, 1.);
    }
}
/// Frame5: raw window-space face (no Perspective extension in this frame),
/// then static and three coincident one-pass blips created on animation end.
pub fn draw_post_power_scare(a: &mut Assets, t: f64) {
    static_overlay(a, t, 1.);
    let end = 21. / 36.;
    if t < end {
        let id = a.anim(152, 0, t, false);
        a.sprite(id, 0., 0., 1.);
    } else if t - end < 11. / 45. {
        let id = a.anim(35, 0, t - end, false);
        for _ in 0..3 {
            fullscreen(a, id, 1.);
        }
    }
}

/// Flat panorama layer; kept separate so the host can apply Perspective.mfx.
pub fn draw_office_scene(a: &mut Assets, g: &Game, t: f64, pan: f32, halloween_props: bool) {
    let pan = pan.clamp(0., 320.);
    if g.status == Status::PowerOut {
        if g.power_phase >= 3 {
            return;
        }
        if g.power_phase == 2 && !g.power_face_lit {
            return;
        }
        let id = if g.power_phase == 1 && g.power_face_lit {
            305
        } else {
            304
        };
        a.sprite(id, -pan, 0., 1.);
        return;
    }
    let mut bg = 39;
    if g.lights[0] && g.light_flicker {
        bg = if g.rooms[1] == LEFT_DOOR { 225 } else { 58 };
    }
    if g.lights[1] && g.light_flicker {
        bg = if g.rooms[2] == RIGHT_DOOR { 227 } else { 127 };
    }
    a.sprite(bg, -pan, 0., 1.);
    let fan = [57, 59, 60][(t * 59.4) as usize % 3];
    instance(a, fan, 868. - pan, 400., 1.);
    let li = (g.door_amount(0) * 15.).round().clamp(0., 15.) as usize;
    let ri = (g.door_amount(1) * 15.).round().clamp(0., 15.) as usize;
    instance(a, DOOR_L[li], 72. - pan, -1., 1.);
    instance(a, DOOR_R[ri], 1270. - pan, -2., 1.);
    // Groups 91-94: door-open-button alt0=0 is open; the close click
    // increments it to 1 (group 96), selecting panel animation 12.
    let lp = match (g.doors[0], g.lights[0]) {
        (true, true) => 130,
        (true, false) => 124,
        (false, true) => 125,
        _ => 122,
    };
    let rp = match (g.doors[1], g.lights[1]) {
        (true, true) => 47,
        (true, false) => 135,
        (false, true) => 131,
        _ => 134,
    };
    instance(a, lp, 48. - pan, 390., 1.);
    instance(a, rp, 1546. - pan, 400., 1.);
    if halloween_props {
        a.sprite(608, -pan, -78., 1.);
        let pumpkin = a.anim(148, 0, t, true);
        instance(a, pumpkin, 734. - pan, 485., 1.);
    }
    if g.golden_present {
        instance(a, 573, 660. - pan, 478., 1.);
    }
}
pub fn draw_office_overlay(a: &mut Assets, g: &Game) {
    draw_hud(a, g);
    if g.status == Status::Playing {
        instance(a, 420, 554., 668., 1.);
    }
}
/// Animation selector derived from local office groups 24-80. Picture
/// substitutions use the simulation's monitor-frozen random_for_pic value.
/// Chica stare variants use the per-50ms alterable[5] roll (groups58-60/388).
fn camera_animation(g: &Game) -> Option<u32> {
    let b = g.rooms[1] == g.camera;
    let c = g.rooms[2] == g.camera;
    let f = g.rooms[0] == g.camera;
    Some(match g.camera {
        1 => {
            if b && c {
                17
            } else if !b && c {
                27
            } else if b && !c {
                41
            } else if f && g.random_for_pic <= 10 {
                54
            } else if f {
                42
            } else {
                60
            }
        }
        2 => {
            if c {
                if g.pose[2] == 2 {
                    55
                } else {
                    40
                }
            } else if b {
                if g.pose[1] == 2 {
                    29
                } else {
                    28
                }
            } else if f {
                61
            } else {
                13
            }
        }
        99 => {
            if g.foxy_stage >= 3 && g.random_for_pic <= 10 {
                73
            } else {
                [26, 48, 49, 50][g.foxy_stage.min(3) as usize]
            }
        }
        3 => {
            if g.foxy_stage == 4 {
                51
            } else if !g.cam2a_lit {
                14
            } else if b {
                33
            } else {
                15
            }
        }
        22 => {
            if b {
                if g.night >= 4 && g.stare_variant >= 29 {
                    59
                } else if g.night >= 4 && g.stare_variant >= 25 {
                    58
                } else {
                    30
                }
            } else if g.golden_state > 0 {
                74
            } else if g.random_for_pic < 2 {
                75
            } else {
                20
            }
        }
        33 => {
            if b {
                31
            } else {
                24
            }
        }
        4 => {
            if c {
                if g.pose[2] == 2 {
                    45
                } else {
                    39
                }
            } else if f {
                63
            } else if g.rooms[0] == 42 {
                25
            } else if g.random_for_pic == 99 {
                67
            } else if g.random_for_pic == 100 {
                68
            } else {
                25
            }
        }
        42 => {
            if c {
                if g.night >= 4 && g.stare_variant >= 29 {
                    57
                } else if g.night >= 4 && g.stare_variant >= 25 {
                    56
                } else {
                    38
                }
            } else if f {
                64
            } else if g.random_for_pic >= 97 {
                69 + (g.random_for_pic - 97) as u32
            } else {
                23
            }
        }
        5 => {
            if b {
                if g.random_for_pic <= 10 {
                    66
                } else {
                    32
                }
            } else if g.random_for_pic <= 5 {
                53
            } else {
                22
            }
        }
        7 => {
            if c {
                if g.pose[2] == 2 {
                    37
                } else {
                    36
                }
            } else if f {
                62
            } else {
                21
            }
        }
        _ => return None,
    })
}
pub fn draw_camera_scene(a: &mut Assets, g: &Game, t: f64) {
    if g.camera_disruption > 0 {
        return;
    }
    if let Some(anim) = camera_animation(g) {
        let id = a.anim(
            44,
            anim,
            if anim == 51 { g.foxy_elapsed() } else { t },
            true,
        );
        let tick = (t * 60.) as i32 % 840;
        let pan = match tick {
            0..=319 => tick,
            320..=419 => 320,
            420..=739 => 740 - tick,
            _ => 0,
        };
        a.sprite(id, -(pan as f32), 0., 1.);
    }
}
pub fn draw_camera_overlay(a: &mut Assets, g: &Game, t: f64) {
    static_overlay(a, t, 1. - g.static_alpha_coeff as f32 / 255.);
    if g.camera == 6 {
        instance(a, 42, 384., 69., 1.);
    }
    if ((t * 1.2) as usize).is_multiple_of(2) {
        instance(a, 7, 92., 76., 1.);
    }
    instance(a, 11, 0., -1., 1.);
    a.sprite(164, 848., 313., 1.);
    for (i, &(id, _, x, y)) in CAMERAS.iter().enumerate() {
        let active = id == g.camera && ((t * 3.) as usize).is_multiple_of(2);
        instance(a, if active { 166 } else { 167 }, x, y, 1.);
        instance(a, MAP_LABELS[i], LABEL_POS[i].0, LABEL_POS[i].1, 1.);
    }
    if let Some(i) = CAMERAS.iter().position(|x| x.0 == g.camera) {
        instance(a, LOCATIONS[i], 832., 292., 1.);
    }
    draw_hud(a, g);
    instance(a, 420, 554., 668., 1.);
}
pub fn draw_scare(a: &mut Assets, g: &Game) {
    let killer = g.jumpscare.unwrap_or(Killer::Freddy);
    let id = match killer {
        Killer::PowerOut => a.anim(152, 0, g.state_time, true),
        Killer::Golden => 548,
        k => {
            let looped = matches!(k, Killer::Bonnie | Killer::Chica);
            a.anim(44, k.animation() as u32, g.state_time, looped)
        }
    };
    // Kill images are 1600x720 scene art; preserve their original crop.
    let (w, _) = a.size(id);
    a.sprite(id, -((w - 1280.) * 0.5).max(0.), 0., 1.);
}
pub fn draw_custom(a: &mut Assets, ai: [u8; 4], selection: usize, show_selection: bool) {
    instance(a, 524, 448., 29., 1.);
    for (id, x) in [(527, 118.), (528, 403.), (529, 682.), (536, 957.)] {
        instance(a, id, x, 187., 1.);
    }
    for (id, x) in [(531, 140.), (535, 425.), (533, 714.), (534, 1004.)] {
        instance(a, id, x, 108., 1.);
    }
    for (i, x) in [118., 402., 684., 960.].into_iter().enumerate() {
        instance(a, 537, x, 425., 1.);
        if show_selection && i == selection {
            draw_rectangle_lines(x - 8., 435., 200., 72., 2., WHITE);
        }
        counter(
            a,
            ai[i] as u32,
            &AI_DIGITS,
            [267., 550., 832., 1112.][i],
            532.,
        );
        let left = [122., 406., 690., 969.][i];
        let right = [311., 593., 876., 1154.][i];
        instance(a, 542, left, 470., 1.);
        instance(a, 541, right, 470., 1.);
    }
    instance(a, 593, 116., 654., 1.);
    instance(a, 530, 1044., 603., 1.);
}

/// Frame3 mute-call sprite uses transparency coefficient50, not a host font.
pub fn draw_mute_call(a: &mut Assets) {
    instance(a, 481, 87., 37., 205. / 255.);
}

/// Layer3 Active21 is anchored at(0,0) by start-frame group15 and flickers
/// above the other presentation, without the layer0 Perspective transform.
pub fn draw_hallucination(a: &mut Assets, g: &Game) {
    if g.hallucination_visible {
        let id = a.anim(145, 0, g.hallucination_time, true);
        a.sprite(id, 0., 0., 1.);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_counter_banks_resolve_numeric_order_and_zero() {
        assert_eq!(digit_handles(12, &HOUR_DIGITS), vec![252, 253]);
        assert_eq!(digit_handles(99, &POWER_DIGITS), vec![146, 146]);
        assert_eq!(digit_handles(0, &POWER_DIGITS), vec![52]);
        assert_eq!(digit_handles(20, &AI_DIGITS), vec![558, 556]);
        assert_eq!(digit_handles(6, &NIGHT_DIGITS), vec![196]);
    }
}
