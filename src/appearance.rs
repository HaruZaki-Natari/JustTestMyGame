//! Modular character appearance (12+ layers) and procedural pixel-art
//! rendering. The same draw routine is used for the player, NPCs, the
//! character creator preview and the title-screen preview box.
//!
//! Layers: body/height, skin, hair style+color, face expression, beard,
//! scar, tattoos, headwear, eyewear, torso, arms/gloves, legs, footwear,
//! gear (backpack/scarf/kneepads), damage & blood/dirt visual states.

#![allow(dead_code)]

use crate::data::Rng;
use macroquad::prelude::*;

pub fn col(hex: u32) -> Color {
    Color::new(
        ((hex >> 16) & 0xFF) as f32 / 255.0,
        ((hex >> 8) & 0xFF) as f32 / 255.0,
        (hex & 0xFF) as f32 / 255.0,
        1.0,
    )
}
pub fn col_a(hex: u32, a: f32) -> Color {
    let mut c = col(hex);
    c.a = a;
    c
}
pub fn shade(hex: u32, f: f32) -> Color {
    let r = (((hex >> 16) & 0xFF) as f32 * f).min(255.0) / 255.0;
    let g = (((hex >> 8) & 0xFF) as f32 * f).min(255.0) / 255.0;
    let b = (((hex) & 0xFF) as f32 * f).min(255.0) / 255.0;
    Color::new(r, g, b, 1.0)
}

// ---------------------------------------------------------------- options
pub const BODY_TYPES: &[&str] = &["Slim", "Normal", "Athletic", "Heavy"];
pub const HAIR_STYLES: &[&str] = &[
    "Buzz Cut", "Pompadour", "Mullet", "Wolf Cut", "Rock Long", "Braids", "Mohawk", "Bald",
];
pub const EXPRESSIONS: &[&str] = &["Normal", "Angry", "Smug", "Hurt", "Determined"];
pub const BEARDS: &[&str] = &["Clean Shaven", "Stubble", "Full Beard", "Mustache"];
pub const SCARS: &[&str] = &["None", "Cheek Line", "Forehead Cross", "Jaw Scar"];
pub const TATTOOS: &[&str] = &["None", "Arm Sleeve", "Neck Script", "Face Markings"];
pub const HEADWEAR: &[&str] = &[
    "None", "Baseball Cap", "Beanie", "Motorcycle Helmet", "Police Cap", "Bandana",
];
pub const EYEWEAR: &[&str] = &[
    "None", "Sunglasses", "Glasses", "Medical Mask", "Bandana Mask", "Gas Mask", "Hockey Mask",
    "Clown Mask", "Headphones", "Earmuffs",
];
pub const TORSO: &[&str] = &[
    "T-Shirt", "Tank Top", "Hoodie", "Leather Jacket", "Dress Shirt", "Bulletproof Vest",
    "SWAT Armor", "Hooded Cloak",
];
pub const ARMS: &[&str] = &[
    "Bare Arms", "Leather Gloves", "Bandage Gloves", "Steel Bracers", "Watch & Bracelet",
];
pub const LEGS: &[&str] = &["Jeans", "Cargo Pants", "Track Pants", "Shorts"];
pub const FOOTWEAR: &[&str] = &["Sneakers", "Boots", "Combat Boots", "Barefoot"];
pub const GEAR: &[&str] = &[
    "None", "Backpack S", "Backpack M", "Backpack L", "Red Gang Scarf", "Blue Gang Scarf",
    "Knee Pads",
];

pub const SKIN_TONES: &[u32] = &[0xFFE8D0, 0xFFD9B0, 0xF0B98A, 0xC68642, 0x8D5524, 0x5C3A21];
pub const HAIR_COLORS: &[u32] = &[0x2A2226, 0x5C3A21, 0x8A5A2B, 0xC68642, 0xD8D8D8, 0xB03A2C, 0x3C6EA8, 0xE8E0C8];
/// The 14-swatch grid shown in the creator (white, black, browns, primaries...).
pub const COLOR_GRID: &[u32] = &[
    0xF2F4F6, 0x23272C, 0x5C3A21, 0xB03A2C, 0xE67E22, 0xD8C84A, 0x6FA84F,
    0x5FA8D8, 0x3C5A80, 0x8E5FA8, 0xE88BC0, 0xC89B72, 0xEDE0C8, 0x8A94A4,
];

// ---------------------------------------------------------------- struct
#[derive(Clone, Debug)]
pub struct Appearance {
    pub body_type: usize,
    pub skin: u32,
    pub hair_style: usize,
    pub hair_color: u32,
    pub expression: usize,
    pub beard: usize,
    pub scar: usize,
    pub tattoo: usize,
    pub headwear: usize,
    pub head_color: u32,
    pub eyewear: usize,
    pub torso: usize,
    pub torso_color: u32,
    pub arms: usize,
    pub legs: usize,
    pub legs_color: u32,
    pub footwear: usize,
    pub gear: usize,
    pub damage_state: bool,
    pub blood_dirt: bool,
}

impl Appearance {
    pub fn default() -> Self {
        Appearance {
            body_type: 1,
            skin: SKIN_TONES[1],
            hair_style: 3, // wolf cut
            hair_color: HAIR_COLORS[2],
            expression: 0,
            beard: 0,
            scar: 0,
            tattoo: 0,
            headwear: 0,
            head_color: 0x3C5A80,
            eyewear: 0,
            torso: 0,
            torso_color: 0x6B6F66, // gray tee like the reference art
            arms: 0,
            legs: 0,
            legs_color: 0x2E4A6B,
            footwear: 0,
            gear: 0,
            damage_state: false,
            blood_dirt: false,
        }
    }

    pub fn random(rng: &mut Rng) -> Self {
        Appearance {
            body_type: rng.idx(BODY_TYPES.len()),
            skin: SKIN_TONES[rng.idx(SKIN_TONES.len())],
            hair_style: rng.idx(HAIR_STYLES.len()),
            hair_color: HAIR_COLORS[rng.idx(HAIR_COLORS.len())],
            expression: rng.idx(EXPRESSIONS.len()),
            beard: rng.idx(BEARDS.len()),
            scar: rng.idx(SCARS.len()),
            tattoo: rng.idx(TATTOOS.len()),
            headwear: rng.idx(HEADWEAR.len()),
            head_color: COLOR_GRID[rng.idx(COLOR_GRID.len())],
            eyewear: rng.idx(EYEWEAR.len()),
            torso: rng.idx(TORSO.len()),
            torso_color: COLOR_GRID[rng.idx(COLOR_GRID.len())],
            arms: rng.idx(ARMS.len()),
            legs: rng.idx(LEGS.len()),
            legs_color: COLOR_GRID[rng.idx(COLOR_GRID.len())],
            footwear: rng.idx(FOOTWEAR.len()),
            gear: rng.idx(GEAR.len()),
            damage_state: rng.chance(0.3),
            blood_dirt: rng.chance(0.3),
        }
    }

    /// Aggregate charisma effect of the outfit on NPC reactions.
    pub fn charisma_bonus(&self) -> i32 {
        let mut v = 0;
        v += match self.torso { 4 => 2, 2 => 1, 3 => 1, 0 => 0, 1 => -1, 5 => -2, 6 => -3, 7 => -1, _ => 0 };
        v += match self.hair_style { 5 => 1, 4 => 1, 6 => -1, _ => 0 };
        v += match self.beard { 2 => -1, 3 => -1, _ => 0 };
        v += match self.tattoo { 3 => -2, 2 => -1, 1 => -1, _ => 0 };
        v += match self.headwear { 1 => 1, 3 => -1, 4 => -1, _ => 0 };
        v += match self.eyewear { 1 => 1, 4 => -1, 5 => -2, 6 => -2, 7 => -2, _ => 0 };
        v += match self.body_type { 2 => 1, 3 => -1, _ => 0 };
        v
    }

    /// Stealth effect: hoods/cloaks/masks help, armor hinders.
    pub fn stealth_bonus(&self) -> i32 {
        let mut v = 0;
        v += match self.torso { 2 => 1, 7 => 2, 5 => -1, 6 => -2, 1 => 1, _ => 0 };
        v += match self.headwear { 2 => 1, 5 => 1, _ => 0 };
        v += match self.eyewear { 1 => 1, 4 => 2, 5 => 1, _ => 0 };
        v += match self.legs { 2 => 1, 3 => 1, _ => 0 };
        v += match self.footwear { 3 => 1, _ => 0 };
        v
    }

    /// Fraction of incoming damage absorbed by clothing/armor.
    pub fn armor(&self) -> f32 {
        let mut a = 0.0f32;
        a += match self.torso { 5 => 0.18, 6 => 0.32, 2 => 0.04, 3 => 0.08, _ => 0.0 };
        a += match self.headwear { 3 => 0.08, _ => 0.0 };
        a += match self.arms { 3 => 0.05, _ => 0.0 };
        a += match self.gear { 6 => 0.04, _ => 0.0 };
        a.min(0.5)
    }

    pub fn identity_hidden(&self) -> bool {
        self.eyewear >= 4 || self.headwear == 3
    }

    /// 0 none, 1 red gang, 2 blue gang (from scarf gear).
    pub fn gang_faction(&self) -> u8 {
        match self.gear { 4 => 1, 5 => 2, _ => 0 }
    }

    pub fn backpack_bonus(&self) -> f32 {
        match self.gear { 1 => 6.0, 2 => 14.0, 3 => 26.0, _ => 0.0 }
    }

    /// Compact numeric tuple for saves.
    pub fn to_nums(&self) -> [i32; 20] {
        [
            self.body_type as i32, self.skin as i32, self.hair_style as i32,
            self.hair_color as i32, self.expression as i32, self.beard as i32,
            self.scar as i32, self.tattoo as i32, self.headwear as i32,
            self.head_color as i32, self.eyewear as i32, self.torso as i32,
            self.torso_color as i32, self.arms as i32, self.legs as i32,
            self.legs_color as i32, self.footwear as i32, self.gear as i32,
            self.damage_state as i32, self.blood_dirt as i32,
        ]
    }

    pub fn from_nums(n: &[i32]) -> Self {
        let mut a = Appearance::default();
        if n.len() < 20 {
            return a;
        }
        let g = |i: usize, max: usize| -> usize { (n[i].max(0) as usize).min(max - 1) };
        a.body_type = g(0, BODY_TYPES.len());
        a.skin = n[1] as u32;
        a.hair_style = g(2, HAIR_STYLES.len());
        a.hair_color = n[3] as u32;
        a.expression = g(4, EXPRESSIONS.len());
        a.beard = g(5, BEARDS.len());
        a.scar = g(6, SCARS.len());
        a.tattoo = g(7, TATTOOS.len());
        a.headwear = g(8, HEADWEAR.len());
        a.head_color = n[9] as u32;
        a.eyewear = g(10, EYEWEAR.len());
        a.torso = g(11, TORSO.len());
        a.torso_color = n[12] as u32;
        a.arms = g(13, ARMS.len());
        a.legs = g(14, LEGS.len());
        a.legs_color = n[15] as u32;
        a.footwear = g(16, FOOTWEAR.len());
        a.gear = g(17, GEAR.len());
        a.damage_state = n[18] != 0;
        a.blood_dirt = n[19] != 0;
        a
    }
}

// ---------------------------------------------------------------- drawing
#[derive(Clone, Copy)]
pub struct DrawParams {
    pub aim_angle: f32,
    /// -1 idle, otherwise 0..1 attack progress (windup -> strike -> recover)
    pub attack_t: f32,
    pub hurt_flash: f32,
    pub driving: bool,
    pub dead: bool,
    pub crouch: bool,
    pub weapon_color: u32,
    pub has_weapon: bool,
    pub gun: bool,
}

impl Default for DrawParams {
    fn default() -> Self {
        DrawParams {
            aim_angle: 0.0,
            attack_t: -1.0,
            hurt_flash: 0.0,
            driving: false,
            dead: false,
            crouch: false,
            weapon_color: 0x8A94A4,
            has_weapon: false,
            gun: false,
        }
    }
}

struct Painter {
    s: f32,
    flash: f32,
}

impl Painter {
    fn mix(&self, c: Color) -> Color {
        if self.flash <= 0.0 {
            return c;
        }
        let f = self.flash.min(1.0);
        Color::new(
            c.r + (1.0 - c.r) * f,
            c.g + (1.0 - c.g) * f,
            c.b + (1.0 - c.b) * f,
            c.a,
        )
    }
    /// Outlined pixel rect (x, y = top-left in world px, already scaled).
    fn rr(&self, x: f32, y: f32, w: f32, h: f32, c: Color) {
        draw_rectangle(x - 1.2 * self.s, y - 1.2 * self.s, w + 2.4 * self.s, h + 2.4 * self.s, self.mix(Color::new(0.07, 0.09, 0.12, 1.0)));
        draw_rectangle(x, y, w, h, self.mix(c));
    }
    fn r(&self, x: f32, y: f32, w: f32, h: f32, c: Color) {
        draw_rectangle(x, y, w, h, self.mix(c));
    }
    fn line(&self, x1: f32, y1: f32, x2: f32, y2: f32, t: f32, c: Color) {
        draw_line(x1, y1, x2, y2, t, self.mix(c));
    }
}

/// Draw a layered pixel character.
///
/// - `(x, y)` is the ground point under the feet.
/// - `facing` radians (0 = right, PI/2 = down in screen space).
/// - `walk_phase` accumulates while moving (leg/arm swing).
/// - `scale` 1.0 ≈ 54 px tall (creator previews use larger values).
#[allow(clippy::too_many_arguments)]
pub fn draw_character(
    x: f32, y: f32, scale: f32, app: &Appearance,
    facing: f32, walk_phase: f32, moving: bool,
    p: &DrawParams,
) {
    let s = scale;
    let pt = Painter { s, flash: p.hurt_flash };
    let dx = facing.cos();
    let dy = facing.sin();
    let back = dy < -0.45;
    let side = !back && dx.abs() >= dy.abs() * 0.9;
    let flip = dx < 0.0;

    // ground shadow
    draw_poly(x, y + 2.0 * s, 10, 13.0 * s, 0.0, Color::new(0.0, 0.0, 0.0, 0.32));

    if p.dead {
        // fallen body: horizontal silhouette + head
        let clegs = shade(app.legs_color, 0.9);
        pt.rr(x - 20.0 * s, y - 7.0 * s, 22.0 * s, 6.0 * s, clegs);
        pt.rr(x - 4.0 * s, y - 9.0 * s, 15.0 * s, 8.0 * s, shade(app.torso_color, 0.9));
        pt.rr(x + 10.0 * s, y - 8.0 * s, 9.0 * s, 8.0 * s, col(app.skin));
        pt.r(x + 13.0 * s, y - 5.0 * s, 2.0 * s, 2.0 * s, Color::new(0.1, 0.1, 0.1, 1.0));
        return;
    }

    let breathe = if moving { 0.0 } else { (walk_phase * 2.2).sin() * 0.7 * s };
    let crouch_drop = if p.crouch { 5.0 * s } else { 0.0 };
    let bob = if moving { (walk_phase * 2.0).abs().sin() * 1.6 * s } else { breathe };

    let body_w = [0.86f32, 1.0, 1.14, 1.30][app.body_type.min(3)];
    let leg_len = 17.0 * s;
    let torso_h = 19.0 * s;
    let head_w = 13.0 * s * (0.92 + body_w * 0.08);
    let head_h = 13.0 * s;

    let foot_y = y;
    let leg_top = foot_y - leg_len + crouch_drop * 0.4;
    let torso_top = leg_top - torso_h + bob + crouch_drop * 0.6;
    let head_bot = torso_top - 1.5 * s;
    let head_top = head_bot - head_h;

    let skin = col(app.skin);
    let torso_c = col(app.torso_color);
    let torso_dark = shade(app.torso_color, 0.72);
    let legs_c = col(app.legs_color);
    let shoe_c = match app.footwear {
        0 => col(0xE8ECF0),       // sneakers (white)
        1 => col(0x5C3A21),       // boots brown
        2 => col(0x2B2F36),       // combat boots
        _ => skin,                // barefoot
    };
    let swing = if moving { (walk_phase * 2.0).sin() } else { 0.0 };
    let leg_swing = swing * 4.5 * s;
    let arm_swing = swing * 3.5 * s;

    // ---- legs
    if !p.driving {
        let shorts = app.legs == 3;
        let leg_h = if shorts { leg_len * 0.62 } else { leg_len * 0.92 };
        let lw = 5.2 * s * body_w;
        let (lx1, lx2) = if side {
            let f = if flip { -1.0 } else { 1.0 };
            (x - lw * 0.4 + leg_swing * 0.6 * f, x - lw * 0.4 - leg_swing * 0.6 * f)
        } else {
            (x - lw * 0.95, x + lw * 0.35)
        };
        let lo1 = if side { leg_swing * 0.35 } else { swing.max(0.0) * 2.0 * s };
        let lo2 = if side { -leg_swing * 0.35 } else { (-swing).max(0.0) * 2.0 * s };
        for (lx, lo) in [(lx1, lo1), (lx2, lo2)] {
            pt.rr(lx, leg_top + lo * 0.3, lw, leg_h, legs_c);
            if shorts {
                pt.r(lx, leg_top + leg_h, lw, (leg_len * 0.3) * s, skin);
            }
            // shoe
            let sw = lw * 1.25;
            let sx = if side { lx + (if flip { -sw * 0.55 } else { 0.0 }) } else { lx - sw * 0.12 };
            pt.rr(sx, foot_y - 3.2 * s + lo, sw, 3.2 * s, shoe_c);
        }
        if app.gear == 6 {
            pt.r(x - 7.0 * s * body_w, leg_top + 2.0 * s, 6.0 * s, 5.0 * s, col(0x39434F));
            pt.r(x + 1.0 * s * body_w, leg_top + 2.0 * s, 6.0 * s, 5.0 * s, col(0x39434F));
        }
    }

    // ---- backpack (behind torso in back/side views)
    let pack = match app.gear { 1 => 8.0, 2 => 11.0, 3 => 14.0, _ => 0.0 } * s;
    if pack > 0.0 && (back || side) {
        let bx = if side { x - pack * 0.5 - (if flip { -9.0 * s } else { 9.0 * s }) } else { x - pack * 0.5 };
        pt.rr(bx, torso_top + 2.0 * s, pack, (torso_h + 4.0 * s) * (pack / (14.0 * s)).max(0.55), col(0x6B5136));
        pt.r(bx + 1.5 * s, torso_top + 4.0 * s, pack - 3.0 * s, 3.0 * s, col(0x8A6B45));
    }

    // ---- arms (behind torso for the far arm)
    let shoulder_y = torso_top + 3.5 * s;
    let shoulder_x = x;
    let arm_len = 15.0 * s;
    let sleeve_long = matches!(app.torso, 2 | 3 | 4 | 5 | 6 | 7);
    let arm_c = if sleeve_long { torso_dark } else { skin };
    let glove_c = match app.arms {
        1 => col(0x4A3320),
        2 => col(0xE8E2D2),
        3 => col(0x8A94A4),
        _ => skin,
    };
    let hand_c = if app.arms >= 1 && app.arms <= 3 { glove_c } else { skin };

    let draw_arm = |pt: &Painter, sx: f32, angle: f32, with_weapon: bool, far: bool| {
        let ex = sx + angle.cos() * arm_len * 0.72;
        let ey = shoulder_y + 4.0 * s + angle.sin() * arm_len * 0.72 + (if far { 1.5 * s } else { 0.0 });
        pt.line(sx, shoulder_y, ex, ey, (4.6f32 * s as f32 * body_w as f32), arm_c);
        pt.line(ex, ey, ex + angle.cos() * 3.5 * s, ey + angle.sin() * 3.5 * s, 4.0 * s, hand_c);
        if with_weapon && p.has_weapon {
            let hx = ex + angle.cos() * 3.5 * s;
            let hy = ey + angle.sin() * 3.5 * s;
            let wa = if p.attack_t >= 0.0 {
                let t = p.attack_t.min(1.0);
                let sweep = if t < 0.35 { -1.1 * (t / 0.35) } else if t < 0.55 { -1.1 + 2.2 * ((t - 0.35) / 0.2) } else { 1.1 - 1.1 * ((t - 0.55) / 0.45) };
                angle + sweep
            } else { angle };
            if p.gun {
                pt.line(hx, hy, hx + wa.cos() * 11.0 * s, hy + wa.sin() * 11.0 * s, 4.2 * s, col(p.weapon_color));
                pt.line(hx, hy, hx + wa.cos() * 4.0 * s, hy + wa.sin() * 4.0 * s, 5.2 * s, col(0x2B2F36));
            } else {
                pt.line(hx, hy, hx + wa.cos() * 13.0 * s, hy + wa.sin() * 13.0 * s, 3.6 * s, col(p.weapon_color));
                pt.line(hx + wa.cos() * 8.0 * s, hy + wa.sin() * 8.0 * s, hx + wa.cos() * 14.0 * s, hy + wa.sin() * 14.0 * s, 4.4 * s, shade(p.weapon_color, 1.25));
            }
        }
        (ex, ey)
    };

    let aim = p.aim_angle;
    if !side && !back {
        // far (left) arm swings naturally
        let a = 1.85 + arm_swing * 0.04;
        draw_arm(&pt, x - 8.0 * s * body_w, a, false, true);
    }

    // ---- torso
    let tw = 15.0 * s * body_w;
    pt.rr(x - tw * 0.5, torso_top, tw, torso_h, torso_c);
    // rim light on the right edge
    pt.r(x + tw * 0.5 - 2.2 * s, torso_top + 1.5 * s, 1.6 * s, torso_h - 3.0 * s, col_a(0xBFE4FF, 0.55));
    match app.torso {
        1 => { // tank: skin shoulders + strap
            pt.r(x - tw * 0.5, torso_top, tw, 3.0 * s, skin);
            pt.r(x - tw * 0.5, torso_top + 3.0 * s, tw, 2.0 * s, torso_dark);
        }
        2 => { // hoodie: pocket + zipper + hood behind neck
            pt.r(x - 4.5 * s, torso_top + torso_h - 6.0 * s, 9.0 * s, 4.5 * s, torso_dark);
            pt.r(x - 0.8 * s, torso_top + 1.0 * s, 1.6 * s, torso_h - 6.0 * s, shade(app.torso_color, 0.55));
            if !back { pt.r(x - 5.0 * s, torso_top - 1.0 * s, 10.0 * s, 3.0 * s, torso_dark); }
        }
        3 => { // leather jacket: shine + lapels + zipper
            pt.r(x - tw * 0.5 + 1.5 * s, torso_top + 2.0 * s, 4.0 * s, torso_h - 4.0 * s, col_a(0xD8E4EE, 0.35));
            pt.r(x - 1.0 * s, torso_top, 2.0 * s, torso_h, col(0xC8CCD2));
        }
        4 => { // dress shirt: collar + buttons
            pt.r(x - tw * 0.5, torso_top, tw, 2.4 * s, shade(app.torso_color, 1.18));
            for i in 0..3 { pt.r(x - 0.9 * s, torso_top + (5.0 + i as f32 * 4.5) * s, 1.8 * s, 1.8 * s, col(0xE8ECF0)); }
        }
        5 | 6 => { // vest / SWAT armor plates
            let plate = if app.torso == 6 { col(0x39434F) } else { col(0x4A5564) };
            pt.r(x - tw * 0.5 + 1.0 * s, torso_top + 3.0 * s, tw - 2.0 * s, torso_h - 6.0 * s, plate);
            pt.r(x - tw * 0.5 + 1.0 * s, torso_top + torso_h * 0.48, tw - 2.0 * s, 1.8 * s, shade(0x39434F, 1.5));
            if app.torso == 6 {
                pt.r(x - tw * 0.5 + 1.5 * s, torso_top + 4.0 * s, 5.0 * s, 2.2 * s, col(0xF2B544));
                pt.r(x + tw * 0.5 - 6.5 * s, torso_top + 4.0 * s, 5.0 * s, 2.2 * s, col(0x3C6EA8));
            }
        }
        7 => { // cloak
            pt.rr(x - tw * 0.62, torso_top - 1.0 * s, tw * 1.24, torso_h + 5.0 * s, shade(app.torso_color, 0.8));
            pt.r(x - tw * 0.5, torso_top, tw, torso_h, torso_c);
        }
        _ => { // tee shading
            pt.r(x - tw * 0.5, torso_top + torso_h - 2.5 * s, tw, 2.5 * s, torso_dark);
        }
    }
    if pack > 0.0 && !back && !side {
        pt.r(x - tw * 0.5 + 1.5 * s, torso_top + 1.0 * s, 2.5 * s, torso_h - 3.0 * s, col(0x4A3826));
        pt.r(x + tw * 0.5 - 4.0 * s, torso_top + 1.0 * s, 2.5 * s, torso_h - 3.0 * s, col(0x4A3826));
    }
    if app.gear == 4 || app.gear == 5 {
        let c = if app.gear == 4 { col(0xC23C3C) } else { col(0x3C6EA8) };
        pt.r(x - 5.5 * s * body_w, torso_top + 0.5 * s, 11.0 * s * body_w, 3.2 * s, c);
        pt.r(x + (if flip { -6.0 } else { 3.0 }) * s, torso_top + 3.5 * s, 2.6 * s, 5.0 * s, c);
    }
    if app.tattoo == 2 {
        pt.r(x - 3.0 * s, torso_top - 1.5 * s, 6.0 * s, 2.0 * s, col(0x23272C));
    }
    // blood / dirt / damage visual states
    if app.blood_dirt {
        let spots = [(0.3f32, 0.35f32, 0x7A1E1E), (-0.25, 0.6, 0x5C1414), (0.15, 0.8, 0xA06A3C), (-0.35, 0.3, 0x7A4A28)];
        for (fx, fy, c) in spots {
            pt.r(x + fx * tw - 1.6 * s, torso_top + fy * torso_h, 3.2 * s, 3.4 * s, col(c));
        }
    }
    if app.damage_state {
        pt.r(x - tw * 0.3, torso_top + 1.0 * s, 4.0 * s, 1.6 * s, col(0x6E4A8A));
        pt.r(x + tw * 0.18, torso_top + torso_h * 0.55, 3.4 * s, 1.6 * s, col(0x6E4A8A));
    }

    // ---- near arm (weapon arm aims)
    let near_sx = if side { x + (if flip { -2.0 } else { 2.0 }) * s } else { x + 8.0 * s * body_w };
    let arm_angle = if p.has_weapon || p.gun { aim } else if side { 1.65 + arm_swing * 0.05 } else { 1.7 - arm_swing * 0.05 };
    draw_arm(&pt, near_sx, arm_angle, true, false);
    if app.arms == 4 {
        pt.r(near_sx + 2.0 * s, shoulder_y + 8.0 * s, 3.0 * s, 2.0 * s, col(0xC8A84B));
    }

    // ---- head
    let hx = x - head_w * 0.5;
    pt.rr(hx, head_top, head_w, head_h, skin);
    // rim light
    pt.r(hx + head_w - 2.0 * s, head_top + 1.5 * s, 1.4 * s, head_h - 3.0 * s, col_a(0xCFE8FF, 0.5));

    let hair_c = col(app.hair_color);
    let hair_d = shade(app.hair_color, 0.75);
    let face_x_off = if side { if flip { -2.0 * s } else { 1.0 * s } } else { 0.0 };
    let eye_y = head_top + head_h * 0.52;

    if !back {
        // eyes
        let eye_c = col(0x1C2129);
        if side {
            pt.r(hx + head_w * 0.5 + face_x_off, eye_y, 2.2 * s, 3.0 * s, eye_c);
            pt.r(hx + head_w * 0.5 + face_x_off + 5.0 * s, eye_y, 2.2 * s, 3.0 * s, eye_c);
        } else {
            pt.r(hx + head_w * 0.22, eye_y, 2.4 * s, 3.2 * s, eye_c);
            pt.r(hx + head_w * 0.68, eye_y, 2.4 * s, 3.2 * s, eye_c);
        }
        // brows by expression
        let brow_y = eye_y - 3.4 * s;
        match app.expression {
            1 => { // angry
                pt.line(hx + head_w * 0.16, brow_y + 1.6 * s, hx + head_w * 0.38, brow_y - 0.6 * s, 1.8 * s, hair_d);
                pt.line(hx + head_w * 0.84, brow_y + 1.6 * s, hx + head_w * 0.62, brow_y - 0.6 * s, 1.8 * s, hair_d);
            }
            2 => { // smug: one raised
                pt.r(hx + head_w * 0.18, brow_y - 1.2 * s, head_w * 0.2, 1.8 * s, hair_d);
                pt.r(hx + head_w * 0.62, brow_y + 0.8 * s, head_w * 0.2, 1.8 * s, hair_d);
            }
            3 => { // hurt: wincing brows + grimace
                pt.line(hx + head_w * 0.18, brow_y - 0.8 * s, hx + head_w * 0.38, brow_y + 1.2 * s, 1.8 * s, hair_d);
                pt.line(hx + head_w * 0.82, brow_y - 0.8 * s, hx + head_w * 0.62, brow_y + 1.2 * s, 1.8 * s, hair_d);
            }
            _ => {
                pt.r(hx + head_w * 0.18, brow_y, head_w * 0.22, 1.8 * s, hair_d);
                pt.r(hx + head_w * 0.60, brow_y, head_w * 0.22, 1.8 * s, hair_d);
            }
        }
        // mouth
        let my = head_top + head_h * 0.82;
        match app.expression {
            1 => pt.line(hx + head_w * 0.38, my, hx + head_w * 0.62, my, 1.7 * s, col(0x6E3A2E)),
            2 => pt.line(hx + head_w * 0.36, my - 1.0 * s, hx + head_w * 0.64, my + 0.6 * s, 1.7 * s, col(0x6E3A2E)),
            3 => pt.line(hx + head_w * 0.36, my + 1.0 * s, hx + head_w * 0.64, my - 1.0 * s, 1.7 * s, col(0x6E3A2E)),
            _ => pt.r(hx + head_w * 0.42, my, head_w * 0.16, 1.4 * s, col(0x8A5A44)),
        }
        // scar
        match app.scar {
            1 => pt.line(hx + head_w * 0.66, eye_y + 3.0 * s, hx + head_w * 0.78, eye_y + 6.5 * s, 1.5 * s, col(0xC89BAA)),
            2 => {
                pt.line(hx + head_w * 0.3, head_top + 2.0 * s, hx + head_w * 0.55, head_top + 4.5 * s, 1.5 * s, col(0xC89BAA));
                pt.line(hx + head_w * 0.55, head_top + 2.0 * s, hx + head_w * 0.3, head_top + 4.5 * s, 1.5 * s, col(0xC89BAA));
            }
            3 => pt.line(hx + head_w * 0.5, my - 1.0 * s, hx + head_w * 0.72, my + 2.0 * s, 1.5 * s, col(0xC89BAA)),
            _ => {}
        }
        if app.damage_state {
            pt.r(hx + head_w * 0.14, eye_y + 3.5 * s, 3.4 * s, 2.4 * s, col_a(0x7A5A9E, 0.85));
        }
        if app.tattoo == 3 {
            pt.r(hx + head_w * 0.2, head_top + 2.0 * s, 3.0 * s, 3.0 * s, col(0x23272C));
            pt.r(hx + head_w * 0.76, eye_y + 4.5 * s, 2.6 * s, 2.6 * s, col(0x23272C));
        }
        // beard
        match app.beard {
            1 => pt.r(hx + 1.5 * s, head_top + head_h * 0.68, head_w - 3.0 * s, head_h * 0.26, col_a(app.hair_color, 0.55)),
            2 => {
                pt.rr(hx + 1.0 * s, head_top + head_h * 0.6, head_w - 2.0 * s, head_h * 0.36, hair_d);
                pt.r(hx + head_w * 0.36, head_top + head_h * 0.78, head_w * 0.28, 2.0 * s, col(0x6E3A2E));
            }
            3 => pt.r(hx + head_w * 0.3, head_top + head_h * 0.74, head_w * 0.4, 2.2 * s, hair_d),
            _ => {}
        }
    }

    // ---- hair (under headwear)
    let hair_top_h = match app.hair_style {
        0 => 3.0 * s,                    // buzz
        1 => 6.5 * s,                    // pompadour
        6 => 7.0 * s,                    // mohawk
        7 => 0.0,                        // bald
        _ => 5.0 * s,
    };
    if app.hair_style != 7 && app.headwear != 3 {
        if app.hair_style == 6 {
            pt.rr(x - 2.2 * s, head_top - hair_top_h + 2.0 * s, 4.4 * s, hair_top_h + 3.0 * s, hair_c);
        } else {
            pt.rr(hx - 0.8 * s, head_top - (hair_top_h - 3.0 * s).max(0.0), head_w + 1.6 * s, hair_top_h + 2.5 * s, hair_c);
        }
        match app.hair_style {
            2 => { // mullet: back strip
                pt.r(hx - 0.5 * s, head_top + 3.0 * s, 3.0 * s, head_h + 2.0 * s, hair_d);
                pt.r(hx + head_w - 2.5 * s, head_top + 3.0 * s, 3.0 * s, head_h + 2.0 * s, hair_d);
                if back { pt.r(hx, head_top + 3.0 * s, head_w, head_h * 0.8, hair_d); }
            }
            3 => { // wolf cut: jagged side tufts
                for i in 0..3 {
                    pt.r(hx - 1.0 * s, head_top + (3.0 + i as f32 * 3.2) * s, 2.6 * s, 2.4 * s, hair_c);
                    pt.r(hx + head_w - 1.6 * s, head_top + (3.5 + i as f32 * 3.2) * s, 2.6 * s, 2.4 * s, hair_c);
                }
            }
            4 => { // rock long
                pt.r(hx - 1.2 * s, head_top + 2.0 * s, 3.4 * s, head_h + 5.0 * s, hair_d);
                pt.r(hx + head_w - 2.2 * s, head_top + 2.0 * s, 3.4 * s, head_h + 5.0 * s, hair_d);
                if back { pt.r(hx, head_top + 2.0 * s, head_w, head_h + 4.0 * s, hair_d); }
            }
            5 => { // braids
                for i in 0..4 {
                    let yy = head_top + (4.0 + i as f32 * 3.4) * s;
                    pt.r(hx - 1.8 * s, yy, 3.4 * s, 2.6 * s, if i % 2 == 0 { hair_c } else { hair_d });
                    pt.r(hx + head_w - 1.6 * s, yy, 3.4 * s, 2.6 * s, if i % 2 == 0 { hair_d } else { hair_c });
                }
            }
            1 => { // pompadour shine
                pt.r(hx + 2.0 * s, head_top - hair_top_h + 1.0 * s, head_w * 0.4, 1.8 * s, col_a(0xFFFFFF, 0.35));
            }
            _ => {}
        }
        if app.hair_style == 7 {
            pt.r(hx + head_w * 0.2, head_top + 1.5 * s, 3.0 * s, 1.6 * s, col_a(0xFFFFFF, 0.4));
        }
    }

    // ---- headwear
    let hc = col(app.head_color);
    match app.headwear {
        1 => { // baseball cap
            pt.rr(hx - 1.0 * s, head_top - 2.5 * s, head_w + 2.0 * s, 6.0 * s, hc);
            let brim_x = if back { hx + 1.0 * s } else if side { if flip { hx - 5.0 * s } else { hx + head_w - 1.0 * s } } else { hx - 1.0 * s };
            let brim_w = if back { head_w - 2.0 * s } else if side { 6.0 * s } else { head_w + 2.0 * s };
            pt.r(brim_x, head_top + 2.5 * s, brim_w, 2.2 * s, shade(app.head_color, 0.75));
        }
        2 => { // beanie
            pt.rr(hx - 1.0 * s, head_top - 1.5 * s, head_w + 2.0 * s, 6.5 * s, hc);
            pt.r(hx - 1.0 * s, head_top + 4.5 * s, head_w + 2.0 * s, 2.2 * s, shade(app.head_color, 0.7));
            pt.circle_poly(x, head_top - 2.0 * s, 2.0 * s, col(0xE8ECF0));
        }
        3 => { // motorcycle helmet (covers most of the head)
            pt.rr(hx - 1.5 * s, head_top - 2.0 * s, head_w + 3.0 * s, head_h + 2.0 * s, hc);
            pt.r(hx - 1.5 * s, head_top + head_h * 0.42, head_w + 3.0 * s, 3.5 * s, col(0x14181E));
            pt.r(hx + head_w - 3.0 * s, head_top + 1.0 * s, 2.0 * s, head_h * 0.7, col_a(0xCFE8FF, 0.5));
        }
        4 => { // police cap
            pt.rr(hx - 1.0 * s, head_top - 2.0 * s, head_w + 2.0 * s, 5.5 * s, col(0x232E42));
            pt.r(hx - 1.0 * s, head_top + 3.0 * s, head_w + 2.0 * s, 2.0 * s, col(0x14181E));
            pt.r(x - 1.2 * s, head_top - 0.5 * s, 2.4 * s, 2.4 * s, col(0xF2B544));
        }
        5 => { // bandana
            pt.r(hx - 1.0 * s, head_top + 1.5 * s, head_w + 2.0 * s, 3.6 * s, hc);
            pt.r(hx + head_w - 0.5 * s, head_top + 4.0 * s, 3.0 * s, 4.0 * s, shade(app.head_color, 0.8));
        }
        _ => {}
    }

    // ---- eyewear / face gear
    if !back || matches!(app.eyewear, 8) {
        match app.eyewear {
            1 => { // sunglasses
                pt.r(hx + 1.0 * s, eye_y - 1.0 * s, head_w - 2.0 * s, 3.6 * s, col(0x14181E));
                pt.r(hx + 3.0 * s, eye_y - 0.2 * s, 4.0 * s, 1.2 * s, col_a(0xBFE4FF, 0.7));
            }
            2 => { // glasses
                pt.ring_poly(hx + head_w * 0.3, eye_y + 1.4 * s, 3.4 * s, col(0x39434F));
                pt.ring_poly(hx + head_w * 0.72, eye_y + 1.4 * s, 3.4 * s, col(0x39434F));
                pt.line(hx + head_w * 0.4, eye_y + 1.2 * s, hx + head_w * 0.6, eye_y + 1.2 * s, 1.4 * s, col(0x39434F));
            }
            3 => { // medical mask
                pt.r(hx + 2.0 * s, head_top + head_h * 0.62, head_w - 4.0 * s, head_h * 0.3, col(0xBFE0EE));
                pt.line(hx + 3.0 * s, head_top + head_h * 0.7, hx + head_w - 3.0 * s, head_top + head_h * 0.7, 1.2 * s, col(0x8FC0D8));
            }
            4 => { // bandana mask
                pt.r(hx + 1.0 * s, head_top + head_h * 0.6, head_w - 2.0 * s, head_h * 0.34, col(0x8A3A3A));
                pt.r(hx + 1.0 * s, head_top + head_h * 0.6, head_w - 2.0 * s, 2.0 * s, col(0xA84A4A));
            }
            5 => { // gas mask
                pt.r(hx + 1.0 * s, head_top + head_h * 0.55, head_w - 2.0 * s, head_h * 0.4, col(0x4A5564));
                pt.circle_poly(hx + head_w * 0.3, eye_y + 1.0 * s, 2.6 * s, col(0xBFE4FF));
                pt.circle_poly(hx + head_w * 0.7, eye_y + 1.0 * s, 2.6 * s, col(0xBFE4FF));
                pt.circle_poly(x, head_top + head_h * 0.86, 3.0 * s, col(0x8A94A4));
            }
            6 => { // hockey mask
                pt.rr(hx + 0.5 * s, head_top + 1.0 * s, head_w - 1.0 * s, head_h - 1.0 * s, col(0xEDEEF2));
                pt.r(hx + head_w * 0.22, eye_y, 3.0 * s, 2.0 * s, col(0x14181E));
                pt.r(hx + head_w * 0.62, eye_y, 3.0 * s, 2.0 * s, col(0x14181E));
                pt.r(hx + head_w * 0.35, head_top + head_h * 0.82, head_w * 0.3, 1.8 * s, col(0x14181E));
            }
            7 => { // clown mask
                pt.rr(hx + 0.5 * s, head_top + 1.0 * s, head_w - 1.0 * s, head_h - 1.0 * s, col(0xF4F1EA));
                pt.circle_poly(x, head_top + head_h * 0.62, 2.4 * s, col(0xC23C3C));
                pt.r(hx + head_w * 0.2, eye_y, 2.8 * s, 1.8 * s, col(0x14181E));
                pt.r(hx + head_w * 0.64, eye_y, 2.8 * s, 1.8 * s, col(0x14181E));
                pt.line(hx + head_w * 0.3, head_top + head_h * 0.82, hx + head_w * 0.7, head_top + head_h * 0.82, 1.6 * s, col(0xC23C3C));
            }
            8 => { // headphones
                pt.ring_poly(x, head_top + 3.0 * s, head_w * 0.52, col(0x23272C));
                pt.rr(hx - 1.5 * s, head_top + head_h * 0.35, 3.4 * s, 6.0 * s, col(0x39434F));
                pt.rr(hx + head_w - 1.9 * s, head_top + head_h * 0.35, 3.4 * s, 6.0 * s, col(0x39434F));
            }
            9 => { // earmuffs
                pt.rr(hx - 1.5 * s, eye_y - 1.0 * s, 3.4 * s, 4.5 * s, col(0x8A5A44));
                pt.rr(hx + head_w - 1.9 * s, eye_y - 1.0 * s, 3.4 * s, 4.5 * s, col(0x8A5A44));
                pt.line(hx + 1.0 * s, head_top + 1.0 * s, hx + head_w - 1.0 * s, head_top + 1.0 * s, 1.6 * s, col(0x6E4A34));
            }
            _ => {}
        }
    }
}

// small helpers on Painter via extension-like impl blocks
impl Painter {
    fn circle_poly(&self, x: f32, y: f32, r: f32, c: Color) {
        draw_circle(x, y, r, self.mix(c));
    }
    fn ring_poly(&self, x: f32, y: f32, r: f32, c: Color) {
        draw_circle_lines(x, y, r, 1.4 * self.s, self.mix(c));
    }
}
