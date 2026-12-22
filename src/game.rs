//! Chaos District v0.1 — main loop, world simulation, combat, vehicles,
//! dynamic random events, mobile HUD, menus and saves.
//!
//! Everything is driven from `run()` (async only for macroquad file/audio
//! IO). Simulation code is synchronous and allocation-light: particles,
//! projectiles and NPCs are pooled/capped to hold 60 FPS on mid phones.

#![allow(dead_code)]

use crate::appearance::*;
use crate::data::*;
use crate::world::*;
use macroquad::file::{load_file, set_pc_assets_folder};
use macroquad::audio::{load_sound, play_sound_once, set_sound_volume, Sound};
use macroquad::prelude::*;

// ------------------------------------------------------------------ consts
pub const ROLE_CIVILIAN: u8 = 0;
pub const ROLE_GANGSTER: u8 = 1;
pub const ROLE_POLICE: u8 = 2;
pub const ROLE_SHOPKEEPER: u8 = 3;
pub const ROLE_RICH: u8 = 4;
pub const ROLE_WORKER: u8 = 5;
pub const ROLE_MEDIC: u8 = 6;
pub const ROLE_LUNATIC: u8 = 7;
pub const ROLE_HUNTER: u8 = 8;
pub const ROLE_FIREFIGHTER: u8 = 9;

pub const REP_POLICE: usize = 0;
pub const REP_RED: usize = 1;
pub const REP_BLUE: usize = 2;
pub const REP_CIVILIAN: usize = 3;
pub const REP_WORKER: usize = 4;

pub const MAX_NPCS: usize = 52;
pub const MAX_PARTICLES_HIGH: usize = 750;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    Title,
    Creator,
    Settings,
    Credits,
    Playing,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Overlay {
    None,
    Bag,
    Shop,
    Dialog,
    Perks,
    Pause,
    Busted,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Context {
    None,
    Vehicle(usize),
    Trash(usize),
    PropPickup(usize),
    Talk(u32),
    ShopDoor(usize),
    HouseDoor(usize),
    Station(usize),
    Loot(usize),
    Airdrop,
    VanSafe,
    LibraryShelf(usize),
}

#[derive(Clone, Debug)]
pub struct Settings {
    pub music: f32,
    pub sfx: f32,
    pub shake: bool,
    pub dmg_numbers: bool,
    pub quality: u8, // 0 low 1 med 2 high
}

impl Default for Settings {
    fn default() -> Self {
        Settings { music: 0.7, sfx: 0.9, shake: true, dmg_numbers: true, quality: 1 }
    }
}

#[derive(Clone, Debug)]
pub struct Player {
    pub name: String,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub angle: f32,
    pub aim: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub stamina: f32,
    pub stats: [f32; 9],
    pub stat_prog: [f32; 9],
    pub xp: f32,
    pub level: i32,
    pub perk_points: i32,
    pub perks: Vec<String>,
    pub cash: i32,
    pub weapons: Vec<WeaponInst>,
    pub equipped: usize,
    pub items: Vec<(String, i32)>,
    pub appearance: Appearance,
    pub wanted: f32,
    pub reload_t: f32,
    pub attack_cd: f32,
    pub attack_t: f32,
    pub hurt_t: f32,
    pub walk_phase: f32,
    pub moving: bool,
    pub crouch: bool,
    pub dodge_t: f32,
    pub dodge_dx: f32,
    pub dodge_dy: f32,
    pub in_vehicle: Option<usize>,
    pub dirty: f32, // 0..1 visual filth from fights
    pub action_t: f32,
    pub action_kind: u8, // 0 none 1 exercise 2 rummage 3 read 4 repair
    pub action_arg: usize,
    pub buffs: Vec<(usize, f32, f32)>, // stat, amount, secs left
    pub reputation: [f32; 5],
    pub quest: Option<Quest>,
    pub last_damage_t: f32,
    pub death_busted: bool,
    pub combo: i32,
}

#[derive(Clone, Debug)]
pub struct Quest {
    pub kind: u8, // 0 deliver package 1 fetch food 2 steal car 3 beat gangster
    pub x: f32,
    pub y: f32,
    pub reward: i32,
    pub giver: String,
    pub stage: i32,
    pub car_kind: u8,
}

#[derive(Clone, Debug)]
pub struct Npc {
    pub id: u32,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub role: u8,
    pub faction: u8, // gang 1 red 2 blue
    pub hp: f32,
    pub max_hp: f32,
    pub state: u8, // 0 wander 1 flee 2 fight 3 chase 4 dead 5 idle/work 6 phone 7 drive
    pub tx: f32,
    pub ty: f32,
    pub target: i32, // -1 player, >=0 npc id, -2 none
    pub weapon: usize,
    pub appearance: Appearance,
    pub name: String,
    pub walk_phase: f32,
    pub moving: bool,
    pub hurt_t: f32,
    pub attack_cd: f32,
    pub aim: f32,
    pub angle: f32,
    pub speed: f32,
    pub home_x: f32,
    pub home_y: f32,
    pub shop_bldg: i32,
    pub wait_t: f32,
    pub alert_t: f32,
    pub react_cooldown: f32,
    pub corpse_t: f32,
    pub driver_of: i32,
    pub event_owned: bool,
}

#[derive(Clone, Debug)]
pub struct Projectile {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub z: f32,
    pub vz: f32,
    pub dmg: f32,
    pub from_player: bool,
    pub owner: i32, // -1 player else npc id
    pub life: f32,
    pub kind: u8, // 0 bullet 1 rocket 2 thrown 3 junk 4 flame
    pub blast: f32,
    pub weapon: usize,
}

#[derive(Clone, Debug)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub life: f32,
    pub max_life: f32,
    pub size: f32,
    pub color: u32,
    pub alpha: f32,
    pub kind: u8, // 0 square 1 circle 2 line streak
}

#[derive(Clone, Debug)]
pub struct FireZone {
    pub x: f32,
    pub y: f32,
    pub r: f32,
    pub timer: f32,
    pub dps: f32,
    pub hostile: bool, // false = colored smoke (airdrop)
}

#[derive(Clone, Debug)]
pub struct LootDrop {
    pub x: f32,
    pub y: f32,
    pub kind: LootKind,
    pub bob: f32,
    pub life: f32,
}

#[derive(Clone, Debug)]
pub struct ActiveEvent {
    pub kind: u8,
    pub x: f32,
    pub y: f32,
    pub timer: f32,
    pub stage: i32,
    pub joined_damage: f32,
    pub checkpoint: usize,
    pub bet: i32,
    pub van_safe_hp: f32,
    pub loot_taken: i32,
}

#[derive(Clone, Debug)]
pub struct ShopEntry {
    pub weapon: i32, // >=0 weapon idx else -1
    pub item: i32,   // >=0 item idx else -1
    pub price: i32,
    pub label: String,
}

pub struct TouchInfo {
    pub id: u64,
    pub x: f32,
    pub y: f32,
    pub phase: u8, // 0 started 1 moved 2 ended 3 cancelled
}

pub struct Game {
    rng: Rng,
    world: World,
    vehicles: Vec<Vehicle>,
    player: Player,
    npcs: Vec<Npc>,
    next_npc_id: u32,
    projectiles: Vec<Projectile>,
    particles: Vec<Particle>,
    fires: Vec<FireZone>,
    loot: Vec<LootDrop>,
    dmg_numbers: Vec<(f32, f32, String, f32, u32)>,

    screen: Screen,
    overlay: Overlay,
    settings: Settings,
    settings_from_pause: bool,
    show_help: bool,

    // creator
    creator_tab: usize,
    creator_facing: f32,
    creator_slot: i32,

    // input
    touches: Vec<TouchInfo>,
    pressed_pts: Vec<(f32, f32)>,
    held_pts: Vec<(f32, f32)>,
    move_touch: Option<(u64, f32, f32, f32, f32)>, // id, ox, oy, x, y
    aim_touch: Option<(u64, f32, f32, f32, f32)>,
    aim_active: bool,
    aim_angle: f32,
    aim_mag: f32,

    // camera/fx
    cam_x: f32,
    cam_y: f32,
    shake_t: f32,
    shake_mag: f32,
    hitstop_t: f32,

    // world state
    time_min: f32, // 0..1440
    weather: u8,   // 0 clear 1 rain 2 storm
    weather_t: f32,
    pity: f32,
    wanted_seen_t: f32,
    crime_recent_t: f32,
    police_spawn_t: f32,
    autosave_t: f32,
    run_time: f32,

    // event system
    event: Option<ActiveEvent>,
    event_cd: f32,
    banner: String,
    banner_t: f32,
    explosion_queue: Vec<(f32, f32, f32, f32, bool)>,

    // interaction / menus
    context: Context,
    context_label: String,
    dialog_npc: Option<u32>,
    dialog_text: String,
    shop_bldg: Option<usize>,
    shop_entries: Vec<ShopEntry>,
    bag_tab: u8, // 0 weapons 1 items 2 craft
    bag_scroll: usize,
    toasts: Vec<(String, f32)>,
    crouch_toggle: bool,

    combo: i32,
    combo_t: f32,
    burst_left: i32,
    burst_t: f32,

    // persistence
    save_data: [Option<String>; 4],
    pending_save: Option<(i32, String)>,
    pending_load_slot: Option<i32>,
    has_run: bool,
    should_quit: bool,
    title_t: f32,

    // assets
    snd: Vec<Option<Sound>>,
    tex: Vec<Option<Texture2D>>,
    music_t: f32,
    ambient_t: f32,
    stick_fire: Option<f32>,
    pending_deletes: Vec<String>,
    shake_ox: f32,
    shake_oy: f32,
    want_dodge: bool,
}

const SND_CLICK: usize = 0;
const SND_SHOOT: usize = 1;
const SND_SHOOT_BIG: usize = 2;
const SND_EXPLOSION: usize = 3;
const SND_HIT: usize = 4;
const SND_SWING: usize = 5;
const SND_HURT: usize = 6;
const SND_RELOAD: usize = 7;
const SND_PICKUP: usize = 8;
const SND_COIN: usize = 9;
const SND_CASH: usize = 10;
const SND_LEVELUP: usize = 11;
const SND_THROW: usize = 12;
const SND_MUSIC: usize = 13;

// texture indices
const TX_STICK_BASE: usize = 0;
const TX_STICK_KNOB: usize = 1;
const TX_AIM_BASE: usize = 2;
const TX_MELEE: usize = 3;
const TX_RELOAD: usize = 4;
const TX_DODGE: usize = 5;
const TX_GRENADE: usize = 6;
const TX_SWAP: usize = 7;
const TX_INTERACT: usize = 8;
const TX_LOOT: usize = 9;
const TX_ENTER_VEHICLE: usize = 10;
const TX_EXIT_VEHICLE: usize = 11;
const TX_PICKUP: usize = 12;
const TX_CRAFT: usize = 13;
const TX_REPAIR: usize = 14;
const TX_GAS: usize = 15;
const TX_BRAKE: usize = 16;
const TX_DRIFT: usize = 17;
const TX_HEAL: usize = 18;
const TX_PAUSE: usize = 19;
const TX_SLOT: usize = 20;

const PLAYER_NAMES: &[&str] = &[
    "PLAYER_01", "MAYHEM_KID", "NEON_ROGUE", "STREET_KING", "CHAOS_CAT",
    "DIZZY_FIST", "VELVET_RIOT", "NIGHT_RAMBLER",
];

fn dist(x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    let dx = x2 - x1;
    let dy = y2 - y1;
    (dx * dx + dy * dy).sqrt()
}

fn angle_to(x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    (y2 - y1).atan2(x2 - x1)
}

fn angle_diff(a: f32, b: f32) -> f32 {
    let mut d = (a - b) % (std::f32::consts::TAU);
    if d > std::f32::consts::PI {
        d -= std::f32::consts::TAU;
    }
    if d < -std::f32::consts::PI {
        d += std::f32::consts::TAU;
    }
    d.abs()
}

fn clamp_mag(x: f32, y: f32, max: f32) -> (f32, f32) {
    let m = (x * x + y * y).sqrt();
    if m <= max || m == 0.0 {
        (x, y)
    } else {
        (x / m * max, y / m * max)
    }
}

fn fresh_player(app: Appearance, name: String) -> Player {
    let mut p = Player {
        name,
        x: 1640.0,
        y: 1240.0,
        vx: 0.0,
        vy: 0.0,
        angle: std::f32::consts::FRAC_PI_2,
        aim: 0.0,
        hp: 100.0,
        max_hp: 100.0,
        stamina: 100.0,
        stats: [3.0, 3.0, 3.0, 3.0, 3.0, 3.0, 2.0, 2.0, 1.0],
        stat_prog: [0.0; 9],
        xp: 0.0,
        level: 1,
        perk_points: 0,
        perks: Vec::new(),
        cash: 85,
        weapons: vec![WeaponInst::new(weapon_by_name("Fists"))],
        equipped: 0,
        items: vec![
            ("burger".to_string(), 1),
            ("bandage".to_string(), 1),
            ("ammo_light".to_string(), 24),
        ],
        appearance: app,
        wanted: 0.0,
        reload_t: 0.0,
        attack_cd: 0.0,
        attack_t: -1.0,
        hurt_t: 0.0,
        walk_phase: 0.0,
        moving: false,
        crouch: false,
        dodge_t: 0.0,
        dodge_dx: 0.0,
        dodge_dy: 0.0,
        in_vehicle: None,
        dirty: 0.0,
        action_t: 0.0,
        action_kind: 0,
        action_arg: 0,
        buffs: Vec::new(),
        reputation: [0.0; 5],
        quest: None,
        last_damage_t: 99.0,
        death_busted: false,
        combo: 0,
    };
    p.max_hp = 100.0 + soft(p.stats[STAT_END]) * 4.0;
    p.hp = p.max_hp;
    p
}

impl Game {
    fn new() -> Game {
        let world = World::generate(987654321);
        let mut g = Game {
            rng: Rng::new(13579),
            world,
            vehicles: Vec::new(),
            player: fresh_player(Appearance::default(), "PLAYER_01".to_string()),
            npcs: Vec::new(),
            next_npc_id: 1,
            projectiles: Vec::new(),
            particles: Vec::new(),
            fires: Vec::new(),
            loot: Vec::new(),
            dmg_numbers: Vec::new(),
            screen: Screen::Title,
            overlay: Overlay::None,
            settings: Settings::default(),
            settings_from_pause: false,
            show_help: false,
            creator_tab: 0,
            creator_facing: std::f32::consts::FRAC_PI_2,
            creator_slot: 1,
            touches: Vec::new(),
            pressed_pts: Vec::new(),
            held_pts: Vec::new(),
            move_touch: None,
            aim_touch: None,
            aim_active: false,
            aim_angle: 0.0,
            aim_mag: 0.0,
            cam_x: 1640.0,
            cam_y: 1240.0,
            shake_t: 0.0,
            shake_mag: 0.0,
            hitstop_t: 0.0,
            time_min: 10.0 * 60.0,
            weather: 0,
            weather_t: 240.0,
            pity: 0.0,
            wanted_seen_t: 0.0,
            crime_recent_t: 0.0,
            police_spawn_t: 0.0,
            autosave_t: 0.0,
            run_time: 0.0,
            event: None,
            event_cd: 35.0,
            banner: String::new(),
            banner_t: 0.0,
            explosion_queue: Vec::new(),
            context: Context::None,
            context_label: String::new(),
            dialog_npc: None,
            dialog_text: String::new(),
            shop_bldg: None,
            shop_entries: Vec::new(),
            bag_tab: 0,
            bag_scroll: 0,
            toasts: Vec::new(),
            crouch_toggle: false,
            combo: 0,
            combo_t: 0.0,
            burst_left: 0,
            burst_t: 0.0,
            save_data: [None, None, None, None],
            pending_save: None,
            pending_load_slot: None,
            has_run: false,
            should_quit: false,
            title_t: 0.0,
            snd: Vec::new(),
            tex: Vec::new(),
            music_t: 0.0,
            ambient_t: 2.0,
            stick_fire: None,
            pending_deletes: Vec::new(),
            shake_ox: 0.0,
            shake_oy: 0.0,
            want_dodge: false,
        };
        g.spawn_initial_vehicles();
        g.spawn_initial_npcs();
        g
    }

    fn particle_cap(&self) -> usize {
        match self.settings.quality {
            0 => 260,
            1 => 480,
            _ => MAX_PARTICLES_HIGH,
        }
    }

    fn toast(&mut self, msg: &str) {
        self.toasts.push((msg.to_string(), 4.0));
        if self.toasts.len() > 4 {
            self.toasts.remove(0);
        }
    }

    fn banner_show(&mut self, msg: &str) {
        self.banner = msg.to_string();
        self.banner_t = 5.0;
    }

    fn play(&self, idx: usize) {
        if let Some(Some(s)) = self.snd.get(idx) {
            set_sound_volume(s, self.settings.sfx);
            play_sound_once(s);
        }
    }

    fn shake(&mut self, mag: f32, t: f32) {
        if self.settings.shake {
            self.shake_mag = self.shake_mag.max(mag);
            self.shake_t = self.shake_t.max(t);
        }
    }

    fn has_perk(&self, id: &str) -> bool {
        self.player.perks.iter().any(|p| p == id)
    }

    /// Effective stat = base + active buffs (stats themselves are uncapped).
    fn stat(&self, idx: usize) -> f32 {
        let mut v = self.player.stats[idx];
        for (s, amt, _) in &self.player.buffs {
            if *s == idx {
                v += amt;
            }
        }
        v
    }

    fn gain_stat_xp(&mut self, idx: usize, amount: f32) {
        let mult = if idx == STAT_INT && self.has_perk("bookworm") { 1.6 } else { 1.0 };
        self.player.stat_prog[idx] += amount * mult;
        let need = 8.0 + self.player.stats[idx] * 1.4;
        if self.player.stat_prog[idx] >= need {
            self.player.stat_prog[idx] -= need;
            self.player.stats[idx] += 1.0;
            let nm = STAT_NAMES[idx];
            self.toast(&format!("+1 {}", nm.to_uppercase()));
            self.gain_xp(6.0);
        }
    }

    fn gain_xp(&mut self, amount: f32) {
        self.player.xp += amount;
        let need = 90.0 * (self.player.level as f32).powf(1.3);
        if self.player.xp >= need {
            self.player.xp -= need;
            self.player.level += 1;
            self.player.perk_points += 1;
            self.player.hp = (self.player.hp + 25.0).min(self.player.max_hp);
            self.play(SND_LEVELUP);
            self.toast(&format!("LEVEL UP! You are now level {}", self.player.level));
            self.toast("Spend perk points in PAUSE > Character & Perks");
            self.burst_particles(self.player.x, self.player.y - 20.0, 26, 0xF2B544, 130.0, 0.7);
        }
    }

    fn burst_particles(&mut self, x: f32, y: f32, n: i32, color: u32, speed: f32, life: f32) {
        let cap = self.particle_cap();
        for _ in 0..n {
            if self.particles.len() >= cap {
                return;
            }
            let a = self.rng.range(0.0, std::f32::consts::TAU);
            let sp = self.rng.range(speed * 0.3, speed);
            self.particles.push(Particle {
                x, y,
                vx: a.cos() * sp,
                vy: a.sin() * sp - 20.0,
                life: 0.0,
                max_life: life * self.rng.range(0.5, 1.2),
                size: self.rng.range(2.0, 5.0),
                color,
                alpha: 1.0,
                kind: 0,
            });
        }
    }

    fn spawn_tracer(&mut self, x: f32, y: f32, angle: f32, speed: f32, color: u32) {
        if self.particles.len() >= self.particle_cap() {
            return;
        }
        self.particles.push(Particle {
            x, y,
            vx: angle.cos() * speed,
            vy: angle.sin() * speed,
            life: 0.0,
            max_life: 0.09,
            size: 2.2,
            color,
            alpha: 0.9,
            kind: 2,
        });
    }
}

// ------------------------------------------------------------------ struct patches (death state)
impl Game {
    fn npc_index_by_id(&self, id: u32) -> Option<usize> {
        self.npcs.iter().position(|n| n.id == id)
    }
}

// ------------------------------------------------------------------ spawning
const CIV_NAMES: &[&str] = &[
    "Marta", "Devon", "Priya", "Kaito", "Lupe", "Omar", "Nina", "Felix", "Rosa", "Jasper",
    "Auntie Bee", "Tommy Two-Fingers", "Sable", "Rico", "Ingrid", "Enzo", "Marigold", "Stitches",
];
const CAR_COLORS: &[u32] = &[0xC2544A, 0x4A7AC2, 0xE8C84A, 0x6FA84F, 0xD8DEE6, 0x39434F, 0xC97B3C, 0x8E5FA8];

impl Game {
    fn make_appearance_for(&mut self, role: u8, faction: u8) -> Appearance {
        let mut app = Appearance::random(&mut self.rng);
        match role {
            ROLE_GANGSTER => {
                app.torso = if self.rng.chance(0.5) { 2 } else { 0 };
                app.torso_color = if faction == 1 { 0xB03A2C } else { 0x2C5AA8 };
                app.gear = if faction == 1 { 4 } else { 5 };
                app.headwear = self.rng.idx(3);
            }
            ROLE_POLICE => {
                app.torso = 5; // vest
                app.torso_color = 0x232E42;
                app.headwear = 4; // police cap
                app.legs_color = 0x232E42;
                app.expression = 1;
                app.beard = self.rng.idx(2);
            }
            ROLE_RICH => {
                app.torso = 4;
                app.torso_color = *self.rng.pick(&[0xEDE0C8, 0xF2B544, 0x8E5FA8, 0xF2F4F6]);
                app.hair_style = self.rng.idx(4);
                app.eyewear = if self.rng.chance(0.5) { 1 } else { 0 };
            }
            ROLE_WORKER => {
                app.torso = 5;
                app.torso_color = 0xE67E22;
                app.headwear = if self.rng.chance(0.6) { 1 } else { 0 };
                app.legs_color = 0x5C5138;
            }
            ROLE_MEDIC => {
                app.torso = 4;
                app.torso_color = 0xF2F4F6;
                app.legs_color = 0x3C5A80;
            }
            ROLE_SHOPKEEPER => {
                app.torso = self.rng.idx(5);
            }
            ROLE_FIREFIGHTER => {
                app.torso = 6;
                app.torso_color = 0xC2483C;
                app.headwear = 3;
            }
            _ => {}
        }
        app
    }

    fn make_npc(&mut self, role: u8, faction: u8, x: f32, y: f32) -> Npc {
        let app = self.make_appearance_for(role, faction);
        let id = self.next_npc_id;
        self.next_npc_id += 1;
        let weapon = match role {
            ROLE_POLICE => weapon_by_name(if self.rng.chance(0.7) { "9mm Pistol" } else { "Stun Baton" }),
            ROLE_GANGSTER => {
                if self.rng.chance(0.55) {
                    *self.rng.pick(&[weapon_by_name("Steel Pipe"), weapon_by_name("Wooden Bat"), weapon_by_name("Machete"), weapon_by_name("Crowbar")])
                } else {
                    *self.rng.pick(&[weapon_by_name("9mm Pistol"), weapon_by_name("Revolver"), weapon_by_name("Folding SMG")])
                }
            }
            ROLE_RICH => weapon_by_name("Fists"),
            ROLE_LUNATIC => weapon_by_name("Traffic Sign"),
            ROLE_HUNTER => weapon_by_name("Pump Shotgun"),
            ROLE_FIREFIGHTER => weapon_by_name("Fire Extinguisher"),
            _ => {
                if self.rng.chance(0.25) { weapon_by_name("Pocket Knife") } else { weapon_by_name("Fists") }
            }
        };
        let (hp, speed) = match role {
            ROLE_POLICE => (120.0 + self.rng.range(0.0, 40.0), 105.0),
            ROLE_GANGSTER => (95.0 + self.rng.range(0.0, 50.0), self.rng.range(95.0, 125.0)),
            ROLE_RICH => (75.0, 78.0),
            ROLE_LUNATIC => (260.0, 150.0),
            ROLE_HUNTER => (150.0, 120.0),
            _ => (85.0 + self.rng.range(0.0, 30.0), self.rng.range(80.0, 115.0)),
        };
        Npc {
            id, x, y, vx: 0.0, vy: 0.0,
            role, faction,
            hp, max_hp: hp,
            state: 0,
            tx: x, ty: y,
            target: -2,
            weapon,
            appearance: app,
            name: CIV_NAMES[self.rng.idx(CIV_NAMES.len())].to_string(),
            walk_phase: self.rng.range(0.0, 6.0),
            moving: false,
            hurt_t: 0.0,
            attack_cd: self.rng.range(0.2, 1.0),
            aim: 0.0,
            angle: self.rng.range(0.0, 6.28),
            speed,
            home_x: x, home_y: y,
            shop_bldg: -1,
            wait_t: self.rng.range(0.0, 3.0),
            alert_t: 0.0,
            react_cooldown: 0.0,
            corpse_t: 0.0,
            driver_of: -1,
            event_owned: false,
        }
    }

    fn random_open_point(&mut self, cx: f32, cy: f32, radius: f32) -> (f32, f32) {
        for _ in 0..12 {
            let x = (cx + self.rng.range(-radius, radius)).clamp(60.0, WORLD_W - 60.0);
            let y = (cy + self.rng.range(-radius, radius)).clamp(60.0, WORLD_H - 60.0);
            if self.world.building_at(x, y).is_none() {
                let mut blocked = false;
                for p in &self.world.props {
                    if p.solid() && dist(x, y, p.x, p.y) < p.radius() + 18.0 {
                        blocked = true;
                        break;
                    }
                }
                if !blocked {
                    return (x, y);
                }
            }
        }
        (cx.clamp(60.0, WORLD_W - 60.0), cy.clamp(60.0, WORLD_H - 60.0))
    }

    fn spawn_initial_npcs(&mut self) {
        // civilians spread over the city
        for _ in 0..20 {
            let cx = self.rng.range(200.0, WORLD_W - 200.0);
            let cy = self.rng.range(200.0, WORLD_H - 200.0);
            let (x, y) = self.random_open_point(cx, cy, 250.0);
            let n = self.make_npc(ROLE_CIVILIAN, 0, x, y);
            self.npcs.push(n);
        }
        // gang turfs: red in slums, blue downtown/industrial edge
        for _ in 0..5 {
            let (x, y) = self.random_open_point(500.0, 1900.0, 350.0);
            let n = self.make_npc(ROLE_GANGSTER, 1, x, y);
            self.npcs.push(n);
        }
        for _ in 0..5 {
            let (x, y) = self.random_open_point(2100.0, 1300.0, 350.0);
            let n = self.make_npc(ROLE_GANGSTER, 2, x, y);
            self.npcs.push(n);
        }
        // police patrols
        for _ in 0..4 {
            let (x, y) = self.random_open_point(1900.0, 1200.0, 500.0);
            let n = self.make_npc(ROLE_POLICE, 0, x, y);
            self.npcs.push(n);
        }
        // rich folks
        for _ in 0..3 {
            let (x, y) = self.random_open_point(600.0, 400.0, 300.0);
            let n = self.make_npc(ROLE_RICH, 0, x, y);
            self.npcs.push(n);
        }
        // workers
        for _ in 0..4 {
            let (x, y) = self.random_open_point(2600.0, 1900.0, 350.0);
            let n = self.make_npc(ROLE_WORKER, 0, x, y);
            self.npcs.push(n);
        }
        // medics near hospital
        let (x, y) = self.random_open_point(1650.0, 900.0, 200.0);
        let n = self.make_npc(ROLE_MEDIC, 0, x, y);
        self.npcs.push(n);
        // shopkeepers at shop doors
        let shop_idxs: Vec<usize> = self.world.buildings.iter().enumerate()
            .filter(|(_, b)| b.kind == BLD_SHOP)
            .map(|(i, _)| i)
            .collect();
        let take = shop_idxs.len().min(10);
        for k in 0..take {
            let bi = shop_idxs[(k * 3) % shop_idxs.len().max(1)];
            let (x, y) = (self.world.buildings[bi].door_x(), self.world.buildings[bi].door_y());
            let mut n = self.make_npc(ROLE_SHOPKEEPER, 0, x, y);
            n.shop_bldg = bi as i32;
            n.state = 5;
            n.home_x = x;
            n.home_y = y;
            self.npcs.push(n);
        }
    }

    fn spawn_initial_vehicles(&mut self) {
        // parked cars along road edges
        for _ in 0..24 {
            let vertical = self.rng.chance(0.5);
            let line = self.rng.int(0, 7) as f32 * ROAD_STEP;
            let along = self.rng.range(120.0, if vertical { WORLD_H - 120.0 } else { WORLD_W - 120.0 });
            let lane = self.rng.pick(&[-26.0, 26.0]);
            let (x, y, angle) = if vertical {
                (line + lane, along, std::f32::consts::FRAC_PI_2)
            } else {
                (along, line + lane, 0.0)
            };
            if self.world.building_at(x, y).is_some() {
                continue;
            }
            let kind = *self.rng.pick(&[0u8, 0, 0, 9, 9, 2, 1, 3, 8]);
            let hp = vehicle_max_hp(kind);
            self.vehicles.push(Vehicle {
                x, y, angle, vx: 0.0, vy: 0.0, kind,
                color: CAR_COLORS[self.rng.idx(CAR_COLORS.len())],
                hp, max_hp: hp, driver_npc: -1, parked: true,
                throttle: 0.0, steering: 0.0, smoke_t: 0.0, wrecked: false,
            });
        }
        // moving traffic with drivers
        for _ in 0..7 {
            let vertical = self.rng.chance(0.5);
            let line = self.rng.int(1, 6) as f32 * ROAD_STEP;
            let off = self.rng.pick(&[-20.0, 20.0]);
            let (x, y, angle) = if vertical {
                (line + off, self.rng.range(300.0, WORLD_H - 300.0), std::f32::consts::FRAC_PI_2)
            } else {
                (self.rng.range(300.0, WORLD_W - 300.0), line + off, 0.0)
            };
            let kind = *self.rng.pick(&[0u8, 9, 1, 3]);
            let hp = vehicle_max_hp(kind);
            let idx = self.vehicles.len();
            self.vehicles.push(Vehicle {
                x, y, angle, vx: 0.0, vy: 0.0, kind,
                color: CAR_COLORS[self.rng.idx(CAR_COLORS.len())],
                hp, max_hp: hp, driver_npc: -2, parked: false,
                throttle: 0.0, steering: 0.0, smoke_t: 0.0, wrecked: false,
            });
            let mut driver = self.make_npc(ROLE_CIVILIAN, 0, x, y);
            driver.state = 7;
            driver.driver_of = idx as i32;
            let did = driver.id;
            self.npcs.push(driver);
            self.vehicles[idx].driver_npc = did as i32;
        }
    }

    fn add_event_npc(&mut self, role: u8, faction: u8, x: f32, y: f32) -> u32 {
        let mut n = self.make_npc(role, faction, x, y);
        n.event_owned = true;
        let id = n.id;
        self.npcs.push(n);
        id
    }
}

// ------------------------------------------------------------------ inventory
impl Game {
    fn item_count(&self, id: &str) -> i32 {
        self.player.items.iter().filter(|(i, _)| i == id).map(|(_, q)| *q).sum()
    }

    fn add_item(&mut self, id: &str, qty: i32) {
        if qty <= 0 {
            return;
        }
        for it in self.player.items.iter_mut() {
            if it.0 == id {
                it.1 += qty;
                return;
            }
        }
        self.player.items.push((id.to_string(), qty));
    }

    fn remove_item(&mut self, id: &str, qty: i32) -> bool {
        if self.item_count(id) < qty {
            return false;
        }
        let mut left = qty;
        let mut i = 0;
        while i < self.player.items.len() && left > 0 {
            if self.player.items[i].0 == id {
                let take = left.min(self.player.items[i].1);
                self.player.items[i].1 -= take;
                left -= take;
                if self.player.items[i].1 <= 0 {
                    self.player.items.remove(i);
                    continue;
                }
            }
            i += 1;
        }
        true
    }

    fn weight_total(&self) -> f32 {
        let mut w: f32 = self.player.weapons.iter().map(|x| WEAPONS[x.def].weight).sum();
        for (id, q) in &self.player.items {
            w += ITEMS[item_by_id(id)].weight * (*q as f32);
        }
        w
    }

    fn weight_capacity(&self) -> f32 {
        16.0 + soft(self.stat(STAT_STR)) * 1.1 + soft(self.stat(STAT_END)) * 0.7
            + self.player.appearance.backpack_bonus()
    }

    fn has_weapon_def(&self, def: usize) -> bool {
        self.player.weapons.iter().any(|w| w.def == def)
    }

    fn add_weapon(&mut self, def: usize) -> bool {
        let d = &WEAPONS[def];
        if d.kind == WeaponKind::Throwable || d.kind == WeaponKind::Explosive {
            for w in self.player.weapons.iter_mut() {
                if w.def == def {
                    w.count += 1;
                    return true;
                }
            }
        }
        if self.player.weapons.len() >= 10 {
            return false;
        }
        self.player.weapons.push(WeaponInst::new(def));
        true
    }

    fn equipped_def(&self) -> &'static WeaponDef {
        &WEAPONS[self.player.weapons[self.player.equipped.min(self.player.weapons.len() - 1)].def]
    }

    fn reserve_ammo(&self, ammo: u8) -> i32 {
        let id = ammo_item(ammo);
        if id.is_empty() { 0 } else { self.item_count(id) }
    }

    fn heal_player(&mut self, amt: f32) {
        self.player.hp = (self.player.hp + amt).min(self.player.max_hp);
    }

    fn use_item(&mut self, id: &str) {
        let def = &ITEMS[item_by_id(id)];
        match def.kind {
            ItemKind::Food | ItemKind::Drink => {
                let mut heal = def.heal;
                if heal < 0.0 && self.has_perk("iron_stomach") {
                    heal *= 0.3;
                }
                self.heal_player(heal);
                if def.stat >= 0 {
                    let dur = def.buff_secs * if self.has_perk("iron_stomach") { 1.5 } else { 1.0 };
                    let st = def.stat as usize;
                    self.player.buffs.retain(|(s, _, _)| *s != st);
                    self.player.buffs.push((st, def.stat_amt, dur));
                }
                self.remove_item(id, 1);
                self.play(SND_PICKUP);
                self.toast(&format!("Ate {}", def.name));
                if id == "rotten_burger" && self.rng.chance(0.4) {
                    self.toast("Ugh... that was a mistake.");
                }
            }
            ItemKind::Med => {
                self.heal_player(def.heal);
                self.player.dirty = (self.player.dirty - 0.3).max(0.0);
                self.remove_item(id, 1);
                self.play(SND_PICKUP);
                self.toast(&format!("Used {}", def.name));
            }
            ItemKind::Book => {
                if def.stat >= 0 {
                    self.gain_stat_xp(def.stat as usize, 15.0);
                    self.toast(&format!("Reading: {} (+{} XP)", def.name, STAT_NAMES[def.stat as usize]));
                }
                self.remove_item(id, 1);
                self.play(SND_PICKUP);
            }
            ItemKind::Ammo => {
                self.toast("Ammo reloads automatically");
            }
            _ => {
                self.toast(&format!("{} is useful for crafting/repairs", def.name));
            }
        }
    }
}

// ------------------------------------------------------------------ crime & wanted
impl Game {
    fn add_wanted(&mut self, amount: f32) {
        let mut a = amount;
        if self.player.appearance.identity_hidden() {
            a *= 0.45;
        }
        if self.player.crouch && self.stat(STAT_STEALTH) > 4.0 {
            a *= 0.7;
        }
        self.player.wanted = (self.player.wanted + a).clamp(0.0, 5.0);
    }

    fn rep_change(&mut self, idx: usize, amt: f32) {
        self.player.reputation[idx] = (self.player.reputation[idx] + amt).clamp(-100.0, 100.0);
    }

    fn count_witnesses(&self, x: f32, y: f32, radius: f32) -> i32 {
        let mut n = 0;
        for npc in &self.npcs {
            if npc.state == 4 {
                continue;
            }
            if dist(x, y, npc.x, npc.y) < radius {
                n += 1;
            }
        }
        n
    }

    /// Register a player crime. Returns witness count. severity ~0.3 petty .. 3 violent.
    fn register_crime(&mut self, severity: f32, x: f32, y: f32, radius: f32) -> i32 {
        let px = self.player.x;
        let py = self.player.y;
        let mut witnesses = 0;
        let mut nearest_phone: Option<usize> = None;
        for (i, npc) in self.npcs.iter().enumerate() {
            if npc.state == 4 || npc.state == 7 {
                continue;
            }
            let d = dist(x, y, npc.x, npc.y);
            if d >= radius {
                continue;
            }
            // line of sight: blocked if midpoint inside a building
            let mx = (x + npc.x) * 0.5;
            let my = (y + npc.y) * 0.5;
            if self.world.building_at(mx, my).is_some() {
                continue;
            }
            witnesses += 1;
            if nearest_phone.is_none() && npc.role != ROLE_POLICE && npc.role != ROLE_GANGSTER {
                nearest_phone = Some(i);
            }
        }
        let _ = (px, py);
        if witnesses == 0 {
            self.add_wanted(severity * 0.22);
        } else {
            self.add_wanted(severity * (0.55 + witnesses as f32 * 0.12));
            self.police_spawn_t = self.police_spawn_t.min(self.rng.range(4.0, 9.0));
            self.rep_change(REP_POLICE, -severity * 2.0);
            if let Some(i) = nearest_phone {
                if self.npcs[i].state != 2 {
                    self.npcs[i].state = 6; // phone-in animation
                    self.npcs[i].wait_t = self.rng.range(2.0, 3.5);
                }
            }
        }
        self.crime_recent_t = 10.0;
        witnesses
    }

    fn alert_nearby(&mut self, x: f32, y: f32, radius: f32) {
        for npc in self.npcs.iter_mut() {
            if npc.state == 4 {
                continue;
            }
            if dist(x, y, npc.x, npc.y) < radius && npc.state != 7 {
                npc.alert_t = 4.0;
                if npc.role == ROLE_CIVILIAN || npc.role == ROLE_RICH {
                    if npc.state != 2 {
                        npc.state = 1;
                    }
                }
            }
        }
    }
}

// ------------------------------------------------------------------ damage
impl Game {
    fn damage_building(&mut self, idx: usize, dmg: f32, by_player: bool) {
        if idx >= self.world.buildings.len() || self.world.buildings[idx].destroyed {
            return;
        }
        self.world.buildings[idx].hp -= dmg;
        let (x, y, destroyed) = {
            let b = &self.world.buildings[idx];
            (b.cx(), b.cy(), b.hp <= 0.0)
        };
        self.burst_particles(x, y, 6, 0xB8AC96, 120.0, 0.5);
        if destroyed {
            self.world.buildings[idx].destroyed = true;
            self.world.buildings[idx].hp = 0.0;
            self.burst_particles(x, y, 46, 0x9A8F7A, 220.0, 0.9);
            self.burst_particles(x, y, 20, 0x6E6258, 140.0, 1.2);
            self.shake(7.0, 0.35);
            self.play(SND_EXPLOSION);
            if by_player {
                self.toast("Building demolished!");
                self.gain_stat_xp(STAT_STR, 0.8);
                self.gain_xp(4.0);
                self.register_crime(1.4, x, y, 380.0);
            }
            for _ in 0..self.rng.int(1, 3) {
                self.loot.push(LootDrop {
                    x: x + self.rng.range(-50.0, 50.0),
                    y: y + self.rng.range(-40.0, 40.0),
                    kind: LootKind::Item("scrap", self.rng.int(1, 2)),
                    bob: 0.0, life: 90.0,
                });
            }
        }
    }

    fn damage_prop(&mut self, idx: usize, dmg: f32, by_player: bool) {
        if idx >= self.world.props.len() || self.world.props[idx].broken {
            return;
        }
        self.world.props[idx].hp -= dmg;
        let (x, y, kind, destroyed) = {
            let p = &self.world.props[idx];
            (p.x, p.y, p.kind, p.hp <= 0.0)
        };
        if destroyed {
            self.world.props[idx].broken = true;
            self.burst_particles(x, y, 14, 0xC8A84B, 150.0, 0.6);
            self.play(SND_HIT);
            if kind == 8 {
                // gas tank: chain explosion
                self.explosion_queue.push((x, y, 130.0, 85.0, by_player));
            }
            if kind == 1 || kind == 2 {
                // bins spill loot
                if self.rng.chance(0.6) {
                    self.loot.push(LootDrop {
                        x: x + self.rng.range(-16.0, 16.0),
                        y: y + self.rng.range(-12.0, 12.0),
                        kind: LootKind::Item(*self.rng.pick(&["scrap", "cloth", "bottle_empty"]), 1),
                        bob: 0.0, life: 60.0,
                    });
                }
            }
            if by_player {
                self.gain_stat_xp(STAT_COMBAT, 0.15);
            }
        }
    }

    fn damage_vehicle(&mut self, idx: usize, dmg: f32, by_player: bool) {
        if idx >= self.vehicles.len() {
            return;
        }
        if self.vehicles[idx].wrecked {
            return;
        }
        self.vehicles[idx].hp -= dmg;
        let (x, y, dead) = {
            let v = &self.vehicles[idx];
            (v.x, v.y, v.hp <= 0.0)
        };
        self.burst_particles(x, y, 5, 0xF2B544, 120.0, 0.4);
        if dead {
            self.vehicles[idx].hp = 0.0;
            self.vehicles[idx].wrecked = true;
            self.vehicles[idx].throttle = 0.0;
            self.explosion_queue.push((x, y, 95.0, 55.0, by_player));
            if by_player {
                self.register_crime(1.2, x, y, 320.0);
            }
            // eject driver
            let driver = self.vehicles[idx].driver_npc;
            if driver >= 0 {
                if let Some(ni) = self.npc_index_by_id(driver as u32) {
                    self.npcs[ni].state = 1;
                    self.npcs[ni].driver_of = -1;
                    self.npcs[ni].tx = self.npcs[ni].x + 60.0;
                    self.npcs[ni].ty = self.npcs[ni].y + 40.0;
                }
                self.vehicles[idx].driver_npc = -1;
            }
            let _ = dead;
        }
    }

    fn damage_player(&mut self, dmg: f32, from_angle: f32, attacker_police: bool) {
        if self.overlay == Overlay::Busted || self.screen != Screen::Playing {
            return;
        }
        if self.player.dodge_t > 0.05 && dmg < 900.0 {
            return; // dodge roll i-frames
        }
        let mut d = dmg * (1.0 - self.player.appearance.armor());
        if self.has_perk("tough") {
            d *= 0.9;
        }
        self.player.hp -= d;
        self.player.hurt_t = 0.35;
        self.player.last_damage_t = 0.0;
        self.player.dirty = (self.player.dirty + 0.08).min(1.0);
        self.player.vx += from_angle.cos() * 160.0;
        self.player.vy += from_angle.sin() * 160.0;
        self.burst_particles(self.player.x, self.player.y - 24.0, 8, 0xB03A2C, 130.0, 0.5);
        if self.settings.dmg_numbers {
            self.dmg_numbers.push((self.player.x, self.player.y - 52.0, format!("-{:.0}", d), 0.0, 0xE86A6A));
        }
        self.shake(4.0, 0.25);
        self.play(SND_HURT);
        if self.player.hp <= 0.0 {
            self.player.hp = 0.0;
            self.player.death_busted = attacker_police || self.player.wanted >= 2.0;
            self.overlay = Overlay::Busted;
            self.burst_particles(self.player.x, self.player.y - 10.0, 30, 0xB03A2C, 180.0, 0.9);
        }
    }

    fn damage_npc(&mut self, idx: usize, dmg: f32, by_player: bool, angle: f32) -> bool {
        if idx >= self.npcs.len() {
            return false;
        }
        let (role, faction, id) = (self.npcs[idx].role, self.npcs[idx].faction, self.npcs[idx].id);
        if self.npcs[idx].state == 4 {
            return false;
        }
        self.npcs[idx].hp -= dmg * (1.0 - self.npcs[idx].appearance.armor() * 0.5);
        self.npcs[idx].hurt_t = 0.3;
        let (x, y) = (self.npcs[idx].x, self.npcs[idx].y);
        self.burst_particles(x, y - 26.0, 7, 0xB03A2C, 140.0, 0.5);
        if self.settings.dmg_numbers {
            let c = if by_player { 0xFFE8A0 } else { 0xE8E8E8 };
            self.dmg_numbers.push((x, y - 52.0, format!("{:.0}", dmg), 0.0, c));
        }
        // knockback / reaction
        self.npcs[idx].vx += angle.cos() * 130.0;
        self.npcs[idx].vy += angle.sin() * 130.0;
        if self.npcs[idx].hp <= 0.0 {
            self.npcs[idx].hp = 0.0;
            self.npcs[idx].state = 4;
            self.npcs[idx].corpse_t = 22.0;
            self.burst_particles(x, y - 14.0, 22, 0xB03A2C, 170.0, 0.8);
            // death drop
            let lck = self.stat(STAT_LCK);
            let drop = npc_drop(&mut self.rng, role, lck, &mut self.pity);
            if let Some(d) = drop {
                self.loot.push(LootDrop { x, y, kind: d, bob: 0.0, life: 120.0 });
            }
            if by_player {
                self.gain_stat_xp(STAT_COMBAT, 0.7);
                self.gain_stat_xp(STAT_STR, 0.2);
                self.gain_xp(5.0);
                self.combo += 1;
                self.combo_t = 2.5;
                match role {
                    ROLE_GANGSTER => {
                        if faction == 1 { self.rep_change(REP_BLUE, 4.0); self.rep_change(REP_RED, -6.0); }
                        if faction == 2 { self.rep_change(REP_RED, 4.0); self.rep_change(REP_BLUE, -6.0); }
                        self.toast("Gangster down!");
                    }
                    ROLE_POLICE => {
                        self.rep_change(REP_POLICE, -18.0);
                        self.toast("You took down an officer!");
                    }
                    ROLE_LUNATIC => {
                        self.toast("Lunatic stopped!");
                        if let Some(ev) = &mut self.event {
                            if ev.kind == 2 { ev.stage = 2; }
                        }
                    }
                    ROLE_HUNTER => self.toast("Bounty hunter dropped!"),
                    _ => {
                        self.rep_change(REP_CIVILIAN, -5.0);
                        self.toast("They won't get up...");
                    }
                }
            }
            let _ = id;
            return true;
        }
        // survived: react
        if by_player {
            match role {
                ROLE_CIVILIAN | ROLE_RICH | ROLE_WORKER | ROLE_MEDIC | ROLE_SHOPKEEPER => {
                    if self.npcs[idx].hp < self.npcs[idx].max_hp * 0.55 && self.rng.chance(0.7) {
                        self.npcs[idx].state = 1;
                        self.npcs[idx].target = -1;
                    }
                }
                _ => {
                    self.npcs[idx].state = 2;
                    self.npcs[idx].target = -1;
                }
            }
        } else {
            // attacked by someone else: fight back against nearest threat stays simple — flee or fight player confusion avoided
            if self.npcs[idx].state == 0 {
                self.npcs[idx].state = 1;
            }
        }
        false
    }

    fn explode_now(&mut self, x: f32, y: f32, radius: f32, dmg: f32, by_player: bool) {
        self.play(SND_EXPLOSION);
        self.shake(9.0, 0.45);
        self.hitstop_t = self.hitstop_t.max(0.05);
        self.burst_particles(x, y, 42, 0xF2A03C, 260.0, 0.7);
        self.burst_particles(x, y, 26, 0xE86A3A, 200.0, 0.9);
        self.burst_particles(x, y, 18, 0x5A5E64, 110.0, 1.4);
        self.burst_particles(x, y, 14, 0x2A2226, 90.0, 0.8);
        // fire
        if self.fires.len() < 10 && radius > 60.0 {
            self.fires.push(FireZone { x, y, r: radius * 0.5, timer: self.rng.range(6.0, 12.0), dps: 26.0, hostile: true });
        }
        // entities
        let pd = dist(x, y, self.player.x, self.player.y);
        if pd < radius + 20.0 {
            let fall = 1.0 - (pd / (radius + 20.0)).min(1.0);
            let a = angle_to(x, y, self.player.x, self.player.y);
            self.damage_player(dmg * (0.3 + fall * 0.9), a, false);
            if by_player {
                self.register_crime(1.6, x, y, 400.0);
            }
        }
        let mut i = 0;
        while i < self.npcs.len() {
            let (nx, ny) = (self.npcs[i].x, self.npcs[i].y);
            let d = dist(x, y, nx, ny);
            if d < radius + 16.0 && self.npcs[i].state != 4 {
                let fall = 1.0 - (d / (radius + 16.0)).min(1.0);
                let a = angle_to(x, y, nx, ny);
                let killed = self.damage_npc(i, dmg * (0.3 + fall) * 0.85, by_player, a);
                let _ = killed;
            }
            i += 1;
        }
        // vehicles
        for vi in 0..self.vehicles.len() {
            let (vx, vy) = (self.vehicles[vi].x, self.vehicles[vi].y);
            if dist(x, y, vx, vy) < radius + 34.0 {
                self.damage_vehicle(vi, dmg * 0.9, by_player);
            }
        }
        // props (chain gas tanks via queue)
        for pi in 0..self.world.props.len() {
            let (px, py) = (self.world.props[pi].x, self.world.props[pi].y);
            if dist(x, y, px, py) < radius + 20.0 {
                let d = dmg * 0.8;
                self.damage_prop(pi, d, by_player);
            }
        }
        // buildings
        for bi in 0..self.world.buildings.len() {
            let b = &self.world.buildings[bi];
            if b.destroyed {
                continue;
            }
            let nx = x.clamp(b.x, b.x + b.w);
            let ny = y.clamp(b.y, b.y + b.h);
            if dist(x, y, nx, ny) < radius {
                self.damage_building(bi, dmg * 0.55, by_player);
            }
        }
        self.alert_nearby(x, y, radius + 260.0);
        if let Some(ev) = &mut self.event {
            if ev.kind == 6 && dist(x, y, ev.x, ev.y) < 200.0 {
                // explosions during building fire event speed it along
            }
        }
    }

    fn process_explosions(&mut self) {
        let mut guard = 0;
        while !self.explosion_queue.is_empty() && guard < 8 {
            guard += 1;
            let (x, y, r, d, bp) = self.explosion_queue.remove(0);
            self.explode_now(x, y, r, d, bp);
        }
    }
}

// ------------------------------------------------------------------ combat
impl Game {
    fn start_reload(&mut self) {
        let w = self.player.weapons[self.player.equipped].clone();
        let def = &WEAPONS[w.def];
        if def.mag == 0 || w.mag >= w.effective_mag() || self.player.reload_t > 0.0 {
            return;
        }
        if self.reserve_ammo(def.ammo) <= 0 {
            self.toast("No ammo! Find some in shops or loot.");
            self.play(SND_CLICK);
            return;
        }
        self.player.reload_t = def.reload_time;
        self.play(SND_RELOAD);
    }

    fn finish_reload(&mut self) {
        let idx = self.player.equipped;
        let (ammo, cap_mag) = {
            let w = &self.player.weapons[idx];
            (WEAPONS[w.def].ammo, w.effective_mag())
        };
        let have = self.reserve_ammo(ammo);
        if have <= 0 {
            return;
        }
        let need = cap_mag - self.player.weapons[idx].mag;
        let take = need.min(have);
        if take > 0 {
            self.player.weapons[idx].mag += take;
            self.remove_item(ammo_item(ammo), take);
        }
    }

    fn cleanup_spent_weapons(&mut self) {
        // drop throwable entries with no charges left
        let eq_def = self.player.weapons.get(self.player.equipped).map(|w| w.def);
        self.player.weapons.retain(|w| {
            let d = &WEAPONS[w.def];
            !((d.kind == WeaponKind::Throwable || d.kind == WeaponKind::Explosive) && w.count <= 0)
        });
        if self.player.weapons.is_empty() {
            self.player.weapons.push(WeaponInst::new(weapon_by_name("Fists")));
        }
        if let Some(def) = eq_def {
            if let Some(pos) = self.player.weapons.iter().position(|w| w.def == def) {
                self.player.equipped = pos;
            } else {
                self.player.equipped = 0;
            }
        }
        if self.player.equipped >= self.player.weapons.len() {
            self.player.equipped = 0;
        }
    }

    fn player_attack(&mut self, aim: f32, allow_burst: bool) {
        if self.player.attack_cd > 0.0 || self.player.reload_t > 0.0 || self.player.action_kind != 0 {
            return;
        }
        if self.overlay != Overlay::None || self.screen != Screen::Playing {
            return;
        }
        let wi = self.player.equipped.min(self.player.weapons.len() - 1);
        let w = self.player.weapons[wi].clone();
        let def = &WEAPONS[w.def];
        let px = self.player.x;
        let py = self.player.y;
        self.player.aim = aim;
        self.player.angle = aim;

        match def.kind {
            WeaponKind::Melee | WeaponKind::Improvised => {
                let mut dmg = w.damage();
                if self.has_perk("brawler") {
                    dmg *= 1.2;
                }
                dmg *= 1.0 + soft(self.stat(STAT_STR)) * 0.045 + soft(self.stat(STAT_COMBAT)) * 0.03;
                if self.player.stamina < 12.0 {
                    dmg *= 0.55;
                }
                self.player.stamina = (self.player.stamina - def.range.min(9.0) * 0.5 - 4.0).max(0.0);
                self.player.attack_cd = def.cooldown * if self.has_perk("brawler") { 0.85 } else { 1.0 };
                self.player.attack_t = 0.0;
                self.play(SND_SWING);
                let mut hit_any = false;
                let mut hit_npc = false;
                // NPCs in arc
                for i in 0..self.npcs.len() {
                    if self.npcs[i].state == 4 || self.npcs[i].state == 7 {
                        continue;
                    }
                    let d = dist(px, py, self.npcs[i].x, self.npcs[i].y);
                    if d < def.range + 18.0 {
                        let a = angle_to(px, py, self.npcs[i].x, self.npcs[i].y);
                        if angle_diff(a, aim) < 1.15 {
                            let killed = self.damage_npc(i, dmg, true, aim);
                            hit_any = true;
                            hit_npc = true;
                            let _ = killed;
                        }
                    }
                }
                // vehicles
                for vi in 0..self.vehicles.len() {
                    let v = &self.vehicles[vi];
                    let d = dist(px, py, v.x, v.y);
                    if d < def.range + 36.0 && angle_diff(angle_to(px, py, v.x, v.y), aim) < 1.2 {
                        self.damage_vehicle(vi, dmg * 0.8, true);
                        hit_any = true;
                    }
                }
                // props
                for pi in 0..self.world.props.len() {
                    if self.world.props[pi].broken {
                        continue;
                    }
                    let p = &self.world.props[pi];
                    let d = dist(px, py, p.x, p.y);
                    if d < def.range + p.radius() + 6.0 && angle_diff(angle_to(px, py, p.x, p.y), aim) < 1.25 {
                        self.damage_prop(pi, dmg, true);
                        hit_any = true;
                    }
                }
                // buildings: strike point inside a building hits its wall
                let hx = px + aim.cos() * def.range * 0.85;
                let hy = py + aim.sin() * def.range * 0.85;
                if let Some(bi) = self.world.building_at(hx, hy) {
                    let bonus = if def.name.contains("Axe") || def.name.contains("Crowbar") || def.name.contains("Sledge") { 2.2 } else { 0.7 };
                    self.damage_building(bi, dmg * bonus, true);
                    hit_any = true;
                }
                if hit_any {
                    self.hitstop_t = self.hitstop_t.max(0.045);
                    self.shake(2.5, 0.15);
                    self.play(SND_HIT);
                    // wear
                    self.player.weapons[wi].durability -= 0.012;
                } else if w.def != weapon_by_name("Fists") {
                    self.player.weapons[wi].durability -= 0.004;
                }
                if hit_npc {
                    self.gain_stat_xp(STAT_COMBAT, 0.35);
                    self.gain_stat_xp(STAT_STR, 0.15);
                    self.combo += 1;
                    self.combo_t = 2.5;
                    self.register_crime(0.8, px, py, 260.0);
                }
                if self.player.weapons[wi].durability <= 0.02 && w.def != weapon_by_name("Fists") {
                    self.toast(&format!("{} is breaking apart!", def.name));
                    self.player.weapons.remove(wi);
                    if self.player.weapons.is_empty() {
                        self.player.weapons.push(WeaponInst::new(weapon_by_name("Fists")));
                    }
                    self.player.equipped = 0;
                } else {
                    self.player.weapons[wi].durability = self.player.weapons[wi].durability.max(0.02);
                }
            }
            WeaponKind::Firearm | WeaponKind::Chaos => {
                if def.name == "Flamethrower" {
                    if w.mag <= 0 {
                        self.start_reload();
                        return;
                    }
                    self.player.attack_cd = def.cooldown;
                    self.player.attack_t = 0.0;
                    self.player.weapons[wi].mag -= 1;
                    self.play(SND_SHOOT_BIG);
                    for _ in 0..3 {
                        let a = aim + self.rng.range(-def.spread, def.spread);
                        self.projectiles.push(Projectile {
                            x: px + aim.cos() * 20.0, y: py - 16.0 + aim.sin() * 20.0,
                            vx: a.cos() * def.proj_speed, vy: a.sin() * def.proj_speed,
                            z: 0.0, vz: 0.0, dmg: def.damage * (0.6 + self.rng.range(0.0, 0.5)),
                            from_player: true, owner: -1,
                            life: def.range / def.proj_speed, kind: 4, blast: 0.0, weapon: w.def,
                        });
                    }
                    return;
                }
                if w.mag <= 0 {
                    self.play(SND_CLICK);
                    self.start_reload();
                    return;
                }
                self.player.attack_cd = def.cooldown * if self.has_perk("gunslinger") { 0.92 } else { 1.0 };
                self.player.attack_t = 0.0;
                self.player.weapons[wi].mag -= 1;
                self.player.weapons[wi].durability = (self.player.weapons[wi].durability - 0.003).max(0.05);
                let big = def.name.contains("Shotgun") || def.name.contains("RPG") || def.name.contains("Sniper") || def.name.contains("Desert") || def.name.contains("Junk");
                if big { self.play(SND_SHOOT_BIG); } else { self.play(SND_SHOOT); }
                self.shake(if big { 4.5 } else { 1.8 }, 0.14);
                let mx = px + aim.cos() * 24.0;
                let my = py - 18.0 + aim.sin() * 24.0;
                self.burst_particles(mx, my, 3, 0xF2C84A, 60.0, 0.12);
                // shell casing
                self.particles.push(Particle {
                    x: mx, y: my, vx: (-aim.sin()) * 60.0 + self.rng.range(-20.0, 20.0),
                    vy: -70.0, life: 0.0, max_life: 0.5, size: 1.8, color: 0xE8C84A, alpha: 1.0, kind: 0,
                });
                let spread = def.spread * if self.has_perk("gunslinger") { 0.75 } else { 1.0 }
                    * if w.mods & 4 != 0 { 0.6 } else { 1.0 };
                let dmg_mul = (1.0 + soft(self.stat(STAT_COMBAT)) * 0.04) * if self.has_perk("gunslinger") { 1.15 } else { 1.0 };
                let kind = if def.name.contains("RPG") { 1 } else if def.name.contains("Junk") { 3 } else { 0 };
                for _ in 0..def.pellets.max(1) {
                    let a = aim + self.rng.range(-spread, spread);
                    self.projectiles.push(Projectile {
                        x: mx, y: my,
                        vx: a.cos() * def.proj_speed, vy: a.sin() * def.proj_speed,
                        z: 0.0, vz: 0.0, dmg: def.damage * dmg_mul,
                        from_player: true, owner: -1,
                        life: def.range / def.proj_speed, kind, blast: def.blast, weapon: w.def,
                    });
                }
                // noise alerts
                let hear = if w.mods & 2 != 0 { 110.0 } else { 430.0 };
                self.alert_nearby(px, py, hear);
                self.register_crime(if big { 1.1 } else { 0.7 }, px, py, 300.0);
                if allow_burst {
                    self.burst_left = match def.name {
                        "SMG" | "Folding SMG" => 4,
                        "Assault Rifle" => 3,
                        "LMG" => 5,
                        _ => 0,
                    };
                    self.burst_t = 0.06;
                }
            }
            WeaponKind::Throwable | WeaponKind::Explosive => {
                if w.count <= 0 {
                    self.toast("Out of throwables!");
                    return;
                }
                self.player.attack_cd = def.cooldown;
                self.player.attack_t = 0.0;
                self.player.weapons[wi].count -= 1;
                self.play(SND_THROW);
                let flight = 0.55f32;
                let dist_t = (self.aim_mag.clamp(0.35, 1.0)) * def.range;
                let sp = dist_t / flight;
                self.projectiles.push(Projectile {
                    x: px + aim.cos() * 16.0, y: py - 18.0 + aim.sin() * 16.0,
                    vx: aim.cos() * sp, vy: aim.sin() * sp,
                    z: 10.0, vz: 240.0, dmg: def.damage,
                    from_player: true, owner: -1,
                    life: flight + 0.3, kind: 2, blast: def.blast, weapon: w.def,
                });
                self.cleanup_spent_weapons();
            }
        }
    }

    fn npc_attack(&mut self, idx: usize) {
        let (wx, wy, weapon, role, faction, aim) = {
            let n = &self.npcs[idx];
            (n.x, n.y, n.weapon, n.role, n.faction, n.aim)
        };
        let def = &WEAPONS[weapon];
        self.npcs[idx].attack_t_reset(def.cooldown);
        match def.kind {
            WeaponKind::Melee | WeaponKind::Improvised => {
                self.play(SND_SWING);
                // hit player?
                let pd = dist(wx, wy, self.player.x, self.player.y);
                if pd < def.range + 18.0 && self.player.in_vehicle.is_none() {
                    if angle_diff(angle_to(wx, wy, self.player.x, self.player.y), aim) < 1.2 {
                        let _ = (role, faction);
                        self.damage_player(def.damage, aim, role == ROLE_POLICE);
                    }
                }
                for i in 0..self.npcs.len() {
                    if i == idx || self.npcs[i].state == 4 || self.npcs[i].state == 7 {
                        continue;
                    }
                    let d = dist(wx, wy, self.npcs[i].x, self.npcs[i].y);
                    if d < def.range + 16.0 && angle_diff(angle_to(wx, wy, self.npcs[i].x, self.npcs[i].y), aim) < 1.2 {
                        // gang vs rival gang / lunatic chaos
                        let hostile = (role == ROLE_GANGSTER && self.npcs[i].role == ROLE_GANGSTER && self.npcs[i].faction != faction)
                            || role == ROLE_LUNATIC
                            || (role == ROLE_HUNTER && true)
                            || (role == ROLE_POLICE && (self.npcs[i].role == ROLE_GANGSTER || self.npcs[i].role == ROLE_LUNATIC));
                        if hostile {
                            self.damage_npc(i, def.damage, false, aim);
                        }
                    }
                }
            }
            WeaponKind::Firearm | WeaponKind::Chaos => {
                self.play(if def.name.contains("Shotgun") { SND_SHOOT_BIG } else { SND_SHOOT });
                let acc = match role {
                    ROLE_POLICE => 0.85,
                    ROLE_HUNTER => 0.8,
                    _ => 1.25,
                };
                for _ in 0..def.pellets.max(1) {
                    let a = aim + self.rng.range(-def.spread * acc, def.spread * acc);
                    self.projectiles.push(Projectile {
                        x: wx + aim.cos() * 20.0, y: wy - 18.0 + aim.sin() * 20.0,
                        vx: a.cos() * def.proj_speed, vy: a.sin() * def.proj_speed,
                        z: 0.0, vz: 0.0, dmg: def.damage * match role { ROLE_POLICE => 0.85, _ => 0.7 },
                        from_player: false, owner: self.npcs[idx].id as i32,
                        life: def.range / def.proj_speed,
                        kind: if def.name.contains("RPG") { 1 } else { 0 },
                        blast: def.blast, weapon,
                    });
                }
                self.alert_nearby(wx, wy, 380.0);
            }
            _ => {}
        }
    }
}

trait AttackReset {
    fn attack_t_reset(&mut self, cd: f32);
}
impl AttackReset for Npc {
    fn attack_t_reset(&mut self, cd: f32) {
        self.attack_cd = cd;
    }
}

// ------------------------------------------------------------------ projectiles & fx updates
impl Game {
    fn update_projectiles(&mut self, dt: f32) {
        let mut i = 0;
        while i < self.projectiles.len() {
            let mut remove = false;
            {
                let p = &mut self.projectiles[i];
                p.x += p.vx * dt;
                p.y += p.vy * dt;
                p.life -= dt;
                if p.kind == 2 {
                    p.z += p.vz * dt;
                    p.vz -= 520.0 * dt;
                }
                if p.life <= 0.0 {
                    remove = true;
                }
            }
            let pr = self.projectiles[i].clone();
            // trails
            if pr.kind == 1 && self.rng.chance(0.7) {
                self.burst_particles(pr.x, pr.y, 1, 0xB8BDC4, 26.0, 0.5);
            }
            if pr.kind == 4 && self.rng.chance(0.9) {
                self.burst_particles(pr.x, pr.y, 2, 0xF28A3C, 60.0, 0.35);
            }
            // thrown objects land
            if pr.kind == 2 && pr.z <= 0.0 {
                remove = true;
                let wname = WEAPONS[pr.weapon].name;
                if pr.blast > 0.0 {
                    if wname == "Flashbang" {
                        self.burst_particles(pr.x, pr.y, 26, 0xFFFFFF, 220.0, 0.5);
                        self.shake(3.0, 0.3);
                        for npc in self.npcs.iter_mut() {
                            if dist(pr.x, pr.y, npc.x, npc.y) < 190.0 && npc.state == 2 {
                                npc.state = 5;
                                npc.wait_t = 2.5;
                                npc.target = -2;
                            }
                        }
                    } else if wname == "Smoke Bomb" {
                        for _ in 0..16 {
                            self.particles.push(Particle {
                                x: pr.x + self.rng.range(-14.0, 14.0), y: pr.y + self.rng.range(-10.0, 10.0),
                                vx: self.rng.range(-20.0, 20.0), vy: self.rng.range(-26.0, -6.0),
                                life: 0.0, max_life: self.rng.range(0.8, 1.6), size: self.rng.range(5.0, 9.0),
                                color: 0xC9D2DC, alpha: 0.55, kind: 1,
                            });
                        }
                    } else {
                        self.explosion_queue.push((pr.x, pr.y, pr.blast, pr.dmg, pr.from_player));
                    }
                } else {
                    // rock / bottle impact
                    self.burst_particles(pr.x, pr.y, 8, 0x9AA6B4, 120.0, 0.4);
                    if pr.from_player {
                        for ni in 0..self.npcs.len() {
                            if self.npcs[ni].state != 4 && dist(pr.x, pr.y, self.npcs[ni].x, self.npcs[ni].y) < 30.0 {
                                self.damage_npc(ni, pr.dmg, true, angle_to(pr.x, pr.y, self.npcs[ni].x, self.npcs[ni].y));
                            }
                        }
                    }
                }
                remove = true;
            }
            if !remove && pr.kind != 2 {
                // building impact
                if let Some(bi) = self.world.building_at(pr.x, pr.y) {
                    self.burst_particles(pr.x, pr.y, 4, 0xF2C84A, 90.0, 0.25);
                    if pr.blast > 0.0 {
                        self.explosion_queue.push((pr.x, pr.y, pr.blast, pr.dmg * 0.8, pr.from_player));
                    } else if pr.kind == 4 {
                        if self.rng.chance(0.05) && self.fires.len() < 10 {
                            self.fires.push(FireZone { x: pr.x, y: pr.y, r: 44.0, timer: 5.0, dps: 20.0, hostile: true });
                        }
                    } else {
                        self.damage_building(bi, pr.dmg * 0.25, pr.from_player);
                    }
                    remove = true;
                }
            }
            if !remove && pr.kind != 2 {
                // vehicle hit
                for vi in 0..self.vehicles.len() {
                    let v = &self.vehicles[vi];
                    if v.wrecked {
                        continue;
                    }
                    let (len, wid) = vehicle_dims(v.kind);
                    let dx = pr.x - v.x;
                    let dy = pr.y - v.y;
                    let lx = dx * v.angle.cos() + dy * v.angle.sin();
                    let ly = -dx * v.angle.sin() + dy * v.angle.cos();
                    if lx.abs() < len * 0.5 + 3.0 && ly.abs() < wid * 0.5 + 3.0 {
                        if pr.blast > 0.0 {
                            self.explosion_queue.push((pr.x, pr.y, pr.blast, pr.dmg, pr.from_player));
                        } else {
                            self.damage_vehicle(vi, pr.dmg, pr.from_player);
                        }
                        remove = true;
                        break;
                    }
                }
            }
            if !remove && pr.kind != 2 {
                if pr.from_player {
                    // hits NPCs
                    for ni in 0..self.npcs.len() {
                        if self.npcs[ni].state == 4 || self.npcs[ni].state == 7 {
                            continue;
                        }
                        if dist(pr.x, pr.y, self.npcs[ni].x, self.npcs[ni].y - 18.0) < 17.0 {
                            if pr.blast > 0.0 {
                                self.explosion_queue.push((pr.x, pr.y, pr.blast, pr.dmg, true));
                            } else if pr.kind == 4 {
                                self.damage_npc(ni, pr.dmg, true, angle_to(pr.x - pr.vx * 0.02, pr.y - pr.vy * 0.02, pr.x, pr.y));
                                if self.rng.chance(0.12) && self.fires.len() < 10 {
                                    self.fires.push(FireZone { x: pr.x, y: pr.y, r: 40.0, timer: 4.0, dps: 18.0, hostile: true });
                                }
                            } else {
                                self.damage_npc(ni, pr.dmg, true, (pr.vy).atan2(pr.vx));
                                self.gain_stat_xp(STAT_COMBAT, 0.12);
                            }
                            remove = true;
                            break;
                        }
                    }
                } else {
                    // enemy projectile: player first, then owner excludes self
                    let in_car = self.player.in_vehicle.is_some();
                    if !in_car && dist(pr.x, pr.y, self.player.x, self.player.y - 18.0) < 17.0 {
                        self.damage_player(pr.dmg, (pr.vy).atan2(pr.vx), false);
                        remove = true;
                    } else {
                        for ni in 0..self.npcs.len() {
                            if self.npcs[ni].id as i32 == pr.owner || self.npcs[ni].state == 4 || self.npcs[ni].state == 7 {
                                continue;
                            }
                            if dist(pr.x, pr.y, self.npcs[ni].x, self.npcs[ni].y - 18.0) < 17.0 {
                                if pr.blast > 0.0 {
                                    self.explosion_queue.push((pr.x, pr.y, pr.blast, pr.dmg, false));
                                } else {
                                    self.damage_npc(ni, pr.dmg, false, (pr.vy).atan2(pr.vx));
                                }
                                remove = true;
                                break;
                            }
                        }
                    }
                }
            }
            if remove {
                self.projectiles.remove(i);
            } else {
                i += 1;
            }
        }
        // tracers for bullets
        let plen = self.projectiles.len();
        for i in 0..plen {
            let (kind, x, y, vx, vy) = {
                let pr = &self.projectiles[i];
                (pr.kind, pr.x, pr.y, pr.vx, pr.vy)
            };
            if kind == 0 && self.rng.chance(0.6) {
                self.spawn_tracer(x - vx * 0.02, y - vy * 0.02, vy.atan2(vx), (vx * vx + vy * vy).sqrt(), 0xF2E2A0);
            }
        }
    }

    fn update_particles(&mut self, dt: f32) {
        let mut i = 0;
        while i < self.particles.len() {
            let p = &mut self.particles[i];
            p.life += dt;
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.vx *= 0.92;
            p.vy *= 0.92;
            if p.kind == 0 {
                p.vy += 240.0 * dt;
            }
            if p.life >= p.max_life {
                self.particles.remove(i);
            } else {
                i += 1;
            }
        }
        // damage numbers
        let mut j = 0;
        while j < self.dmg_numbers.len() {
            self.dmg_numbers[j].2 = self.dmg_numbers[j].2.clone();
            self.dmg_numbers[j].3 += dt;
            self.dmg_numbers[j].0 += 0.0;
            self.dmg_numbers[j].1 -= 28.0 * dt;
            if self.dmg_numbers[j].3 > 0.9 {
                self.dmg_numbers.remove(j);
            } else {
                j += 1;
            }
        }
    }

    fn update_fires(&mut self, dt: f32) {
        let mut i = 0;
        while i < self.fires.len() {
            let (fx, fy, fr, fdps, hostile, ft) = {
                let f = &self.fires[i];
                (f.x, f.y, f.r, f.dps, f.hostile, f.timer)
            };
            if self.rng.chance(0.5) && self.particles.len() < self.particle_cap() {
                let c = if hostile { *self.rng.pick(&[0xF28A3C, 0xE86A3A, 0xF2C84A]) } else { *self.rng.pick(&[0xE86FA0, 0x5FA8E8, 0x6FC96F]) };
                self.particles.push(Particle {
                    x: fx + self.rng.range(-fr * 0.6, fr * 0.6),
                    y: fy + self.rng.range(-fr * 0.4, fr * 0.2),
                    vx: self.rng.range(-14.0, 14.0), vy: self.rng.range(-90.0, -40.0),
                    life: 0.0, max_life: self.rng.range(0.35, 0.8), size: self.rng.range(3.0, 7.0),
                    color: c, alpha: 0.85, kind: 1,
                });
                if hostile && self.rng.chance(0.3) {
                    self.particles.push(Particle {
                        x: fx + self.rng.range(-fr * 0.3, fr * 0.3), y: fy - 14.0,
                        vx: self.rng.range(-8.0, 22.0), vy: self.rng.range(-70.0, -40.0),
                        life: 0.0, max_life: self.rng.range(0.8, 1.4), size: self.rng.range(4.0, 8.0),
                        color: 0x3A3E46, alpha: 0.4, kind: 1,
                    });
                }
            }
            if hostile {
                if dist(fx, fy, self.player.x, self.player.y) < fr && self.player.in_vehicle.is_none() {
                    self.damage_player(fdps * dt, angle_to(fx, fy, self.player.x, self.player.y), false);
                }
                for ni in 0..self.npcs.len() {
                    if self.npcs[ni].state != 4 && dist(fx, fy, self.npcs[ni].x, self.npcs[ni].y) < fr {
                        self.damage_npc(ni, fdps * dt, false, 0.0);
                        if self.npcs[ni].state != 4 && self.npcs[ni].state != 2 {
                            self.npcs[ni].state = 1;
                            self.npcs[ni].target = -1;
                        }
                    }
                }
                for vi in 0..self.vehicles.len() {
                    if !self.vehicles[vi].wrecked && dist(fx, fy, self.vehicles[vi].x, self.vehicles[vi].y) < fr + 24.0 {
                        self.damage_vehicle(vi, fdps * dt * 0.8, false);
                    }
                }
            }
            if ft - dt <= 0.0 {
                self.fires.remove(i);
            } else {
                self.fires[i].timer -= dt;
                i += 1;
            }
        }
    }

    fn update_loot(&mut self, dt: f32) {
        let mut i = 0;
        while i < self.loot.len() {
            self.loot[i].bob += dt;
            self.loot[i].life -= dt;
            if self.loot[i].life <= 0.0 {
                self.loot.remove(i);
            } else {
                i += 1;
            }
        }
    }
}

// ------------------------------------------------------------------ NPC AI (living city routines)
impl Game {
    fn npc_move(&mut self, idx: usize, mx: f32, my: f32, speed: f32, dt: f32) {
        let (ox, oy) = (self.npcs[idx].x, self.npcs[idx].y);
        let m = (mx * mx + my * my).sqrt();
        if m < 0.001 {
            self.npcs[idx].moving = false;
            return;
        }
        let dx = mx / m * speed * dt;
        let dy = my / m * speed * dt;
        let mut nx = ox + dx + self.npcs[idx].vx * dt;
        let mut ny = oy + dy + self.npcs[idx].vy * dt;
        collide_circle(&self.world, &mut nx, &mut ny, 13.0);
        self.npcs[idx].x = nx;
        self.npcs[idx].y = ny;
        self.npcs[idx].vx *= 0.72;
        self.npcs[idx].vy *= 0.72;
        self.npcs[idx].moving = true;
        self.npcs[idx].walk_phase += dt * (speed * 0.055).max(2.0);
        if self.npcs[idx].state != 2 {
            self.npcs[idx].angle = my.atan2(mx);
        }
        // stuck detection: barely moved -> pick new wander target
        if dist(ox, oy, nx, ny) < speed * dt * 0.25 && speed > 1.0 {
            let (tx, ty) = self.random_open_point(self.npcs[idx].x, self.npcs[idx].y, 320.0);
            self.npcs[idx].tx = tx;
            self.npcs[idx].ty = ty;
        }
    }

    fn npc_wander_target(&mut self, idx: usize) {
        let (x, y, hx, hy, role) = {
            let n = &self.npcs[idx];
            (n.x, n.y, n.home_x, n.home_y, n.role)
        };
        let (cx, cy, r) = match role {
            ROLE_SHOPKEEPER => (hx, hy, 40.0),
            ROLE_GANGSTER => (hx, hy, 260.0),
            ROLE_POLICE => (x, y, 520.0),
            ROLE_RICH => (1000.0, 500.0, 500.0),
            ROLE_WORKER => (2550.0, 1900.0, 420.0),
            ROLE_MEDIC => (1650.0, 900.0, 380.0),
            _ => (x, y, 380.0),
        };
        let p = self.random_open_point(cx, cy, r);
        self.npcs[idx].tx = p.0;
        self.npcs[idx].ty = p.1;
        self.npcs[idx].state = 0;
        self.npcs[idx].target = -2;
        self.npcs[idx].wait_t = 0.0;
    }

    fn can_see_player(&self, npc_x: f32, npc_y: f32, radius: f32) -> bool {
        let px = self.player.x;
        let py = self.player.y;
        if dist(npc_x, npc_y, px, py) > radius {
            return false;
        }
        let mx = (npc_x + px) * 0.5;
        let my = (npc_y + py) * 0.5;
        if self.world.building_at(mx, my).is_some() {
            return false;
        }
        true
    }

    fn player_detect_radius(&self, role: u8) -> f32 {
        let mut r = match role {
            ROLE_POLICE => 360.0,
            ROLE_GANGSTER => 300.0,
            ROLE_HUNTER => 520.0,
            _ => 220.0,
        };
        if self.player.crouch {
            r *= 0.62;
        }
        let night = self.time_min < 340.0 || self.time_min > 1160.0;
        if night {
            r *= 0.82;
        }
        r -= soft(self.stat(STAT_STEALTH)) * 2.2;
        if self.player.wanted >= 2.0 && role == ROLE_POLICE {
            r += 140.0;
        }
        r.max(70.0)
    }

    fn update_npcs(&mut self, dt: f32) {
        let mut idx = 0;
        while idx < self.npcs.len() {
            // ---- dead
            if self.npcs[idx].state == 4 {
                self.npcs[idx].corpse_t -= dt;
                if self.npcs[idx].corpse_t <= 0.0 {
                    self.npcs[idx].driver_of = -1;
                    self.npcs.remove(idx);
                    continue;
                }
                idx += 1;
                continue;
            }
            if self.npcs[idx].state == 7 {
                // driver: position follows vehicle (handled in vehicle update)
                idx += 1;
                continue;
            }
            let (role, faction, nx, ny, nid) = (
                self.npcs[idx].role, self.npcs[idx].faction,
                self.npcs[idx].x, self.npcs[idx].y, self.npcs[idx].id,
            );
            let (px, py) = (self.player.x, self.player.y);
            let dist_player = dist(nx, ny, px, py);
            self.npcs[idx].hurt_t = (self.npcs[idx].hurt_t - dt).max(0.0);
            self.npcs[idx].attack_cd = (self.npcs[idx].attack_cd - dt).max(0.0);
            self.npcs[idx].react_cooldown = (self.npcs[idx].react_cooldown - dt).max(0.0);
            self.npcs[idx].alert_t = (self.npcs[idx].alert_t - dt).max(0.0);

            // despawn far ambient npcs (event npcs stay until event ends)
            if dist_player > 1500.0 && !self.npcs[idx].event_owned && self.npcs[idx].driver_of < 0 {
                self.npcs.remove(idx);
                continue;
            }

            let mut remove = false;
            match self.npcs[idx].state {
                6 => {
                    // phone-in: stand still, then police get called
                    self.npcs[idx].moving = false;
                    self.npcs[idx].wait_t -= dt;
                    if self.npcs[idx].wait_t <= 0.0 {
                        self.npcs[idx].state = 0;
                        self.police_spawn_t = self.police_spawn_t.min(2.5);
                        self.npc_wander_target(idx);
                    }
                }
                1 => {
                    // flee from player / threat
                    let away_x = nx - px;
                    let away_y = ny - py;
                    let sp = self.npcs[idx].speed * 1.5;
                    self.npc_move(idx, away_x, away_y, sp, dt);
                }
                2 => {
                    // fight
                    let (tx2, ty2, tdist, target_alive) = if self.npcs[idx].target == -1 {
                        (px, py, dist_player, self.overlay != Overlay::Busted)
                    } else if self.npcs[idx].target >= 0 {
                        match self.npc_index_by_id(self.npcs[idx].target as u32) {
                            Some(ti) if self.npcs[ti].state != 4 => {
                                (self.npcs[ti].x, self.npcs[ti].y, dist(nx, ny, self.npcs[ti].x, self.npcs[ti].y), true)
                            }
                            _ => (nx, ny, 9999.0, false),
                        }
                    } else {
                        (nx, ny, 9999.0, false)
                    };
                    if !target_alive || tdist > 850.0 {
                        self.npcs[idx].target = -2;
                        self.npc_wander_target(idx);
                    } else {
                        let weapon = self.npcs[idx].weapon;
                        let wdef = &WEAPONS[weapon];
                        let aim_a = angle_to(nx, ny, tx2, ty2);
                        self.npcs[idx].aim = aim_a;
                        self.npcs[idx].angle = aim_a;
                        let want_range = if wdef.kind == WeaponKind::Firearm || wdef.kind == WeaponKind::Chaos {
                            wdef.range.min(230.0)
                        } else { wdef.range * 0.8 };
                        if tdist > want_range {
                            self.npc_move(idx, tx2 - nx, ty2 - ny, self.npcs[idx].speed * 1.25, dt);
                        } else if wdef.kind == WeaponKind::Firearm && tdist < 90.0 {
                            self.npc_move(idx, nx - tx2, ny - ty2, self.npcs[idx].speed * 0.6, dt);
                        } else {
                            self.npcs[idx].moving = false;
                        }
                        if tdist < wdef.range * 0.92 && self.npcs[idx].attack_cd <= 0.0 {
                            self.npc_attack(idx);
                        }
                    }
                }
                3 => {
                    // police chase on foot
                    let aim_a = angle_to(nx, ny, px, py);
                    self.npcs[idx].aim = aim_a;
                    if dist_player > 850.0 || self.player.wanted <= 0.0 {
                        self.npcs[idx].state = 0;
                        self.npc_wander_target(idx);
                    } else if dist_player < 36.0 && self.player.wanted < 3.0 && self.player.in_vehicle.is_none() {
                        // arrest progress using wait_t
                        self.npcs[idx].moving = false;
                        self.npcs[idx].wait_t += dt;
                        if self.npcs[idx].wait_t > 1.1 {
                            self.player.hp = 0.0;
                            self.player.death_busted = true;
                            self.overlay = Overlay::Busted;
                            self.npcs[idx].wait_t = 0.0;
                        }
                    } else {
                        self.npcs[idx].wait_t = 0.0;
                        let weapon = self.npcs[idx].weapon;
                        let wdef = &WEAPONS[weapon];
                        if self.player.wanted >= 3.0 && dist_player < wdef.range * 0.85 && self.npcs[idx].attack_cd <= 0.0 {
                            self.npc_attack(idx);
                        }
                        self.npc_move(idx, px - nx, py - ny, self.npcs[idx].speed * 1.35, dt);
                    }
                }
                5 => {
                    // idle / working
                    self.npcs[idx].moving = false;
                    self.npcs[idx].walk_phase += dt * 1.2;
                    self.npcs[idx].wait_t -= dt;
                    // medic heals
                    if role == ROLE_MEDIC {
                        if self.player.hp < self.player.max_hp * 0.7 && dist_player < 46.0 {
                            self.heal_player(14.0 * dt);
                            if self.rng.chance(0.2) {
                                self.burst_particles(px, py - 20.0, 1, 0x6FC96F, 30.0, 0.5);
                            }
                        }
                    }
                    if self.npcs[idx].wait_t <= 0.0 {
                        self.npcs[idx].state = 0;
                        self.npc_wander_target(idx);
                    }
                }
                _ => {
                    // ---- wander + contextual reactions
                    let sees = self.can_see_player(nx, ny, self.player_detect_radius(role));
                    let mut took_action = false;

                    if role == ROLE_POLICE && sees && self.player.wanted >= 1.0 && self.player.in_vehicle.is_none() {
                        // pursued on foot or by radio if driving
                        if self.player.in_vehicle.is_some() {
                            self.police_spawn_t = self.police_spawn_t.min(1.0);
                            self.wanted_seen_t = 3.0;
                        } else {
                            self.npcs[idx].state = 3;
                            self.npcs[idx].wait_t = 0.0;
                            took_action = true;
                        }
                    }
                    if !took_action && role == ROLE_GANGSTER && sees {
                        let player_a_target = self.player.appearance.gang_faction();
                        let hostile_to_player =
                            (player_a_target != 0 && player_a_target != faction && faction != 0)
                            || self.player.reputation[if faction == 1 { REP_RED } else { REP_BLUE }] < -25.0
                            || self.crime_recent_t > 6.0;
                        if hostile_to_player && self.rng.chance(0.6) {
                            self.npcs[idx].state = 2;
                            self.npcs[idx].target = -1;
                            took_action = true;
                        }
                    }
                    if !took_action && role == ROLE_GANGSTER {
                        // spot rival gangster
                        for oi in 0..self.npcs.len() {
                            if oi == idx || self.npcs[oi].role != ROLE_GANGSTER || self.npcs[oi].state == 4 {
                                continue;
                            }
                            if self.npcs[oi].faction != faction && dist(nx, ny, self.npcs[oi].x, self.npcs[oi].y) < 270.0 {
                                self.npcs[idx].state = 2;
                                self.npcs[idx].target = self.npcs[oi].id as i32;
                                took_action = true;
                                break;
                            }
                        }
                    }
                    if !took_action && role == ROLE_MEDIC && dist_player < 240.0 && self.player.hp < self.player.max_hp * 0.6 {
                        self.npcs[idx].tx = px;
                        self.npcs[idx].ty = py;
                    }
                    if !took_action && (role == ROLE_CIVILIAN || role == ROLE_RICH) && sees {
                        // react to a wanted / filthy player
                        if (self.player.wanted >= 2.0 || self.player.dirty > 0.55) && self.npcs[idx].react_cooldown <= 0.0 {
                            self.npcs[idx].react_cooldown = 14.0;
                            self.npcs[idx].state = 1;
                            took_action = true;
                        }
                    }
                    if !took_action && role == ROLE_LUNATIC {
                        self.npcs[idx].state = 2;
                        self.npcs[idx].target = -1;
                        took_action = true;
                    }

                    if !took_action {
                        if self.npcs[idx].wait_t > 0.0 {
                            self.npcs[idx].wait_t -= dt;
                            self.npcs[idx].moving = false;
                            if self.npcs[idx].wait_t <= 0.0 {
                                self.npc_wander_target(idx);
                            }
                        } else {
                            let (tx, ty) = (self.npcs[idx].tx, self.npcs[idx].ty);
                            if dist(nx, ny, tx, ty) < 18.0 {
                                self.npcs[idx].wait_t = self.rng.range(1.0, 4.0);
                                self.npcs[idx].moving = false;
                                // shopkeepers return to their door and idle
                                if role == ROLE_SHOPKEEPER {
                                    self.npcs[idx].state = 5;
                                    self.npcs[idx].wait_t = self.rng.range(3.0, 7.0);
                                }
                            } else {
                                self.npc_move(idx, tx - nx, ty - ny, self.npcs[idx].speed, dt);
                            }
                        }
                    }
                }
            }
            let _ = nid;
            idx += 1;
            let _ = remove;
        }
        // gentle separation so crowds don't stack
        for a in 0..self.npcs.len() {
            for b in (a + 1)..self.npcs.len() {
                if self.npcs[a].state == 4 || self.npcs[b].state == 4 {
                    continue;
                }
                let dx = self.npcs[b].x - self.npcs[a].x;
                let dy = self.npcs[b].y - self.npcs[a].y;
                let d2 = dx * dx + dy * dy;
                if d2 > 0.01 && d2 < 576.0 {
                    let d = d2.sqrt();
                    let push = (24.0 - d) * 0.5;
                    let ux = dx / d;
                    let uy = dy / d;
                    self.npcs[a].x -= ux * push * 0.5;
                    self.npcs[a].y -= uy * push * 0.5;
                    self.npcs[b].x += ux * push * 0.5;
                    self.npcs[b].y += uy * push * 0.5;
                }
            }
        }
    }
}

// ------------------------------------------------------------------ vehicles
impl Game {
    fn step_vehicle(&mut self, vi: usize, throttle: f32, steer: f32, handbrake: bool, dt: f32) {
        let v = self.vehicles[vi].clone();
        if v.wrecked {
            let mut nv = self.vehicles[vi].clone();
            nv.vx *= 0.9;
            nv.vy *= 0.9;
            nv.x += nv.vx * dt;
            nv.y += nv.vy * dt;
            self.vehicles[vi] = nv;
            return;
        }
        let engine = match v.kind {
            7 => 340.0,
            8 => 320.0,
            6 => 190.0,
            4 => 200.0,
            2 => 240.0,
            _ => 270.0,
        };
        let max_speed = match v.kind { 7 => 330.0, 8 => 360.0, 6 => 210.0, _ => 290.0 };
        let dirx = v.angle.cos();
        let diry = v.angle.sin();
        let fwd_speed = v.vx * dirx + v.vy * diry;
        let forcing = if v.kind == 7 { 0.32 } else { 0.22 };
        let mut f = fwd_speed + throttle * engine * forcing * dt * 3.2;
        if throttle < 0.0 && fwd_speed > 10.0 {
            f -= 360.0 * dt; // brake
        }
        f -= f * 0.55 * dt; // drag
        f = f.clamp(-max_speed * 0.45, max_speed);
        // steering (bicycle-ish): reverses naturally with signed speed
        let turn_rate = 2.4 * (f / 130.0).clamp(-1.0, 1.0) * (if handbrake { 1.8 } else { 1.0 });
        let new_angle = v.angle + steer * turn_rate * dt;
        let ndx = new_angle.cos();
        let ndy = new_angle.sin();
        let latx = v.vx - dirx * fwd_speed;
        let laty = v.vy - diry * fwd_speed;
        let grip = if handbrake { 1.6 } else { 6.5 };
        let lat_keep = (1.0 - grip * dt).max(0.0);
        let mut nvx = ndx * f + latx * lat_keep;
        let mut nvy = ndy * f + laty * lat_keep;
        let mut nx = v.x + nvx * dt;
        let mut ny = v.y + nvy * dt;
        // building collision (approx circle)
        let (len, _wid) = vehicle_dims(v.kind);
        let rad = len * 0.34;
        let (ox, oy) = (nx, ny);
        collide_circle(&self.world, &mut nx, &mut ny, rad);
        let blocked = dist(ox, oy, nx, ny) > 2.0;
        if blocked && f.abs() > 60.0 {
            self.damage_vehicle(vi, (f.abs() - 50.0) * 0.22, self.player.in_vehicle == Some(vi));
            self.shake(3.5, 0.2);
            self.play(SND_HIT);
            nvx *= 0.25;
            nvy *= 0.25;
            f *= 0.25;
        } else if blocked {
            nvx *= 0.4;
            nvy *= 0.4;
        }
        // ram props
        let speed_now = (nvx * nvx + nvy * nvy).sqrt();
        if speed_now > 90.0 {
            for pi in 0..self.world.props.len() {
                if self.world.props[pi].broken {
                    continue;
                }
                let p = &self.world.props[pi];
                if dist(nx, ny, p.x, p.y) < rad + p.radius() + 10.0 {
                    self.damage_prop(pi, speed_now * 0.35, self.player.in_vehicle == Some(vi));
                    self.burst_particles(nx, ny, 6, 0xC8A84B, 130.0, 0.4);
                }
            }
            // run over npcs (not own driver)
            let driver_id = v.driver_npc;
            for ni in 0..self.npcs.len() {
                if self.npcs[ni].state == 4 || self.npcs[ni].state == 7 || self.npcs[ni].id as i32 == driver_id {
                    continue;
                }
                if dist(nx, ny, self.npcs[ni].x, self.npcs[ni].y) < rad + 14.0 {
                    let a = new_angle;
                    self.damage_npc(ni, speed_now * 0.45, self.player.in_vehicle == Some(vi), a);
                    if self.player.in_vehicle == Some(vi) {
                        self.register_crime(1.3, nx, ny, 300.0);
                    }
                }
            }
            // hit player (traffic / other drivers)
            if self.player.in_vehicle.is_none() && dist(nx, ny, self.player.x, self.player.y) < rad + 14.0 {
                self.damage_player(speed_now * 0.14, new_angle, false);
            }
        }
        // vehicle vs vehicle
        for oi in 0..self.vehicles.len() {
            if oi == vi {
                continue;
            }
            let o = &self.vehicles[oi];
            let (olen, _) = vehicle_dims(o.kind);
            let d = dist(nx, ny, o.x, o.y);
            if d < rad + olen * 0.34 && d > 0.01 {
                let dmg = speed_now * 0.18;
                if dmg > 4.0 {
                    self.damage_vehicle(vi, dmg, self.player.in_vehicle == Some(vi));
                    self.damage_vehicle(oi, dmg * 0.7, false);
                    self.play(SND_HIT);
                    self.shake(3.0, 0.2);
                }
                nvx *= 0.5;
                nvy *= 0.5;
            }
        }
        let driver_id;
        let (dvx, dvy, dang);
        let mut smoke_at: Option<(f32, f32, u32)> = None;
        {
            let veh = &mut self.vehicles[vi];
            veh.x = nx;
            veh.y = ny;
            veh.angle = new_angle;
            veh.vx = nvx;
            veh.vy = nvy;
            veh.throttle = throttle;
            veh.steering = steer;
            // smoke/fire when damaged
            veh.smoke_t -= dt;
            driver_id = veh.driver_npc;
            dvx = veh.x;
            dvy = veh.y;
            dang = veh.angle;
            if veh.hp < veh.max_hp * 0.4 && veh.smoke_t <= 0.0 {
                veh.smoke_t = 0.12;
                let sc = if veh.hp < veh.max_hp * 0.18 { 0xE86A3A } else { 0x5A5E64 };
                smoke_at = Some((veh.x + veh.angle.cos() * len * 0.3, veh.y - 10.0 + veh.angle.sin() * len * 0.3, sc));
            }
        }
        if let Some((sx, sy, sc)) = smoke_at {
            self.burst_particles(sx, sy, 1, sc, 24.0, 0.8);
        }
        // sync driver npc position
        if driver_id >= 0 {
            if let Some(ni) = self.npc_index_by_id(driver_id as u32) {
                self.npcs[ni].x = dvx;
                self.npcs[ni].y = dvy;
                self.npcs[ni].angle = dang;
            }
        }
    }

    fn update_traffic(&mut self, dt: f32) {
        for vi in 0..self.vehicles.len() {
            if self.player.in_vehicle == Some(vi) || self.vehicles[vi].parked || self.vehicles[vi].wrecked {
                continue;
            }
            let v = self.vehicles[vi].clone();
            // is it near an intersection?
            let ix = (v.x / ROAD_STEP).round() * ROAD_STEP;
            let iy = (v.y / ROAD_STEP).round() * ROAD_STEP;
            let at_inter = dist(v.x, v.y, ix, iy) < 30.0;
            let mut desired = v.angle;
            let quarter = std::f32::consts::FRAC_PI_2;
            let snapped = (v.angle / quarter).round() * quarter;
            if at_inter {
                if v.steering == 0.0 && dist(v.x, v.y, ix, iy) < 14.0 {
                    // choose straight / left / right for next leg (stored in steering)
                    let r = self.rng.int(-1, 1);
                    self.vehicles[vi].steering = r as f32 * 0.5 + 0.125 * r.signum() as f32; // encode -1/0/+1 in .5 steps approx
                    if r == 0 {
                        self.vehicles[vi].steering = 0.0;
                    }
                }
                let choice = (self.vehicles[vi].steering * 2.0).round();
                desired = snapped + choice * quarter;
            } else {
                desired = snapped;
                // reset choice encoding once we've left the intersection area
                if dist(v.x, v.y, ix, iy) > 60.0 {
                    self.vehicles[vi].steering = 0.0;
                }
            }
            // obstacle ahead?
            let ahead_x = v.x + v.angle.cos() * 52.0;
            let ahead_y = v.y + v.angle.sin() * 52.0;
            let mut blocked = false;
            if dist(ahead_x, ahead_y, self.player.x, self.player.y) < 34.0 && self.player.in_vehicle.is_none() {
                blocked = true;
            }
            for n in &self.npcs {
                if n.state != 4 && n.driver_of != vi as i32 && dist(ahead_x, ahead_y, n.x, n.y) < 30.0 {
                    blocked = true;
                    break;
                }
            }
            for oi in 0..self.vehicles.len() {
                if oi != vi && dist(ahead_x, ahead_y, self.vehicles[oi].x, self.vehicles[oi].y) < 46.0 {
                    blocked = true;
                    break;
                }
            }
            if self.world.building_at(ahead_x, ahead_y).is_some() {
                blocked = true;
                desired = snapped + quarter; // turn away from building
            }
            let diff = {
                let mut d = (desired - v.angle) % std::f32::consts::TAU;
                if d > std::f32::consts::PI { d -= std::f32::consts::TAU; }
                if d < -std::f32::consts::PI { d += std::f32::consts::TAU; }
                d
            };
            let steer = diff.clamp(-1.0, 1.0);
            let throttle = if blocked { 0.0 } else { 0.5 };
            self.step_vehicle(vi, throttle, steer, false, dt);
        }
    }
}

// ------------------------------------------------------------------ loot application
impl Game {
    fn apply_loot(&mut self, kind: &LootKind, x: f32, y: f32) -> bool {
        match kind {
            LootKind::Item(id, qty) => {
                self.add_item(id, *qty);
                let nm = ITEMS[item_by_id(id)].name;
                self.toast(&format!("+{} {}", qty, nm));
                self.play(SND_PICKUP);
                true
            }
            LootKind::Cash(n) => {
                self.player.cash += *n;
                self.toast(&format!("+${}", n));
                self.play(SND_COIN);
                true
            }
            LootKind::Weapon(def) => {
                if self.add_weapon(*def) {
                    let w = &WEAPONS[*def];
                    self.toast(&format!("{} [{}]", w.name, w.rarity.name()));
                    self.play(SND_PICKUP);
                    self.burst_particles(x, y - 10.0, 10, w.rarity.color(), 90.0, 0.6);
                    true
                } else {
                    false
                }
            }
            LootKind::Nothing => true,
        }
    }

    fn update_loot_pickup(&mut self) {
        if self.player.in_vehicle.is_some() || self.overlay != Overlay::None {
            return;
        }
        let mut i = 0;
        while i < self.loot.len() {
            let (lx, ly) = (self.loot[i].x, self.loot[i].y);
            if dist(self.player.x, self.player.y, lx, ly) < 30.0 {
                let kind = self.loot[i].kind.clone();
                if self.apply_loot(&kind, lx, ly) {
                    if let Some(ev) = &mut self.event {
                        if ev.kind == 4 {
                            if let LootKind::Item(id, _) = kind {
                                if ["burger", "soda", "fries", "sushi", "energy_drink", "beer"].contains(&id) {
                                    ev.loot_taken += 1;
                                }
                            }
                        }
                    }
                    self.loot.remove(i);
                    continue;
                }
            }
            i += 1;
        }
    }
}

// ------------------------------------------------------------------ context interaction
impl Game {
    fn night_now(&self) -> bool {
        self.time_min < 340.0 || self.time_min > 1170.0
    }

    fn shop_open_now(&self, shop_type: u8) -> bool {
        if self.player.wanted >= 3.0 && shop_type != SHOP_GUN && shop_type != SHOP_BLACKMARKET {
            return false;
        }
        if self.night_now() {
            return matches!(shop_type, SHOP_GUN | SHOP_BLACKMARKET | SHOP_RESTAURANT | SHOP_CAFE);
        }
        true
    }

    fn update_context(&mut self) {
        self.context = Context::None;
        self.context_label.clear();
        if self.overlay != Overlay::None || self.screen != Screen::Playing {
            return;
        }
        let (px, py) = (self.player.x, self.player.y);
        if self.player.in_vehicle.is_some() {
            return;
        }
        // 1) vehicles (highest priority)
        let mut best: Option<(usize, f32)> = None;
        for (i, v) in self.vehicles.iter().enumerate() {
            if v.wrecked {
                continue;
            }
            let d = dist(px, py, v.x, v.y);
            if d < 78.0 && best.map(|(_, bd)| d < bd).unwrap_or(true) {
                best = Some((i, d));
            }
        }
        if let Some((i, _)) = best {
            self.context = Context::Vehicle(i);
            let nm = vehicle_name(self.vehicles[i].kind);
            self.context_label = if self.vehicles[i].driver_npc >= 0 {
                format!("CARJACK {}", nm.to_uppercase())
            } else {
                format!("ENTER {}", nm.to_uppercase())
            };
            return;
        }
        // 2) event objectives
        if let Some(ev) = &self.event.clone() {
            if ev.kind == 1 && ev.stage >= 1 {
                for (i, v) in self.vehicles.iter().enumerate() {
                    if v.kind == 4 && dist(px, py, v.x, v.y) < 85.0 {
                        self.context = Context::VanSafe;
                        self.context_label = "CRACK THE SAFE".to_string();
                        let _ = i;
                        return;
                    }
                }
            }
            if ev.kind == 5 && dist(px, py, ev.x, ev.y) < 70.0 {
                self.context = Context::Airdrop;
                self.context_label = "OPEN AIRDROP".to_string();
                return;
            }
        }
        // 3) ground loot nearby (walk-over usually grabs it first)
        for (i, l) in self.loot.iter().enumerate() {
            if dist(px, py, l.x, l.y) < 42.0 {
                self.context = Context::Loot(i);
                self.context_label = "PICK UP".to_string();
                return;
            }
        }
        // 4) trash bins / dumpsters / pickupable props
        for (i, p) in self.world.props.iter().enumerate() {
            if p.broken {
                continue;
            }
            let d = dist(px, py, p.x, p.y);
            if d < 54.0 {
                if p.kind == 1 || p.kind == 2 {
                    if p.cooldown > 0.0 {
                        continue;
                    }
                    self.context = Context::Trash(i);
                    self.context_label = "SEARCH TRASH".to_string();
                    return;
                }
                if matches!(p.kind, 6 | 7 | 15 | 16) && self.player.action_kind == 0 {
                    self.context = Context::PropPickup(i);
                    self.context_label = "GRAB PROP".to_string();
                    return;
                }
            }
        }
        // 5) doors: shops, houses, stations
        for (i, b) in self.world.buildings.iter().enumerate() {
            if b.destroyed {
                continue;
            }
            if dist(px, py, b.door_x(), b.door_y()) < 64.0 {
                if b.kind == BLD_SHOP {
                    self.context = Context::ShopDoor(i);
                    let open = self.shop_open_now(b.shop_type);
                    self.context_label = format!("{}: {}", if open { "SHOP" } else { "CLOSED" }, b.name);
                    return;
                } else if b.kind == BLD_SPECIAL {
                    self.context = Context::HouseDoor(i);
                    self.context_label = b.name.clone();
                    return;
                } else if matches!(b.kind, BLD_HOUSE | BLD_VILLA | BLD_SHACK | BLD_APARTMENT) {
                    self.context = Context::HouseDoor(i);
                    self.context_label = "BREAK IN".to_string();
                    return;
                }
            }
        }
        for (i, st) in self.world.stations.iter().enumerate() {
            if dist(px, py, st.x, st.y) < 56.0 {
                self.context = Context::Station(i);
                self.context_label = format!("USE {}", st.name.to_uppercase());
                return;
            }
        }
        // 6) talk (lowest priority)
        let mut best_npc: Option<(u32, f32)> = None;
        for n in &self.npcs {
            if n.state == 4 || n.state == 7 {
                continue;
            }
            let d = dist(px, py, n.x, n.y);
            if d < 58.0 && best_npc.map(|(_, bd)| d < bd).unwrap_or(true) {
                best_npc = Some((n.id, d));
            }
        }
        if let Some((id, _)) = best_npc {
            if let Some(ni) = self.npc_index_by_id(id) {
                self.context = Context::Talk(id);
                let nm = self.npcs[ni].name.clone();
                self.context_label = format!("TALK {}", nm.to_uppercase());
            }
        }
    }

    fn enter_vehicle(&mut self, vi: usize) {
        if vi >= self.vehicles.len() || self.vehicles[vi].wrecked {
            return;
        }
        let driver_id = self.vehicles[vi].driver_npc;
        let parked = self.vehicles[vi].parked;
        self.player.in_vehicle = Some(vi);
        self.player.crouch = false;
        self.player.action_kind = 0;
        self.vehicles[vi].parked = false;
        if driver_id >= 0 {
            // carjack: drag the driver out
            if let Some(ni) = self.npc_index_by_id(driver_id as u32) {
                let (vx, vy) = (self.vehicles[vi].x, self.vehicles[vi].y);
                self.npcs[ni].driver_of = -1;
                self.npcs[ni].state = 1;
                self.npcs[ni].x = vx + 34.0;
                self.npcs[ni].y = vy + 10.0;
                self.npcs[ni].target = -1;
            }
            self.vehicles[vi].driver_npc = -1;
            let (vx, vy) = (self.vehicles[vi].x, self.vehicles[vi].y);
            self.register_crime(1.1, vx, vy, 320.0);
            self.toast("Carjacked!");
        } else if !parked {
            self.toast(&format!("Driving the {}", vehicle_name(self.vehicles[vi].kind)));
        } else {
            // stealing a parked car: crime if witnessed, small if unseen
            let (vx, vy) = (self.vehicles[vi].x, self.vehicles[vi].y);
            let w = self.register_crime(0.7, vx, vy, 300.0);
            if w > 0 {
                self.toast("Someone saw that...");
            }
            self.play(SND_CLICK);
        }
        if self.vehicles[vi].kind == 5 {
            self.add_wanted(0.8);
            self.toast("You stole a police cruiser!");
        }
        self.gain_stat_xp(STAT_DRIVING, 0.15);
    }

    fn exit_vehicle(&mut self) {
        if let Some(vi) = self.player.in_vehicle {
            let v = &self.vehicles[vi];
            let ex = v.x - v.angle.sin() * 30.0;
            let ey = v.y + v.angle.cos() * 30.0;
            self.player.x = ex;
            self.player.y = ey;
            self.player.in_vehicle = None;
            self.vehicles[vi].parked = true;
            let mut pxx = self.player.x;
            let mut pyy = self.player.y;
            collide_circle(&self.world, &mut pxx, &mut pyy, 14.0);
            self.player.x = pxx;
            self.player.y = pyy;
        }
    }

    fn do_context(&mut self) {
        match self.context {
            Context::None => {}
            Context::Vehicle(i) => self.enter_vehicle(i),
            Context::Trash(i) => {
                self.player.action_kind = 2;
                self.player.action_t = 1.1;
                self.player.action_arg = i;
                self.player.crouch = true;
            }
            Context::PropPickup(i) => {
                let kind = self.world.props[i].kind;
                let def = match kind {
                    6 => weapon_by_name("Traffic Cone"),
                    7 => weapon_by_name("Folding Chair"),
                    15 => weapon_by_name("Traffic Sign"),
                    16 => weapon_by_name("Fire Extinguisher"),
                    _ => weapon_by_name("Fists"),
                };
                if self.add_weapon(def) {
                    self.world.props[i].broken = true;
                    self.toast(&format!("Grabbed {}", WEAPONS[def].name));
                    self.play(SND_PICKUP);
                } else {
                    self.toast("Weapon slots full!");
                }
            }
            Context::Loot(i) => {
                if i < self.loot.len() {
                    let kind = self.loot[i].kind.clone();
                    let (lx, ly) = (self.loot[i].x, self.loot[i].y);
                    if self.apply_loot(&kind, lx, ly) {
                        self.loot.remove(i);
                    }
                }
            }
            Context::Talk(id) => self.open_dialog(id),
            Context::ShopDoor(i) => self.open_shop(i),
            Context::HouseDoor(i) => self.use_door(i),
            Context::Station(i) => {
                let name = self.world.stations[i].name;
                self.toast(&format!("Using {}...", name));
                self.player.action_kind = if self.world.stations[i].kind == 3 { 3 } else { 1 };
                self.player.action_t = 2.2;
                self.player.action_arg = i;
            }
            Context::Airdrop => self.do_airdrop_loot(),
            Context::LibraryShelf(i) => {
                self.player.action_kind = 3;
                self.player.action_t = 2.2;
                self.player.action_arg = i;
            }
            Context::VanSafe => self.do_van_safe(),
        }
    }

    fn use_door(&mut self, bi: usize) {
        let b = self.world.buildings[bi].clone();
        if b.name.contains("HOSPITAL") {
            if self.player.cash >= 30 {
                self.player.cash -= 30;
                self.player.hp = self.player.max_hp;
                self.player.dirty = 0.0;
                self.toast("Patched up at St. Chaos Hospital (-$30)");
            } else {
                self.toast("Treatment costs $30");
            }
            self.play(SND_PICKUP);
            return;
        }
        if b.name.contains("POLICE HQ") {
            if self.player.wanted > 0.3 {
                let fine = (self.player.wanted * 110.0) as i32;
                if self.player.cash >= fine {
                    self.player.cash -= fine;
                    self.player.wanted = 0.0;
                    self.crime_recent_t = 0.0;
                    self.toast(&format!("Paid the fine ${} — record cleared", fine));
                } else {
                    self.toast(&format!("Fine is ${} — not enough cash", fine));
                }
            } else {
                self.toast("The desk sergeant waves you off.");
            }
            return;
        }
        if b.name.contains("LIBRARY") {
            self.toast("Use the bookshelf outside to read.");
            return;
        }
        if b.name.contains("GYM") {
            self.toast("Equipment is set up outside. Get swole!");
            return;
        }
        // burglary
        if b.rob_cooldown > 0.0 {
            self.toast("This place was already cleaned out.");
            return;
        }
        let stealthy = self.player.crouch || self.night_now();
        let lockpick = self.item_count("lockpick") > 0;
        let roll = self.rng.range(0.0, 1.0)
            + soft(self.stat(STAT_STEALTH)) * 0.012
            + if stealthy { 0.18 } else { 0.0 }
            + if lockpick { 0.15 } else { 0.0 };
        self.world.buildings[bi].rob_cooldown = 120.0;
        if roll > 0.42 {
            let lck = self.stat(STAT_LCK);
            let drop = house_loot(&mut self.rng, lck, &mut self.pity);
            let (x, y) = (self.player.x, self.player.y);
            self.apply_loot(&drop, x, y);
            self.rep_change(REP_CIVILIAN, -2.0);
            self.register_crime(0.7, x, y, 280.0);
            self.gain_stat_xp(STAT_STEALTH, 0.5);
            self.toast("Clean burglary!");
            self.burst_particles(x, y - 8.0, 8, 0xE8C84A, 70.0, 0.5);
        } else {
            self.toast("Someone inside woke up!");
            self.register_crime(1.0, b.door_x(), b.door_y(), 300.0);
            let mut n = self.make_npc(ROLE_CIVILIAN, 0, b.door_x(), b.door_y() + 6.0);
            n.state = 2;
            n.target = -1;
            n.weapon = weapon_by_name("Kitchen Knife");
            self.npcs.push(n);
        }
    }

    fn complete_action(&mut self) {
        let kind = self.player.action_kind;
        let arg = self.player.action_arg;
        self.player.action_kind = 0;
        self.player.crouch = self.crouch_toggle;
        match kind {
            1 | 3 => {
                // exercise / reading at a station
                if arg < self.world.stations.len() {
                    let sk = self.world.stations[arg].kind;
                    let (x, y) = (self.world.stations[arg].x, self.world.stations[arg].y);
                    match sk {
                        0 => {
                            self.gain_stat_xp(STAT_STR, 0.9);
                            self.gain_stat_xp(STAT_COMBAT, 0.5);
                            self.player.stamina = (self.player.stamina - 14.0).max(0.0);
                            self.toast("Punch bag workout! +STR");
                            self.burst_particles(x, y - 16.0, 8, 0xE8C84A, 90.0, 0.4);
                        }
                        1 => {
                            self.gain_stat_xp(STAT_AGI, 0.8);
                            self.gain_stat_xp(STAT_END, 0.6);
                            self.player.stamina = (self.player.stamina - 18.0).max(0.0);
                            self.toast("Treadmill sprint! +AGI +END");
                        }
                        2 => {
                            self.gain_stat_xp(STAT_STR, 0.8);
                            self.gain_stat_xp(STAT_END, 0.5);
                            self.player.stamina = (self.player.stamina - 16.0).max(0.0);
                            self.toast("Weights session! +STR +END");
                        }
                        3 => {
                            let mut read_something = false;
                            for book in ["smart_book", "combat_book", "bible_of_chaos"] {
                                if self.item_count(book) > 0 {
                                    self.gain_stat_xp(STAT_INT, 2.0);
                                    self.toast(&format!("Read {} (+INT study)", ITEMS[item_by_id(book)].name));
                                    read_something = true;
                                    break;
                                }
                            }
                            if !read_something {
                                self.gain_stat_xp(STAT_INT, 0.4);
                                self.toast("You read a dusty encyclopedia. +INT");
                            }
                        }
                        _ => {
                            self.player.stamina = 100.0;
                            if self.crime_recent_t <= 0.0 {
                                self.heal_player(10.0);
                            }
                            self.player.dirty = (self.player.dirty - 0.25).max(0.0);
                            self.toast("Resting... stamina restored");
                        }
                    }
                    self.gain_xp(3.0);
                }
            }
            2 => {
                // trash rummage finished
                if arg < self.world.props.len() && !self.world.props[arg].broken {
                    self.world.props[arg].cooldown = if self.has_perk("scavenger") { 25.0 } else { 45.0 };
                    let lck = self.stat(STAT_LCK);
                    let scav = self.has_perk("scavenger");
                    let drop = trash_loot(&mut self.rng, lck, &mut self.pity, scav);
                    let (x, y) = (self.world.props[arg].x, self.world.props[arg].y);
                    match &drop {
                        LootKind::Nothing => self.toast("Only trash here."),
                        _ => {
                            self.apply_loot(&drop, x, y);
                        }
                    }
                    self.gain_stat_xp(STAT_LCK, 0.2);
                }
            }
            4 => {
                // vehicle repair finished (arg = vehicle idx)
                if arg < self.vehicles.len() {
                    let amt = if self.has_perk("mechanic") { 340.0 } else { 240.0 };
                    self.vehicles[arg].hp = (self.vehicles[arg].hp + amt).min(self.vehicles[arg].max_hp);
                    self.gain_stat_xp(STAT_DRIVING, 0.3);
                    self.toast("Vehicle repaired!");
                }
            }
            _ => {}
        }
    }
}

// ------------------------------------------------------------------ dialog & shops
impl Game {
    fn reaction_line(&mut self, npc: &Npc) -> String {
        let app = &self.player.appearance;
        if self.player.dirty > 0.45 || (app.blood_dirt && self.player.hp < self.player.max_hp * 0.5) {
            return (*self.rng.pick(CHAT_REACT_DIRTY)).to_string();
        }
        if app.identity_hidden() {
            return (*self.rng.pick(CHAT_REACT_MASKED)).to_string();
        }
        let pf = app.gang_faction();
        if pf != 0 && npc.role == ROLE_GANGSTER {
            return (*self.rng.pick(CHAT_REACT_GANG)).to_string();
        }
        if app.charisma_bonus() >= 3 {
            return (*self.rng.pick(CHAT_REACT_RICH)).to_string();
        }
        (*self.rng.pick(CHAT_LINES)).to_string()
    }

    fn open_dialog(&mut self, id: u32) {
        if let Some(ni) = self.npc_index_by_id(id) {
            self.dialog_npc = Some(id);
            let npc = self.npcs[ni].clone();
            self.dialog_text = if npc.role == ROLE_POLICE && self.player.wanted >= 2.0 {
                "Step away from the vehicle... er, person. You're wanted.".to_string()
            } else if npc.role == ROLE_LUNATIC {
                "MY SIGN! MY BEAUTIFUL SIGN BRAIN!".to_string()
            } else {
                self.reaction_line(&npc)
            };
            self.overlay = Overlay::Dialog;
            self.play(SND_CLICK);
        }
    }

    fn dialog_option(&mut self, opt: usize) {
        let id = match self.dialog_npc {
            Some(v) => v,
            None => return,
        };
        let ni = match self.npc_index_by_id(id) {
            Some(v) => v,
            None => return,
        };
        let (role, nx, ny) = (self.npcs[ni].role, self.npcs[ni].x, self.npcs[ni].y);
        match opt {
            0 => {
                // chat
                let npc = self.npcs[ni].clone();
                self.dialog_text = self.reaction_line(&npc);
                self.gain_stat_xp(STAT_CHA, 0.12);
            }
            1 => {
                // job / quest
                if self.player.quest.is_some() {
                    self.dialog_text = "Finish your current job first. Word travels fast here.".to_string();
                } else {
                    let q = self.make_quest(nx, ny);
                    self.dialog_text = format!("Listen: {}. Reward ${}.", quest_desc(&q), q.reward);
                    self.player.quest = Some(q);
                    self.toast("New job! Follow the green marker.");
                }
            }
            2 => {
                // flirt / beg / bribe depending on role
                if role == ROLE_POLICE {
                    let fine = (self.player.wanted * 90.0) as i32 + 60;
                    if self.player.wanted <= 0.2 {
                        self.dialog_text = "Shift's quiet. Stay out of trouble.".to_string();
                    } else if self.player.cash >= fine && self.rng.chance(0.55 + soft(self.stat(STAT_CHA)) * 0.03) {
                        self.player.cash -= fine;
                        self.player.wanted = 0.0;
                        self.crime_recent_t = 0.0;
                        self.dialog_text = "Fine. This never happened. Now scram.".to_string();
                        self.rep_change(REP_POLICE, -3.0);
                    } else {
                        self.dialog_text = "Nice try. That's bribery — and obstruction!".to_string();
                        self.add_wanted(0.5);
                        self.npcs[ni].state = 3;
                        self.overlay = Overlay::None;
                    }
                } else {
                    let roll = self.rng.range(0.0, 1.0) + soft(self.stat(STAT_CHA)) * 0.02 + (self.player.reputation[REP_CIVILIAN] * 0.001);
                    if roll > 0.52 {
                        let gift = *self.rng.pick(&["burger", "soda", "painkillers", "bandage"]);
                        self.add_item(gift, 1);
                        self.rep_change(REP_CIVILIAN, 3.0);
                        self.dialog_text = format!("Ha! Here, take a {}.", ITEMS[item_by_id(gift)].name);
                    } else {
                        self.dialog_text = "Not interested, stranger.".to_string();
                        self.rep_change(REP_CIVILIAN, -1.0);
                    }
                    self.gain_stat_xp(STAT_CHA, 0.2);
                }
            }
            3 => {
                // threaten
                if role == ROLE_POLICE || role == ROLE_GANGSTER && self.npcs[ni].faction != 0 && self.player.reputation[REP_RED] > -20.0 && role != ROLE_POLICE {
                    // gang might respect the muscle
                    if role == ROLE_GANGSTER && self.rng.chance(0.5) {
                        let amt = self.rng.int(20, 70);
                        self.player.cash += amt;
                        self.dialog_text = format!("Whoa, whoa! Take ${}. No trouble!", amt);
                        self.rep_change(REP_RED, -4.0);
                    } else {
                        self.dialog_text = "Are you threatening an officer?!".to_string();
                        self.add_wanted(0.8);
                        self.npcs[ni].state = 2;
                        self.npcs[ni].target = -1;
                        self.overlay = Overlay::None;
                    }
                } else {
                    let scare = soft(self.stat(STAT_STR)) * 0.03 + soft(self.stat(STAT_CHA)) * 0.01;
                    if self.rng.chance(0.45 + scare) {
                        let amt = self.rng.int(8, 45);
                        self.player.cash += amt;
                        self.dialog_text = format!("P-please take ${}! Just don't hurt me!", amt);
                        self.rep_change(REP_CIVILIAN, -4.0);
                    } else {
                        self.dialog_text = "Screw you! I'm calling the cops!".to_string();
                        self.npcs[ni].state = 6;
                        self.npcs[ni].wait_t = 2.5;
                        self.npcs[ni].state = 2;
                        self.npcs[ni].target = -1;
                        self.overlay = Overlay::None;
                    }
                }
            }
            _ => {
                self.overlay = Overlay::None;
                self.dialog_npc = None;
            }
        }
        if opt == 4 {
            self.play(SND_CLICK);
        }
    }

    fn make_quest(&mut self, from_x: f32, from_y: f32) -> Quest {
        let kind = self.rng.idx(4) as u8;
        let (qx, qy) = match kind {
            0 => {
                // deliver to a shop door
                let shops: Vec<usize> = self.world.buildings.iter().enumerate()
                    .filter(|(_, b)| b.kind == BLD_SHOP)
                    .map(|(i, _)| i).collect();
                if shops.is_empty() {
                    (from_x + 300.0, from_y)
                } else {
                    let bi = shops[self.rng.idx(shops.len())];
                    (self.world.buildings[bi].door_x(), self.world.buildings[bi].door_y())
                }
            }
            1 => (from_x, from_y), // fetch food, return here
            2 => {
                // steal a pickup/van: point at nearest large vehicle
                let mut best: Option<(f32, f32)> = None;
                let mut bd = f32::MAX;
                for v in &self.vehicles {
                    if matches!(v.kind, 2 | 3) && !v.wrecked {
                        let d = dist(from_x, from_y, v.x, v.y);
                        if d < bd {
                            bd = d;
                            best = Some((v.x, v.y));
                        }
                    }
                }
                best.unwrap_or((2600.0, 1900.0))
            }
            _ => (from_x + self.rng.pick(&[-420.0, 420.0]), from_y + self.rng.range(-200.0, 200.0)),
        };
        let reward = match kind {
            0 => self.rng.int(110, 190),
            1 => self.rng.int(80, 140),
            2 => self.rng.int(260, 420),
            _ => self.rng.int(150, 240),
        };
        Quest {
            kind, x: qx, y: qy, reward,
            giver: "local".to_string(),
            stage: 0, car_kind: 2,
        }
    }

    fn shop_price(&self, base: i32) -> i32 {
        let mut mult = 1.0f32 - soft(self.stat(STAT_CHA)) * 0.008;
        if self.has_perk("talker") {
            mult -= 0.12;
        }
        let rep_bonus = self.player.reputation[REP_CIVILIAN] * 0.001;
        mult -= rep_bonus;
        if self.player.wanted >= 2.0 {
            mult += 0.25;
        }
        (base as f32 * mult.clamp(0.45, 1.8)).max(1.0) as i32
    }

    fn open_shop(&mut self, bi: usize) {
        if bi >= self.world.buildings.len() {
            return;
        }
        let (stype, name, open) = {
            let b = &self.world.buildings[bi];
            (b.shop_type, b.name.clone(), self.shop_open_now(b.shop_type))
        };
        if !open {
            if self.player.wanted >= 3.0 {
                self.toast(&format!("{} is closed — too famous for them.", name));
                self.register_crime(0.3, self.player.x, self.player.y, 200.0);
            } else {
                self.toast(&format!("{} is closed right now.", name));
            }
            return;
        }
        self.shop_bldg = Some(bi);
        self.shop_entries = self.build_shop_stock(stype);
        self.dialog_text = name;
        self.overlay = Overlay::Shop;
        self.play(SND_CLICK);
    }

    fn build_shop_stock(&mut self, stype: u8) -> Vec<ShopEntry> {
        let mut out: Vec<ShopEntry> = Vec::new();
        let mut push_w = |out: &mut Vec<ShopEntry>, g: &Game, name: &str, mult: f32| {
            let wi = weapon_by_name(name);
            let price = g.shop_price(((WEAPONS[wi].price as f32) * mult) as i32);
            out.push(ShopEntry { weapon: wi as i32, item: -1, price, label: WEAPONS[wi].name.to_string() });
        };
        let mut push_i = |out: &mut Vec<ShopEntry>, g: &Game, id: &str, mult: f32| {
            let ii = item_by_id(id);
            let price = g.shop_price(((ITEMS[ii].price as f32) * mult) as i32 * if id.starts_with("ammo") { 10 } else { 1 });
            out.push(ShopEntry { weapon: -1, item: ii as i32, price, label: ITEMS[ii].name.to_string() });
        };
        match stype {
            SHOP_GUN => {
                push_w(&mut out, self, "9mm Pistol", 1.2);
                push_w(&mut out, self, "Revolver", 1.2);
                push_w(&mut out, self, "Folding SMG", 1.3);
                push_i(&mut out, self, "ammo_light", 1.2);
                push_i(&mut out, self, "lockpick", 1.0);
            }
            SHOP_BLACKMARKET => {
                push_w(&mut out, self, "Silenced Pistol", 1.3);
                push_w(&mut out, self, "Dual Pistols", 1.3);
                push_w(&mut out, self, "Frag Grenade", 1.2);
                push_w(&mut out, self, "EMP Grenade", 1.2);
                push_i(&mut out, self, "ammo_rifle", 1.2);
                push_i(&mut out, self, "lockpick", 1.0);
            }
            SHOP_SPORTS => {
                push_w(&mut out, self, "Wooden Bat", 1.0);
                push_w(&mut out, self, "Cricket Bat", 1.0);
                push_w(&mut out, self, "Brass Knuckles", 1.1);
                push_w(&mut out, self, "Traffic Cone", 1.0);
            }
            SHOP_HARDWARE => {
                push_w(&mut out, self, "Steel Pipe", 1.0);
                push_w(&mut out, self, "Crowbar", 1.0);
                push_w(&mut out, self, "Sledgehammer", 1.1);
                push_w(&mut out, self, "Nail Gun", 1.2);
                push_i(&mut out, self, "nails", 1.0);
                push_i(&mut out, self, "scrap", 1.0);
                push_i(&mut out, self, "repair_kit", 1.1);
                push_i(&mut out, self, "fuel_can", 1.0);
            }
            SHOP_RESTAURANT => {
                push_i(&mut out, self, "burger", 1.1);
                push_i(&mut out, self, "fries", 1.0);
                push_i(&mut out, self, "sushi", 1.2);
                push_i(&mut out, self, "soda", 1.0);
                push_i(&mut out, self, "meal_voucher", 1.0);
                out.pop(); // no voucher item exists; keep table clean
                push_w(&mut out, self, "Kitchen Knife", 1.0);
            }
            SHOP_BOOKS => {
                push_i(&mut out, self, "combat_book", 1.1);
                push_i(&mut out, self, "smart_book", 1.1);
                push_i(&mut out, self, "bible_of_chaos", 1.3);
                push_i(&mut out, self, "coffee", 1.0);
            }
            SHOP_CLOTHING => {
                push_i(&mut out, self, "beer", 1.2);
                push_i(&mut out, self, "painkillers", 1.0);
                push_w(&mut out, self, "Pocket Knife", 1.1);
            }
            SHOP_HUNTING => {
                push_w(&mut out, self, "Double-Barrel Shotgun", 1.1);
                push_w(&mut out, self, "Pump Shotgun", 1.1);
                push_w(&mut out, self, "Flare Gun", 1.2);
                push_i(&mut out, self, "ammo_shell", 1.1);
            }
            SHOP_CAFE => {
                push_i(&mut out, self, "coffee", 1.0);
                push_i(&mut out, self, "energy_drink", 1.1);
                push_i(&mut out, self, "sushi", 1.1);
                push_i(&mut out, self, "smart_book", 1.2);
            }
            _ => {
                push_i(&mut out, self, "burger", 1.0);
                push_i(&mut out, self, "soda", 1.0);
                push_i(&mut out, self, "bandage", 1.0);
                push_i(&mut out, self, "medkit", 1.1);
                push_i(&mut out, self, "ammo_light", 1.0);
                push_i(&mut out, self, "ammo_shell", 1.0);
                push_w(&mut out, self, "Pocket Knife", 1.0);
            }
        }
        out
    }

    fn buy_entry(&mut self, ei: usize) {
        if ei >= self.shop_entries.len() {
            return;
        }
        let e = self.shop_entries[ei].clone();
        if self.player.cash < e.price {
            self.toast("Not enough cash!");
            self.play(SND_CLICK);
            return;
        }
        if e.weapon >= 0 {
            if !self.add_weapon(e.weapon as usize) {
                self.toast("Weapon slots full!");
                return;
            }
        } else if e.item >= 0 {
            let id = ITEMS[e.item as usize].id;
            self.add_item(id, if id.starts_with("ammo") { 12 } else { 1 });
        }
        self.player.cash -= e.price;
        self.play(SND_CASH);
        self.toast(&format!("Bought {}", e.label));
        self.gain_stat_xp(STAT_CHA, 0.05);
    }

    fn sell_valuables(&mut self) {
        let mut total = 0i32;
        let ids: Vec<String> = self.player.items.iter().map(|(i, _)| i.clone()).collect();
        for id in ids {
            let def = &ITEMS[item_by_id(&id)];
            if def.kind == ItemKind::Valuable || def.kind == ItemKind::Material {
                let qty = self.item_count(&id);
                total += def.price * qty * 55 / 100;
                self.remove_item(&id, qty);
            }
        }
        if total > 0 {
            self.player.cash += total;
            self.toast(&format!("Sold junk & valuables for ${}", total));
            self.play(SND_CASH);
            self.rep_change(REP_CIVILIAN, 1.0);
        } else {
            self.toast("Nothing valuable to sell.");
        }
    }

    fn rob_shop(&mut self) {
        let bi = match self.shop_bldg {
            Some(v) => v,
            None => return,
        };
        if self.world.buildings[bi].rob_cooldown > 0.0 {
            self.toast("Register is empty (already robbed).");
            return;
        }
        self.world.buildings[bi].rob_cooldown = 150.0;
        let cash = self.rng.int(140, 420);
        self.player.cash += cash;
        self.toast(&format!("Robbed the register! +${}", cash));
        self.play(SND_CASH);
        self.shake(3.0, 0.25);
        let (x, y) = (self.player.x, self.player.y);
        self.register_crime(1.8, x, y, 400.0);
        self.rep_change(REP_CIVILIAN, -6.0);
        // shopkeeper flees
        for npc in self.npcs.iter_mut() {
            if npc.shop_bldg == bi as i32 && npc.state != 4 {
                npc.state = 1;
                npc.target = -1;
            }
        }
        self.gain_stat_xp(STAT_LCK, 0.3);
    }
}

fn quest_desc(q: &Quest) -> String {
    match q.kind {
        0 => "deliver this package to the marked shop".to_string(),
        1 => "fetch me a Burger and an Energy Drink, then come back".to_string(),
        2 => "steal a pickup or van and bring it to the industrial chop shop".to_string(),
        _ => "teach the gangster at the marked turf a lesson".to_string(),
    }
}

// ------------------------------------------------------------------ dynamic random events
impl Game {
    fn event_caps_ok(&self) -> bool {
        let alive = self.npcs.iter().filter(|n| n.state != 4).count();
        alive < MAX_NPCS - 5 && self.fires.len() < 7 && self.particles.len() < self.particle_cap() - 60
    }

    fn event_point(&mut self) -> (f32, f32) {
        for _ in 0..10 {
            let a = self.rng.range(0.0, std::f32::consts::TAU);
            let r = self.rng.range(520.0, 780.0);
            let mut x = (self.player.x + a.cos() * r).clamp(200.0, WORLD_W - 200.0);
            let mut y = (self.player.y + a.sin() * r).clamp(200.0, WORLD_H - 200.0);
            // snap to a road intersection-ish point
            x = (x / ROAD_STEP).round() * ROAD_STEP;
            y = (y / ROAD_STEP).round() * ROAD_STEP;
            if dist(x, y, self.player.x, self.player.y) > 340.0 && self.world.building_at(x, y).is_none() {
                return (x, y);
            }
        }
        (self.player.x + 600.0, self.player.y)
    }

    fn try_spawn_event(&mut self) {
        if self.event.is_some() || !self.event_caps_ok() {
            self.event_cd = 8.0;
            return;
        }
        let (px, py) = (self.player.x, self.player.y);
        let d = district_at(px, py);
        let night = self.night_now();
        let mut candidates: Vec<u8> = vec![0, 2, 4, 5];
        if matches!(d, District::Downtown | District::Slums | District::Industrial) {
            candidates.push(0);
            candidates.push(6);
        }
        candidates.push(1); // armored van anywhere on roads
        if night {
            candidates.push(3); // street race
        }
        if self.player.wanted >= 2.2 || self.player.reputation[REP_POLICE] < -30.0 {
            candidates.push(7);
            candidates.push(7);
        }
        let kind = candidates[self.rng.idx(candidates.len())];
        let (ex, ey) = if kind == 7 {
            let a = self.rng.range(0.0, std::f32::consts::TAU);
            (px + a.cos() * 380.0, py + a.sin() * 380.0)
        } else {
            self.event_point()
        };
        let mut ev = ActiveEvent {
            kind, x: ex, y: ey, timer: 90.0, stage: 0,
            joined_damage: 0.0, checkpoint: 0, bet: 0, van_safe_hp: 320.0, loot_taken: 0,
        };
        match kind {
            0 => {
                // TURF WAR: two gangs clash at an intersection
                let mut reds = Vec::new();
                let mut blues = Vec::new();
                for k in 0..3 {
                    let id = self.add_event_npc(ROLE_GANGSTER, 1, ex - 70.0 + k as f32 * 22.0, ey - 40.0 + k as f32 * 26.0);
                    reds.push(id);
                }
                for k in 0..3 {
                    let id = self.add_event_npc(ROLE_GANGSTER, 2, ex + 70.0 - k as f32 * 22.0, ey + 40.0 - k as f32 * 26.0);
                    blues.push(id);
                }
                for (k, id) in reds.iter().enumerate() {
                    if let Some(ni) = self.npc_index_by_id(*id) {
                        self.npcs[ni].state = 2;
                        self.npcs[ni].target = blues[k % blues.len()] as i32;
                    }
                }
                for (k, id) in blues.iter().enumerate() {
                    if let Some(ni) = self.npc_index_by_id(*id) {
                        self.npcs[ni].state = 2;
                        self.npcs[ni].target = reds[k % reds.len()] as i32;
                    }
                }
                // wrecked cars + smoke for atmosphere
                for k in 0..2 {
                    let hp = vehicle_max_hp(0);
                    self.vehicles.push(Vehicle {
                        x: ex + (k as f32 - 0.5) * 130.0, y: ey + (k as f32) * 60.0 - 20.0,
                        angle: self.rng.range(0.0, 3.0), vx: 0.0, vy: 0.0, kind: 0,
                        color: CAR_COLORS[self.rng.idx(CAR_COLORS.len())],
                        hp: hp * 0.3, max_hp: hp, driver_npc: -1, parked: true,
                        throttle: 0.0, steering: 0.0, smoke_t: 0.0, wrecked: false,
                    });
                }
                ev.timer = 75.0;
                self.banner_show("TURF WAR NEARBY!");
            }
            1 => {
                // ARMORED VAN stranded with guards
                let hp = vehicle_max_hp(4);
                self.vehicles.push(Vehicle {
                    x: ex, y: ey, angle: 0.4, vx: 0.0, vy: 0.0, kind: 4,
                    color: 0x7A8898, hp, max_hp: hp, driver_npc: -1, parked: true,
                    throttle: 0.0, steering: 0.0, smoke_t: 2.0, wrecked: false,
                });
                for k in 0..3 {
                    let a = k as f32 * 2.1;
                    let id = self.add_event_npc(ROLE_GANGSTER, 0, ex + a.cos() * 55.0, ey + a.sin() * 55.0 + 14.0);
                    if let Some(ni) = self.npc_index_by_id(id) {
                        self.npcs[ni].weapon = weapon_by_name("9mm Pistol");
                        self.npcs[ni].faction = 0;
                        self.npcs[ni].state = 5;
                        self.npcs[ni].wait_t = 999.0;
                        self.npcs[ni].home_x = ex;
                        self.npcs[ni].home_y = ey;
                    }
                }
                ev.timer = 120.0;
                self.banner_show("ARMORED VAN STRANDED");
            }
            2 => {
                // ARMED LUNATIC
                let id = self.add_event_npc(ROLE_LUNATIC, 0, ex, ey);
                if let Some(ni) = self.npc_index_by_id(id) {
                    self.npcs[ni].name = "WEAPON FREAK".to_string();
                    self.npcs[ni].weapon = *self.rng.pick(&[
                        weapon_by_name("Traffic Sign"),
                        weapon_by_name("Angle Grinder"),
                        weapon_by_name("Folding Chair"),
                    ]);
                    self.npcs[ni].state = 2;
                    self.npcs[ni].target = -1;
                }
                ev.timer = 70.0;
                self.banner_show("ARMED LUNATIC ON THE LOOSE!");
            }
            3 => {
                // STREET RACE (night)
                for k in 0..2 {
                    let hp = vehicle_max_hp(8);
                    self.vehicles.push(Vehicle {
                        x: ex - 60.0 + k as f32 * 120.0, y: ey,
                        angle: 0.0, vx: 0.0, vy: 0.0, kind: 8,
                        color: if k == 0 { 0xC23C3C } else { 0x3C6EA8 },
                        hp, max_hp: hp, driver_npc: -1, parked: true,
                        throttle: 0.0, steering: 0.0, smoke_t: 0.0, wrecked: false,
                    });
                    let a = self.rng.range(0.0, 6.28);
                    self.add_event_npc(ROLE_CIVILIAN, 0, ex + a.cos() * 90.0, ey + a.sin() * 60.0 + 20.0);
                }
                if self.player.cash >= 100 && self.rng.chance(0.8) {
                    self.player.cash -= 100;
                    ev.bet = 100;
                }
                ev.timer = 90.0;
                self.banner_show("UNDERGROUND STREET RACE!");
                self.toast("Enter a sports car here to race the checkpoints!");
            }
            4 => {
                // FOOD TRUCK CRASH
                let hp = vehicle_max_hp(3);
                self.vehicles.push(Vehicle {
                    x: ex, y: ey, angle: 0.7, vx: 0.0, vy: 0.0, kind: 3,
                    color: 0xE8B088, hp: hp * 0.5, max_hp: hp, driver_npc: -1, parked: true,
                    throttle: 0.0, steering: 0.0, smoke_t: 1.0, wrecked: false,
                });
                for _ in 0..12 {
                    let id = ITEMS[item_by_id(*self.rng.pick(&["burger", "fries", "soda", "sushi", "energy_drink", "beer"]))].id;
                    self.loot.push(LootDrop {
                        x: ex + self.rng.range(-120.0, 120.0),
                        y: ey + self.rng.range(-80.0, 80.0),
                        kind: LootKind::Item(id, 1),
                        bob: 0.0, life: 110.0,
                    });
                }
                for _ in 0..3 {
                    let o1 = self.rng.range(-220.0, 220.0);
                    let o2 = self.rng.range(-160.0, 160.0);
                    let id = self.add_event_npc(ROLE_CIVILIAN, 0, ex + o1, ey + o2);
                    if let Some(ni) = self.npc_index_by_id(id) {
                        self.npcs[ni].tx = ex + self.rng.range(-90.0, 90.0);
                        self.npcs[ni].ty = ey + self.rng.range(-60.0, 60.0);
                    }
                }
                ev.timer = 55.0;
                self.banner_show("FOOD TRUCK CRASHED!");
            }
            5 => {
                // MYSTERY AIRDROP
                self.world.props.push(Prop {
                    x: ex, y: ey, kind: 11, hp: 220.0, max_hp: 220.0, broken: false,
                    cooldown: 0.0, seed: 424242,
                });
                self.fires.push(FireZone { x: ex, y: ey, r: 30.0, timer: 999.0, dps: 0.0, hostile: false });
                for k in 0..2 {
                    let id = self.add_event_npc(ROLE_GANGSTER, 2, ex + (k as f32 - 0.5) * 160.0, ey + 70.0);
                    if let Some(ni) = self.npc_index_by_id(id) {
                        self.npcs[ni].tx = ex;
                        self.npcs[ni].ty = ey;
                    }
                }
                let pid = self.add_event_npc(ROLE_POLICE, 0, ex - 180.0, ey - 60.0);
                if let Some(ni) = self.npc_index_by_id(pid) {
                    self.npcs[ni].tx = ex;
                    self.npcs[ni].ty = ey;
                }
                ev.timer = 100.0;
                self.banner_show("MYSTERY AIRDROP IN THE CITY!");
            }
            6 => {
                // BUILDING FIRE
                let mut chosen: Option<usize> = None;
                let mut bd = f32::MAX;
                for (i, b) in self.world.buildings.iter().enumerate() {
                    if b.destroyed || b.kind == BLD_WAREHOUSE || b.kind == BLD_FACTORY || b.kind == BLD_SHOP {
                        let dd = dist(ex, ey, b.cx(), b.cy());
                        if dd < bd {
                            bd = dd;
                            chosen = Some(i);
                        }
                    }
                }
                if let Some(bi) = chosen {
                    let b = &self.world.buildings[bi];
                    ev.x = b.cx();
                    ev.y = b.door_y();
                    for k in 0..3 {
                        self.fires.push(FireZone {
                            x: b.cx() + (k as f32 - 1.0) * 44.0,
                            y: b.door_y() - 16.0,
                            r: 52.0, timer: self.rng.range(30.0, 45.0), dps: 24.0, hostile: true,
                        });
                    }
                }
                for _ in 0..2 {
                    let o1 = self.rng.range(-80.0, 80.0);
                    self.add_event_npc(ROLE_FIREFIGHTER, 0, ex + o1, ey + 60.0);
                }
                for _ in 0..3 {
                    let dx = self.rng.range(-200.0, 200.0);
                    let dy = self.rng.range(0.0, 160.0);
                    self.add_event_npc(ROLE_CIVILIAN, 0, ex + dx, ey + dy);
                }
                ev.timer = 60.0;
                self.banner_show("BUILDING FIRE!");
            }
            7 => {
                // BOUNTY HUNTERS
                for k in 0..3 {
                    let a = k as f32 * 2.1 + self.rng.range(0.0, 0.8);
                    let id = self.add_event_npc(ROLE_HUNTER, 0, px + a.cos() * 360.0, py + a.sin() * 360.0);
                    if let Some(ni) = self.npc_index_by_id(id) {
                        self.npcs[ni].state = 2;
                        self.npcs[ni].target = -1;
                        self.npcs[ni].name = "BOUNTY HUNTER".to_string();
                    }
                }
                ev.timer = 80.0;
                self.banner_show("BOUNTY HUNTERS ARE HERE!");
            }
            _ => {}
        }
        self.event = Some(ev);
    }

    fn end_event(&mut self, msg: &str) {
        if !msg.is_empty() {
            self.banner_show(msg);
        }
        for npc in self.npcs.iter_mut() {
            if npc.event_owned && npc.state != 4 {
                npc.event_owned = false;
                if npc.state == 2 {
                    npc.state = 0;
                    npc.target = -2;
                }
            }
        }
        // clear airdrop smoke
        self.fires.retain(|f| f.hostile || f.timer < 900.0);
        self.event = None;
        self.event_cd = self.rng.range(30.0, 55.0);
    }

    fn event_objective(&self) -> String {
        match &self.event {
            None => String::new(),
            Some(ev) => match ev.kind {
                0 => "TURF WAR: pick a side or loot the aftermath!".to_string(),
                1 => {
                    if ev.stage == 0 {
                        "ARMORED VAN: take out the guards!".to_string()
                    } else if ev.stage == 1 {
                        "ARMORED VAN: crack the safe (attack the van / use explosives)!".to_string()
                    } else {
                        "ARMORED VAN: grab the cash!".to_string()
                    }
                }
                2 => "ARMED LUNATIC: stop the rampage!".to_string(),
                3 => {
                    if ev.stage == 0 {
                        "STREET RACE: enter a sports car at the start line!".to_string()
                    } else {
                        format!("STREET RACE: checkpoint {}/3 — GO!", ev.checkpoint + 1)
                    }
                }
                4 => format!("FOOD CRASH: grab the scattered food! ({}/5)", ev.loot_taken.min(5)),
                5 => "AIRDROP: secure the crate before the others do!".to_string(),
                6 => "BUILDING FIRE: stay back or loot the chaos!".to_string(),
                7 => "BOUNTY HUNTERS: drop them or escape!".to_string(),
                _ => String::new(),
            },
        }
    }

    fn update_event(&mut self, dt: f32) {
        self.event_cd -= dt;
        if self.event.is_none() {
            if self.event_cd <= 0.0 && self.screen == Screen::Playing && self.overlay == Overlay::None {
                self.try_spawn_event();
            }
            return;
        }
        let ev = self.event.clone().unwrap();
        let mut end_msg = "";
        let mut ended = false;
        match ev.kind {
            0 => {
                let reds_alive = self.npcs.iter().filter(|n| n.event_owned && n.faction == 1 && n.state != 4).count();
                let blues_alive = self.npcs.iter().filter(|n| n.event_owned && n.faction == 2 && n.state != 4).count();
                let pdist = dist(ev.x, ev.y, self.player.x, self.player.y);
                if reds_alive == 0 || blues_alive == 0 {
                    ended = true;
                    end_msg = "TURF WAR OVER";
                    if self.player.cash >= 0 {
                        let win_faction = if reds_alive > 0 { REP_RED } else { REP_BLUE };
                        self.rep_change(win_faction, 6.0);
                    }
                    if pdist < 420.0 {
                        let reward = self.rng.int(60, 140);
                        self.player.cash += reward;
                        self.toast(&format!("War loot: +${}", reward));
                    }
                } else if ev.timer <= 0.0 || pdist > 1400.0 {
                    ended = true;
                    end_msg = "The gangs melted away...";
                }
            }
            1 => {
                let guards_alive = self.npcs.iter().filter(|n| n.event_owned && n.state != 4).count();
                let mut stage = ev.stage;
                if stage == 0 && guards_alive == 0 {
                    stage = 1;
                    if let Some(e2) = &mut self.event {
                        e2.stage = 1;
                    }
                    self.toast("Guards down! Now crack the safe with explosives/attacks!");
                }
                // van destroyed?
                let mut van_wrecked = false;
                for v in &self.vehicles {
                    if v.kind == 4 && dist(ev.x, ev.y, v.x, v.y) < 60.0 && v.wrecked {
                        van_wrecked = true;
                    }
                }
                if van_wrecked && stage >= 1 {
                    ended = true;
                    end_msg = "ARMORED VAN CRACKED!";
                    let big = self.rng.int(500, 950);
                    for _ in 0..3 {
                        self.loot.push(LootDrop {
                            x: ev.x + self.rng.range(-30.0, 30.0), y: ev.y + self.rng.range(-20.0, 20.0),
                            kind: LootKind::Cash(big / 3), bob: 0.0, life: 120.0,
                        });
                    }
                    self.add_wanted(1.6);
                    self.rep_change(REP_POLICE, -12.0);
                    self.gain_xp(20.0);
                } else if ev.timer <= 0.0 {
                    ended = true;
                    end_msg = "The van drove off...";
                }
            }
            2 => {
                if ev.stage >= 2 {
                    ended = true;
                    end_msg = "LUNATIC STOPPED!";
                    // bonus rare drop near event center
                    let lck = self.stat(STAT_LCK);
                    let rarity = roll_rarity(&mut self.rng, lck, &mut self.pity);
                    let pool: Vec<usize> = WEAPONS.iter().enumerate()
                        .filter(|(_, w)| w.rarity == rarity)
                        .map(|(i, _)| i).collect();
                    if !pool.is_empty() {
                        let wi = pool[self.rng.idx(pool.len())];
                        self.loot.push(LootDrop { x: ev.x, y: ev.y, kind: LootKind::Weapon(wi), bob: 0.0, life: 120.0 });
                    }
                    self.rep_change(REP_CIVILIAN, 8.0);
                    self.gain_xp(18.0);
                } else if ev.timer <= 0.0 {
                    ended = true;
                    end_msg = "The lunatic vanished...";
                }
            }
            3 => {
                if ev.stage == 0 {
                    if self.player.in_vehicle.is_some() {
                        let vi = self.player.in_vehicle.unwrap();
                        if self.vehicles[vi].kind == 8 {
                            if let Some(e2) = &mut self.event {
                                e2.stage = 1;
                                e2.timer = 50.0;
                            }
                            self.toast("Race started! Hit the green checkpoints!");
                        }
                    }
                    if ev.timer <= 0.0 {
                        ended = true;
                        end_msg = "Street race fizzled out.";
                    }
                } else {
                    let cps = [
                        (ev.x + 400.0, ev.y),
                        (ev.x + 400.0, ev.y + 400.0),
                        (ev.x, ev.y + 400.0),
                    ];
                    let ci = ev.checkpoint.min(2);
                    let (cx, cy) = cps[ci];
                    let cx = cx.clamp(80.0, WORLD_W - 80.0);
                    let cy = cy.clamp(80.0, WORLD_H - 80.0);
                    if self.player.in_vehicle.is_some() && dist(cx, cy, self.player.x, self.player.y) < 78.0 {
                        self.burst_particles(cx, cy, 18, 0x6FC96F, 140.0, 0.6);
                        self.play(SND_COIN);
                        if let Some(e2) = &mut self.event {
                            e2.checkpoint += 1;
                        }
                        if ev.checkpoint + 1 >= 3 {
                            ended = true;
                            end_msg = "YOU WON THE STREET RACE!";
                            let prize = 220 + ev.bet * 2;
                            self.player.cash += prize;
                            self.toast(&format!("Race prize: +${}", prize));
                            self.gain_stat_xp(STAT_DRIVING, 2.0);
                            self.gain_xp(16.0);
                        } else {
                            self.toast("Checkpoint!");
                        }
                    }
                    if ev.timer <= 0.0 && !ended {
                        ended = true;
                        end_msg = "Race time expired.";
                    }
                }
            }
            4 => {
                if ev.loot_taken >= 5 {
                    ended = true;
                    end_msg = "Free food feast!";
                    self.gain_stat_xp(STAT_END, 0.5);
                } else if ev.timer <= 0.0 {
                    ended = true;
                    end_msg = "The crowd cleaned it up.";
                }
            }
            5 => {
                if ev.stage >= 2 {
                    ended = true;
                    end_msg = "AIRDROP SECURED!";
                } else if ev.timer <= 0.0 {
                    ended = true;
                    end_msg = "Airdrop scavenged by others...";
                    for p in self.world.props.iter_mut() {
                        if p.seed == 424242 {
                            p.broken = true;
                        }
                    }
                }
                // keep smoke alive
                if !ended && !self.fires.iter().any(|f| !f.hostile) {
                    self.fires.push(FireZone { x: ev.x, y: ev.y, r: 30.0, timer: 999.0, dps: 0.0, hostile: false });
                }
            }
            6 => {
                let any_fire = self.fires.iter().any(|f| f.hostile && dist(ev.x, ev.y, f.x, f.y) < 260.0);
                if !any_fire {
                    ended = true;
                    end_msg = "Fire's out. City breathes again.";
                    self.rep_change(REP_CIVILIAN, 5.0);
                    if dist(ev.x, ev.y, self.player.x, self.player.y) < 300.0 {
                        self.player.cash += 80;
                        self.toast("Helped at the scene: +$80");
                    }
                }
            }
            7 => {
                let alive = self.npcs.iter().filter(|n| n.event_owned && n.state != 4).count();
                if alive == 0 {
                    ended = true;
                    end_msg = "BOUNTY HUNTERS DROPPED!";
                    self.player.cash += 260;
                    self.toast("Took their bounty money: +$260");
                    self.player.wanted = (self.player.wanted - 0.6).max(0.0);
                    self.gain_xp(18.0);
                } else if ev.timer <= 0.0 {
                    ended = true;
                    end_msg = "You lost the hunters.";
                }
            }
            _ => {}
        }
        if ended {
            self.end_event(end_msg);
            return;
        }
        if let Some(e2) = &mut self.event {
            e2.timer -= dt;
        }
    }

    fn do_airdrop_loot(&mut self) {
        // legendary-leaning crate (pity helps)
        let roll = self.rng.range(0.0, 1.0) + self.pity * 0.01 + soft(self.stat(STAT_LCK)) * 0.008;
        let rarity = if roll > 0.82 {
            Rarity::Legendary
        } else if roll > 0.45 {
            Rarity::Epic
        } else if roll > 0.8 {
            Rarity::Rare
        } else {
            Rarity::Rare
        };
        let pool: Vec<usize> = WEAPONS.iter().enumerate()
            .filter(|(_, w)| w.rarity == rarity)
            .map(|(i, _)| i).collect();
        let (ex, ey) = match &self.event {
            Some(ev) => (ev.x, ev.y),
            None => (self.player.x, self.player.y),
        };
        if let Some(e2) = &mut self.event {
            e2.stage = 2;
        }
        if !pool.is_empty() {
            let wi = pool[self.rng.idx(pool.len())];
            self.loot.push(LootDrop { x: ex + 16.0, y: ey + 12.0, kind: LootKind::Weapon(wi), bob: 0.0, life: 120.0 });
        }
        for _ in 0..2 {
            self.loot.push(LootDrop {
                x: ex + self.rng.range(-24.0, 24.0), y: ey + self.rng.range(-14.0, 14.0),
                kind: LootKind::Item(*self.rng.pick(&["ammo_rifle", "ammo_heavy", "medkit"]), 1),
                bob: 0.0, life: 120.0,
            });
        }
        self.player.cash += self.rng.int(100, 260);
        self.toast("Airdrop loot secured!");
        self.register_crime(1.4, ex, ey, 420.0);
        // converged rivals pounce
        for npc in self.npcs.iter_mut() {
            if npc.event_owned && npc.state != 4 && npc.state != 7 {
                npc.state = 2;
                npc.target = -1;
            }
        }
        self.pity = 0.0;
    }

    fn do_van_safe(&mut self) {
        let (ex, ey) = match &self.event {
            Some(ev) => (ev.x, ev.y),
            None => return,
        };
        // find explosives in inventory
        let mut used = false;
        let names = ["Frag Grenade", "Pipe Bomb", "Remote C4", "RPG Launcher", "Molotov Cocktail"];
        for name in names {
            let wi = weapon_by_name(name);
            if let Some(pos) = self.player.weapons.iter().position(|w| w.def == wi && w.count > 0) {
                self.player.weapons[pos].count -= 1;
                used = true;
                break;
            }
            if let Some(pos) = self.player.weapons.iter().position(|w| w.def == wi && WEAPONS[wi].kind == WeaponKind::Chaos) {
                if self.player.weapons[pos].mag > 0 {
                    self.player.weapons[pos].mag -= 1;
                    used = true;
                    break;
                }
            }
        }
        self.cleanup_spent_weapons();
        let dmg = if used { 150.0 } else { 45.0 };
        self.burst_particles(ex, ey, 16, 0xF2C84A, 150.0, 0.5);
        self.play(SND_EXPLOSION);
        self.shake(6.0, 0.3);
        let mut broke = false;
        if let Some(ev) = &mut self.event {
            ev.van_safe_hp -= dmg;
            if ev.van_safe_hp <= 0.0 {
                broke = true;
            }
        }
        if broke {
            // blow the van itself
            for vi in 0..self.vehicles.len() {
                if self.vehicles[vi].kind == 4 && dist(ex, ey, self.vehicles[vi].x, self.vehicles[vi].y) < 70.0 {
                    self.vehicles[vi].hp = 0.0;
                    self.vehicles[vi].wrecked = true;
                }
            }
            self.explosion_queue.push((ex, ey, 110.0, 45.0, true));
            self.toast("Safe blown open!");
        } else {
            self.toast(if used { "BOOM! Safe cracked further..." } else { "Too tough — bring explosives!" });
        }
        self.register_crime(1.6, ex, ey, 420.0);
        self.gain_stat_xp(STAT_INT, 0.3);
    }
}

// ------------------------------------------------------------------ quests
impl Game {
    fn update_quest(&mut self) {
        let q = match &self.player.quest {
            Some(v) => v.clone(),
            None => return,
        };
        let (px, py) = (self.player.x, self.player.y);
        let d = dist(px, py, q.x, q.y);
        let mut complete = false;
        match q.kind {
            0 => {
                if d < 70.0 && q.stage == 0 {
                    complete = true;
                }
            }
            1 => {
                if d < 75.0 && q.stage == 0 {
                    if self.item_count("burger") > 0 && self.item_count("energy_drink") > 0 {
                        self.remove_item("burger", 1);
                        self.remove_item("energy_drink", 1);
                        complete = true;
                    } else {
                        // gentle reminder (throttled by toast cap behavior)
                        if self.rng.chance(0.002) {
                            self.toast("Need: 1 Burger + 1 Energy Drink");
                        }
                    }
                }
            }
            2 => {
                if q.stage == 0 {
                    if let Some(vi) = self.player.in_vehicle {
                        if matches!(self.vehicles[vi].kind, 2 | 3) && dist(px, py, q.x, q.y) < 340.0 {
                            if let Some(qq) = &mut self.player.quest {
                                qq.stage = 1;
                                qq.x = 2650.0;
                                qq.y = 1980.0;
                            }
                            self.toast("Now deliver it to the chop shop (SE port)!");
                            return;
                        }
                    }
                } else if d < 80.0 && self.player.in_vehicle.is_some() {
                    complete = true;
                    if let Some(vi) = self.player.in_vehicle {
                        self.vehicles.remove(vi);
                        self.player.in_vehicle = None;
                    }
                }
            }
            _ => {
                // beat gangster: cleared the marked turf
                let any_gang = self.npcs.iter().any(|n| n.role == ROLE_GANGSTER && n.state != 4 && dist(n.x, n.y, q.x, q.y) < 480.0);
                if !any_gang && d < 600.0 {
                    complete = true;
                }
            }
        }
        if complete {
            self.player.cash += q.reward;
            self.toast(&format!("Job done! +${}", q.reward));
            self.play(SND_CASH);
            self.rep_change(REP_CIVILIAN, 4.0);
            self.gain_xp(10.0);
            self.player.quest = None;
        }
    }

    fn quest_marker(&self) -> Option<(f32, f32)> {
        self.player.quest.as_ref().map(|q| (q.x, q.y))
    }
}

// ------------------------------------------------------------------ player update
fn gas_zone(w: f32, h: f32) -> (f32, f32, f32, f32) {
    (w - 150.0, h - 190.0, 92.0, 76.0)
}
fn brake_zone(w: f32, h: f32) -> (f32, f32, f32, f32) {
    (w - 150.0, h - 104.0, 92.0, 76.0)
}
fn drift_zone(w: f32, h: f32) -> (f32, f32, f32, f32) {
    (w - 258.0, h - 104.0, 92.0, 76.0)
}
fn in_zone(x: f32, y: f32, z: (f32, f32, f32, f32)) -> bool {
    x >= z.0 && x <= z.0 + z.2 && y >= z.1 && y <= z.1 + z.3
}

impl Game {
    fn view_zoom(&self) -> f32 {
        let sh = screen_height();
        (sh / 720.0).clamp(0.62, 1.3)
    }

    fn derived_max_hp(&self) -> f32 {
        100.0 + soft(self.stat(STAT_END)) * 4.0 + if self.has_perk("tough") { 25.0 } else { 0.0 }
    }

    fn update_player(&mut self, dt: f32) {
        // timers
        self.player.attack_cd = (self.player.attack_cd - dt).max(0.0);
        self.player.hurt_t = (self.player.hurt_t - dt).max(0.0);
        self.player.last_damage_t += dt;
        self.combo_t -= dt;
        if self.combo_t <= 0.0 {
            self.combo = 0;
        }
        if self.player.attack_t >= 0.0 {
            self.player.attack_t += dt * 3.4;
            if self.player.attack_t >= 1.0 {
                self.player.attack_t = -1.0;
            }
        }
        // burst fire (auto weapons after right-stick release)
        if self.burst_left > 0 {
            self.burst_t -= dt;
            if self.burst_t <= 0.0 && self.player.attack_cd <= 0.0 {
                let aim = if self.aim_active { self.aim_angle } else { self.player.aim };
                self.player_attack(aim, false);
                self.burst_left -= 1;
                self.burst_t = 0.09;
                if self.burst_left <= 0 {
                    self.burst_left = 0;
                }
            }
        }
        if self.player.reload_t > 0.0 {
            self.player.reload_t -= dt;
            if self.player.reload_t <= 0.0 {
                self.finish_reload();
                self.toast("Reloaded");
            }
        }
        // buffs
        let mut i = 0;
        while i < self.player.buffs.len() {
            self.player.buffs[i].2 -= dt;
            if self.player.buffs[i].2 <= 0.0 {
                self.player.buffs.remove(i);
            } else {
                i += 1;
            }
        }
        self.player.max_hp = self.derived_max_hp();
        if self.player.hp > self.player.max_hp {
            self.player.hp = self.player.max_hp;
        }
        // stamina / slow regen
        if self.player.last_damage_t > 6.0 && self.has_perk("tough") {
            self.heal_player(1.5 * dt);
        }
        self.player.dirty = (self.player.dirty - dt * 0.004).max(0.0);

        // wanted decay when unseen
        self.wanted_seen_t -= dt;
        self.crime_recent_t -= dt;
        if self.wanted_seen_t <= 0.0 && self.crime_recent_t <= 0.0 && self.player.wanted > 0.0 {
            self.player.wanted = (self.player.wanted - dt * 0.022).max(0.0);
        }
        // police response spawner
        if self.player.wanted >= 1.0 {
            self.police_spawn_t -= dt;
            if self.police_spawn_t <= 0.0 {
                self.spawn_police_response();
                self.police_spawn_t = match self.player.wanted {
                    v if v >= 4.0 => 9.0,
                    v if v >= 3.0 => 13.0,
                    v if v >= 2.0 => 19.0,
                    _ => 26.0,
                };
            }
        }

        if self.player.in_vehicle.is_some() {
            self.update_driving(dt);
            return;
        }

        // ---- action in progress (exercise/rummage/read) locks movement
        if self.player.action_kind != 0 {
            self.player.action_t -= dt;
            self.player.moving = false;
            self.player.walk_phase += dt * 7.0;
            if self.player.action_t <= 0.0 {
                self.complete_action();
            }
            self.player.crouch = self.player.action_kind == 2 || self.crouch_toggle;
            return;
        }

        // ---- movement input
        let mut mx = 0.0f32;
        let mut my = 0.0f32;
        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) { mx -= 1.0; }
        if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) { mx += 1.0; }
        if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) { my -= 1.0; }
        if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) { my += 1.0; }
        if let Some((_, ox, oy, tx, ty)) = self.move_touch {
            let dx = (tx - ox) / 56.0;
            let dy = (ty - oy) / 56.0;
            let (cx, cy) = clamp_mag(dx, dy, 1.0);
            mx += cx;
            my += cy;
        }
        let (mx, my) = clamp_mag(mx, my, 1.0);
        let mag = (mx * mx + my * my).sqrt();
        self.player.moving = mag > 0.12;

        // dodge roll
        if self.want_dodge {
            self.want_dodge = false;
            if self.player.stamina > 14.0 && self.player.dodge_t <= 0.0 {
                let (dx, dy) = if mag > 0.1 {
                    (mx / mag, my / mag)
                } else {
                    (self.player.angle.cos(), self.player.angle.sin())
                };
                self.player.dodge_t = 0.30;
                self.player.dodge_dx = dx;
                self.player.dodge_dy = dy;
                self.player.stamina -= 15.0;
                self.play(SND_SWING);
                self.burst_particles(self.player.x, self.player.y, 6, 0xC9D2DC, 80.0, 0.4);
            }
        }
        self.player.dodge_t = (self.player.dodge_t - dt).max(0.0);

        // crouch from toggle (mobile) or C / Control
        self.player.crouch = self.crouch_toggle || is_key_down(KeyCode::C);

        let sprint_key = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
        let mut speed = 188.0 + soft(self.stat(STAT_AGI)) * 2.1 + soft(self.stat(STAT_END)) * 0.7;
        if self.has_perk("runner") {
            speed *= 1.12;
        }
        let sprinting = (sprint_key || mag > 0.94) && !self.player.crouch && self.player.stamina > 2.0 && mag > 0.1;
        if sprinting {
            speed *= 1.42;
            self.player.stamina = (self.player.stamina - 17.0 * dt).max(0.0);
            self.gain_stat_xp(STAT_AGI, dt * 0.10);
            self.gain_stat_xp(STAT_END, dt * 0.06);
            if self.rng.chance(0.3) {
                self.burst_particles(self.player.x, self.player.y, 1, 0xC9B89A, 40.0, 0.4);
            }
        } else {
            let regen = if self.player.moving { 6.0 } else { 13.0 };
            self.player.stamina = (self.player.stamina + regen * dt).min(100.0);
        }
        if self.player.crouch {
            speed *= 0.55;
        }

        if self.player.dodge_t > 0.0 {
            self.player.x += self.player.dodge_dx * 540.0 * dt;
            self.player.y += self.player.dodge_dy * 540.0 * dt;
            self.player.angle = self.player.dodge_dy.atan2(self.player.dodge_dx);
            self.player.walk_phase += dt * 16.0;
        } else {
            self.player.x += mx * speed * dt;
            self.player.y += my * speed * dt;
            if self.player.moving {
                self.player.walk_phase += dt * speed * 0.062;
                if !self.aim_active {
                    self.player.angle = my.atan2(mx);
                }
            }
        }
        // knockback decay
        self.player.x += self.player.vx * dt;
        self.player.y += self.player.vy * dt;
        self.player.vx *= 0.82;
        self.player.vy *= 0.82;
        let mut nx = self.player.x;
        let mut ny = self.player.y;
        collide_circle(&self.world, &mut nx, &mut ny, 14.0);
        self.player.x = nx;
        self.player.y = ny;

        // aim: right stick wins, else mouse (desktop), else facing
        if self.aim_active {
            self.player.aim = self.aim_angle;
            self.player.angle = self.aim_angle;
        } else if self.stick_fire.is_none() {
            let (mxp, myp) = mouse_position();
            let zoom = self.view_zoom();
            let wx = self.cam_x + (mxp - screen_width() * 0.5) / zoom;
            let wy = self.cam_y + (myp - screen_height() * 0.5) / zoom;
            // only aim with mouse if it is being used (moved recently is approximated by any mouse pos)
            if is_mouse_button_down(MouseButton::Left) || is_mouse_button_down(MouseButton::Right) {
                self.player.aim = angle_to(self.player.x, self.player.y, wx, wy);
            }
        }
        if let Some(a) = self.stick_fire.take() {
            self.player_attack(a, true);
        }
        // keyboard attack (Space fires toward aim/mouse)
        if is_key_pressed(KeyCode::Space) {
            let a = self.player.aim;
            self.player_attack(a, false);
        }
        if is_key_pressed(KeyCode::R) {
            self.start_reload();
        }
        if is_key_pressed(KeyCode::Tab) {
            self.cycle_weapon();
        }
        if is_key_pressed(KeyCode::E) {
            self.do_context();
        }
        if is_key_pressed(KeyCode::F) {
            if let Context::Vehicle(i) = self.context {
                self.enter_vehicle(i);
            }
        }
        if is_key_pressed(KeyCode::Q) {
            self.quick_throwable();
        }
        if is_key_pressed(KeyCode::I) {
            self.overlay = Overlay::Bag;
        }
    }

    fn cycle_weapon(&mut self) {
        if self.player.weapons.len() <= 1 {
            return;
        }
        self.player.equipped = (self.player.equipped + 1) % self.player.weapons.len();
        self.player_attack_t_reset();
        self.toast(&format!("Equipped {}", self.equipped_def().name));
        self.play(SND_CLICK);
    }

    fn player_attack_t_reset(&mut self) {
        self.player.attack_t = -1.0;
        self.burst_left = 0;
    }

    fn quick_throwable(&mut self) {
        // equip first throwable/explosive owned and throw it
        for (i, w) in self.player.weapons.iter().enumerate() {
            let d = &WEAPONS[w.def];
            if (d.kind == WeaponKind::Throwable || d.kind == WeaponKind::Explosive) && w.count > 0 {
                self.player.equipped = i;
                let a = self.player.aim;
                self.aim_mag = 0.85;
                self.player_attack(a, false);
                return;
            }
        }
        self.toast("No throwables carried!");
    }

    fn update_driving(&mut self, dt: f32) {
        let vi = self.player.in_vehicle.unwrap();
        if vi >= self.vehicles.len() {
            self.player.in_vehicle = None;
            return;
        }
        let (sw, sh) = (screen_width(), screen_height());
        // repair action in progress freezes the car
        if self.player.action_kind == 4 {
            self.player.action_t -= dt;
            self.step_vehicle(vi, 0.0, 0.0, true, dt);
            if self.player.action_t <= 0.0 {
                self.complete_action();
            }
            self.sync_player_to_vehicle(vi);
            return;
        }
        if self.vehicles[vi].wrecked {
            self.toast("Car wrecked!");
            self.exit_vehicle();
            return;
        }
        let mut throttle = 0.0f32;
        let mut steer = 0.0f32;
        let mut handbrake = false;
        if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) { throttle = 1.0; }
        if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) { throttle = -1.0; }
        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) { steer -= 1.0; }
        if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) { steer += 1.0; }
        if is_key_down(KeyCode::Space) { handbrake = true; }
        let gz = gas_zone(sw, sh);
        let bz = brake_zone(sw, sh);
        let dz = drift_zone(sw, sh);
        for (tx, ty) in &self.held_pts {
            if in_zone(*tx, *ty, gz) { throttle = 1.0; }
            if in_zone(*tx, *ty, bz) { throttle = -1.0; }
            if in_zone(*tx, *ty, dz) { handbrake = true; }
        }
        if let Some((_, ox, _, tx, _)) = self.move_touch {
            steer = ((tx - ox) / 48.0).clamp(-1.0, 1.0);
        }
        // exit / repair via keys
        if is_key_pressed(KeyCode::F) || is_key_pressed(KeyCode::E) {
            self.exit_vehicle();
            return;
        }
        self.step_vehicle(vi, throttle, steer, handbrake, dt);
        // driving skill from speed
        let sp = (self.vehicles[vi].vx.powi(2) + self.vehicles[vi].vy.powi(2)).sqrt();
        if sp > 40.0 {
            self.gain_stat_xp(STAT_DRIVING, dt * 0.22 * (sp / 200.0));
            if self.rng.chance(0.1) {
                self.gain_xp(dt * 0.5);
            }
        }
        self.sync_player_to_vehicle(vi);
        self.player.walk_phase += dt * 2.0;
    }

    fn sync_player_to_vehicle(&mut self, vi: usize) {
        let v = &self.vehicles[vi];
        self.player.x = v.x;
        self.player.y = v.y;
        self.player.angle = v.angle;
        self.player.aim = v.angle;
        self.player.moving = false;
    }

    fn spawn_police_response(&mut self) {
        if self.npcs.iter().filter(|n| n.state != 4).count() >= MAX_NPCS - 2 {
            return;
        }
        let (px, py) = (self.player.x, self.player.y);
        let a = self.rng.range(0.0, std::f32::consts::TAU);
        let (x, y) = self.random_open_point(px + a.cos() * 480.0, py + a.sin() * 480.0, 120.0);
        let n = self.make_npc(ROLE_POLICE, 0, x, y);
        self.npcs.push(n);
        if self.player.wanted >= 3.5 && self.rng.chance(0.6) {
            // police cruiser spawns on a nearby road and rolls in
            let rx = ((px + a.cos() * 620.0) / ROAD_STEP).round() * ROAD_STEP + 20.0;
            let ry = ((py + a.sin() * 620.0) / ROAD_STEP).round() * ROAD_STEP + 20.0;
            let hp = vehicle_max_hp(5);
            self.vehicles.push(Vehicle {
                x: rx.clamp(80.0, WORLD_W - 80.0), y: ry.clamp(80.0, WORLD_H - 80.0),
                angle: angle_to(rx, ry, px, py), vx: 0.0, vy: 0.0, kind: 5,
                color: 0x232E42, hp, max_hp: hp, driver_npc: -2, parked: false,
                throttle: 0.0, steering: 0.0, smoke_t: 0.0, wrecked: false,
            });
            let mut d = self.make_npc(ROLE_POLICE, 0, rx, ry);
            d.state = 7;
            d.driver_of = (self.vehicles.len() - 1) as i32;
            let did = d.id;
            self.npcs.push(d);
            let last = self.vehicles.len() - 1;
            self.vehicles[last].driver_npc = did as i32;
        }
    }

    fn respawn_after_busted(&mut self) {
        self.player.in_vehicle = None;
        self.player.action_kind = 0;
        self.burst_left = 0;
        if self.player.death_busted {
            // police station: fine + morning
            let fine = 40 + (self.player.wanted * 90.0) as i32;
            self.player.cash = (self.player.cash - fine).max(0);
            self.toast(&format!("Released after paying ${} fine", fine));
            self.rep_change(REP_POLICE, -4.0);
            self.player.x = 1860.0;
            self.player.y = 1240.0;
            self.time_min = 8.0 * 60.0;
        } else {
            let bill = 60 + (self.run_time as i32 % 50);
            self.player.cash = (self.player.cash - bill).max(0);
            self.toast(&format!("Hospital bill ${}... ouch.", bill));
            self.player.x = 1640.0;
            self.player.y = 880.0;
            self.time_min = (self.time_min + 180.0) % 1440.0;
        }
        self.player.wanted = 0.0;
        self.crime_recent_t = 0.0;
        self.police_spawn_t = 0.0;
        self.player.hp = self.player.max_hp;
        self.player.stamina = 100.0;
        self.player.dirty = 0.25;
        self.player.death_busted = false;
        self.overlay = Overlay::None;
        self.cam_x = self.player.x;
        self.cam_y = self.player.y;
    }

    fn update_ambient(&mut self, dt: f32) {
        // prop cooldowns (trash bins etc.)
        for p in self.world.props.iter_mut() {
            if p.cooldown > 0.0 {
                p.cooldown -= dt;
            }
        }
        for b in self.world.buildings.iter_mut() {
            if b.rob_cooldown > 0.0 {
                b.rob_cooldown -= dt;
            }
        }
        // ambient population maintenance around the player
        self.ambient_t -= dt;
        if self.ambient_t <= 0.0 {
            self.ambient_t = 3.0;
            let alive = self.npcs.iter().filter(|n| n.state != 4 && n.driver_of < 0).count();
            if alive < MAX_NPCS - 14 {
                let a = self.rng.range(0.0, std::f32::consts::TAU);
                let cx = self.player.x + a.cos() * self.rng.range(650.0, 920.0);
                let cy = self.player.y + a.sin() * self.rng.range(650.0, 920.0);
                let d = district_at(cx.clamp(0.0, WORLD_W), cy.clamp(0.0, WORLD_H));
                let night = self.night_now();
                let (role, faction): (u8, u8) = match d {
                    District::Slums => {
                        if self.rng.chance(0.35) { (ROLE_GANGSTER, 1) } else { (ROLE_CIVILIAN, 0) }
                    }
                    District::Downtown => {
                        if self.rng.chance(0.2) { (ROLE_GANGSTER, 2) }
                        else if self.rng.chance(0.15) { (ROLE_POLICE, 0) }
                        else if night { (ROLE_CIVILIAN, 0) }
                        else { (ROLE_RICH, 0) }
                    }
                    District::Industrial | District::Port => {
                        if self.rng.chance(0.6) { (ROLE_WORKER, 0) } else { (ROLE_CIVILIAN, 0) }
                    }
                    District::Luxury => (ROLE_RICH, 0),
                    District::Military => (ROLE_POLICE, 0),
                    _ => (ROLE_CIVILIAN, 0),
                };
                let (x, y) = self.random_open_point(cx, cy, 140.0);
                let n = self.make_npc(role, faction, x, y);
                self.npcs.push(n);
            }
        }
        // day/night + weather
        self.time_min = (self.time_min + dt * 0.85) % 1440.0;
        self.weather_t -= dt;
        if self.weather_t <= 0.0 {
            let r = self.rng.range(0.0, 1.0);
            self.weather = if r < 0.55 { 0 } else if r < 0.9 { 1 } else { 2 };
            self.weather_t = self.rng.range(70.0, 200.0);
            match self.weather {
                1 => self.toast("Rain rolling in..."),
                2 => self.toast("Storm overhead!"),
                _ => {}
            }
        }
    }
}

// ------------------------------------------------------------------ saves
impl Game {
    fn serialize_save(&self) -> String {
        let p = &self.player;
        let mut s = String::new();
        s.push_str("chaos_save=1\n");
        s.push_str(&format!("seed={}\n", self.world.seed));
        s.push_str(&format!("name={}\n", p.name));
        s.push_str(&format!("x={:.1}\ny={:.1}\nhp={:.1}\ncash={}\nlevel={}\nxp={:.1}\nperk_points={}\nwanted={:.2}\ntime_min={:.1}\ndirty={:.2}\n",
            p.x, p.y, p.hp, p.cash, p.level, p.xp, p.perk_points, p.wanted, self.time_min, p.dirty));
        let joinf = |v: &[f32]| v.iter().map(|n| format!("{:.2}", n)).collect::<Vec<_>>().join(",");
        s.push_str(&format!("stats={}\n", joinf(&p.stats)));
        s.push_str(&format!("stat_prog={}\n", joinf(&p.stat_prog)));
        s.push_str(&format!("perks={}\n", p.perks.join(",")));
        let mut w = String::new();
        for x in &p.weapons {
            w.push_str(&format!("{}:{:.2}:{}:{}:{};", x.def, x.durability, x.mag, x.count, x.mods));
        }
        s.push_str(&format!("weapons={}\n", w));
        let mut it = String::new();
        for (id, q) in &p.items {
            it.push_str(&format!("{}:{};", id, q));
        }
        s.push_str(&format!("items={}\n", it));
        let nums: Vec<String> = p.appearance.to_nums().iter().map(|n| n.to_string()).collect();
        s.push_str(&format!("appearance={}\n", nums.join(",")));
        s.push_str(&format!("reputation={}\n", joinf(&p.reputation)));
        match &p.quest {
            Some(q) => s.push_str(&format!("quest={}:{}:{}:{}:{}:{}\n", q.kind, q.x as i32, q.y as i32, q.reward, q.stage, q.car_kind)),
            None => s.push_str("quest=none\n"),
        }
        s.push_str(&format!("set={:.2}:{:.2}:{}:{}:{}\n",
            self.settings.music, self.settings.sfx, self.settings.shake as i32,
            self.settings.dmg_numbers as i32, self.settings.quality));
        s
    }

    fn parse_save(&mut self, data: &str) -> bool {
        if !data.contains("chaos_save=1") {
            return false;
        }
        let pf = |s: &str| s.trim().parse::<f32>().unwrap_or(0.0);
        let pi = |s: &str| s.trim().parse::<i32>().unwrap_or(0);
        let mut new_seed: Option<u64> = None;
        for line in data.lines() {
            let mut parts = line.splitn(2, '=');
            let key = match parts.next() { Some(v) => v, None => continue };
            let val = match parts.next() { Some(v) => v, None => continue };
            match key {
                "seed" => new_seed = val.trim().parse::<u64>().ok(),
                "name" => self.player.name = val.trim().to_string(),
                "x" => self.player.x = pf(val),
                "y" => self.player.y = pf(val),
                "hp" => self.player.hp = pf(val),
                "cash" => self.player.cash = pi(val),
                "level" => self.player.level = pi(val).max(1),
                "xp" => self.player.xp = pf(val),
                "perk_points" => self.player.perk_points = pi(val),
                "wanted" => self.player.wanted = pf(val),
                "time_min" => self.time_min = pf(val),
                "dirty" => self.player.dirty = pf(val),
                "stats" => {
                    let v: Vec<f32> = val.split(',').map(|x| pf(x)).collect();
                    if v.len() == 9 { self.player.stats.copy_from_slice(&v); }
                }
                "stat_prog" => {
                    let v: Vec<f32> = val.split(',').map(|x| pf(x)).collect();
                    if v.len() == 9 { self.player.stat_prog.copy_from_slice(&v); }
                }
                "perks" => {
                    self.player.perks = if val.is_empty() { Vec::new() } else { val.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect() };
                }
                "weapons" => {
                    self.player.weapons.clear();
                    for tok in val.split(';') {
                        if tok.is_empty() { continue; }
                        let f: Vec<&str> = tok.split(':').collect();
                        if f.len() >= 5 {
                            let def = pi(f[0]).clamp(0, WEAPONS.len() as i32 - 1) as usize;
                            self.player.weapons.push(WeaponInst {
                                def,
                                durability: pf(f[1]).clamp(0.05, 1.0),
                                mag: pi(f[2]),
                                count: pi(f[3]),
                                mods: pi(f[4]) as u32,
                            });
                        }
                    }
                    if self.player.weapons.is_empty() {
                        self.player.weapons.push(WeaponInst::new(weapon_by_name("Fists")));
                    }
                    self.player.equipped = 0;
                }
                "items" => {
                    self.player.items.clear();
                    for tok in val.split(';') {
                        if tok.is_empty() { continue; }
                        let mut f = tok.splitn(2, ':');
                        if let (Some(id), Some(q)) = (f.next(), f.next()) {
                            self.player.items.push((id.to_string(), pi(q)));
                        }
                    }
                }
                "appearance" => {
                    let v: Vec<i32> = val.split(',').map(|x| pi(x)).collect();
                    self.player.appearance = Appearance::from_nums(&v);
                }
                "reputation" => {
                    let v: Vec<f32> = val.split(',').map(|x| pf(x)).collect();
                    if v.len() == 5 { self.player.reputation.copy_from_slice(&v); }
                }
                "quest" => {
                    if val.trim() != "none" {
                        let f: Vec<&str> = val.split(':').collect();
                        if f.len() >= 5 {
                            self.player.quest = Some(Quest {
                                kind: pi(f[0]) as u8,
                                x: pf(f[1]), y: pf(f[2]),
                                reward: pi(f[3]), stage: pi(f[4]),
                                car_kind: 2,
                                giver: "saved".to_string(),
                            });
                        }
                    } else {
                        self.player.quest = None;
                    }
                }
                "set" => {
                    let f: Vec<&str> = val.split(':').collect();
                    if f.len() >= 5 {
                        self.settings.music = pf(f[0]);
                        self.settings.sfx = pf(f[1]);
                        self.settings.shake = pi(f[2]) != 0;
                        self.settings.dmg_numbers = pi(f[3]) != 0;
                        self.settings.quality = pi(f[4]).clamp(0, 2) as u8;
                    }
                }
                _ => {}
            }
        }
        if let Some(seed) = new_seed {
            if seed != self.world.seed && seed != 0 {
                self.world = World::generate(seed);
                self.vehicles.clear();
                self.spawn_initial_vehicles();
                self.npcs.clear();
                self.next_npc_id = 1;
                self.spawn_initial_npcs();
                self.projectiles.clear();
                self.fires.clear();
                self.loot.clear();
            }
        }
        self.player.in_vehicle = None;
        self.player.action_kind = 0;
        self.player.reload_t = 0.0;
        self.player.attack_cd = 0.0;
        self.player.vx = 0.0;
        self.player.vy = 0.0;
        self.player.max_hp = self.derived_max_hp();
        self.player.hp = self.player.hp.clamp(10.0, self.player.max_hp);
        self.has_run = true;
        self.cam_x = self.player.x;
        self.cam_y = self.player.y;
        true
    }

    fn request_save(&mut self, slot: i32) {
        let data = self.serialize_save();
        self.save_data[slot.clamp(0, 3) as usize] = Some(data.clone());
        self.pending_save = Some((slot, data));
    }

    fn start_new_game(&mut self, seed: u64) {
        let app = self.player.appearance.clone();
        let name = self.player.name.clone();
        // fresh city layout each run for replayability
        self.world = World::generate(seed);
        self.vehicles.clear();
        self.spawn_initial_vehicles();
        self.npcs.clear();
        self.next_npc_id = 1;
        self.spawn_initial_npcs();
        self.player = fresh_player(app, name);
        self.projectiles.clear();
        self.particles.clear();
        self.fires.clear();
        self.loot.clear();
        self.dmg_numbers.clear();
        self.event = None;
        self.event_cd = self.rng.range(28.0, 45.0);
        self.time_min = 10.0 * 60.0;
        self.weather = 0;
        self.pity = 0.0;
        self.has_run = true;
        self.run_time = 0.0;
        self.cam_x = self.player.x;
        self.cam_y = self.player.y;
        self.screen = Screen::Playing;
        self.overlay = Overlay::None;
        self.toast("Welcome to Chaos District!");
        self.toast("Left stick: move. Right stick: drag to aim, RELEASE to fire!");
        self.request_save(0);
    }

    fn start_play(&mut self) {
        if let Some(data) = self.save_data[0].clone() {
            if self.parse_save(&data) {
                self.screen = Screen::Playing;
                self.overlay = Overlay::None;
                self.toast("Welcome back to Chaos District!");
                return;
            }
        }
        if self.has_run {
            self.screen = Screen::Playing;
            self.overlay = Overlay::None;
            return;
        }
        self.screen = Screen::Creator;
    }
}

// ------------------------------------------------------------------ input polling
impl Game {
    fn poll_input(&mut self) {
        self.pressed_pts.clear();
        self.held_pts.clear();
        let mut infos: Vec<(u64, f32, f32, u8)> = Vec::new();
        for t in touches() {
            let code = match t.phase {
                TouchPhase::Started => 0,
                TouchPhase::Moved => 1,
                TouchPhase::Stationary => 1,
                TouchPhase::Ended => 2,
                TouchPhase::Cancelled => 3,
            };
            infos.push((t.id as u64, t.position.x, t.position.y, code));
        }
        for (id, x, y, phase) in &infos {
            match *phase {
                0 => {
                    self.pressed_pts.push((*x, *y));
                    // assign sticks (gameplay only)
                    if self.screen == Screen::Playing && self.overlay == Overlay::None {
                        let w = screen_width();
                        if *x < w * 0.45 && self.move_touch.is_none() {
                            self.move_touch = Some((*id, *x, *y, *x, *y));
                        } else if *x >= w * 0.45 && self.aim_touch.is_none() && self.player.in_vehicle.is_none() {
                            self.aim_touch = Some((*id, *x, *y, *x, *y));
                        }
                    }
                }
                1 => {
                    if let Some(st) = &mut self.move_touch {
                        if st.0 == *id { st.3 = *x; st.4 = *y; }
                    }
                    if let Some(st) = &mut self.aim_touch {
                        if st.0 == *id { st.3 = *x; st.4 = *y; }
                    }
                }
                2 | 3 => {
                    if let Some((mid, ox, oy, tx, ty)) = self.move_touch {
                        if mid == *id {
                            let _ = (ox, oy, tx, ty);
                            self.move_touch = None;
                        }
                    }
                    if let Some((aid, ox, oy, tx, ty)) = self.aim_touch {
                        if aid == *id {
                            let dx = tx - ox;
                            let dy = ty - oy;
                            let mag = (dx * dx + dy * dy).sqrt();
                            if mag > 26.0 {
                                self.stick_fire = Some(dy.atan2(dx));
                            }
                            self.aim_touch = None;
                        }
                    }
                }
                _ => {}
            }
            if *phase == 0 || *phase == 1 {
                self.held_pts.push((*x, *y));
            }
        }
        if is_mouse_button_pressed(MouseButton::Left) {
            let (x, y) = mouse_position();
            self.pressed_pts.push((x, y));
        }
        if is_mouse_button_down(MouseButton::Left) {
            let (x, y) = mouse_position();
            self.held_pts.push((x, y));
        }
        // aim stick state
        if let Some((_, ox, oy, tx, ty)) = self.aim_touch {
            let dx = tx - ox;
            let dy = ty - oy;
            let mag = (dx * dx + dy * dy).sqrt();
            self.aim_active = mag > 14.0;
            if mag > 0.01 {
                self.aim_angle = dy.atan2(dx);
            }
            self.aim_mag = (mag / 72.0).clamp(0.0, 1.0);
        } else {
            self.aim_active = false;
            self.aim_mag = 0.0;
        }
        if is_key_pressed(KeyCode::LeftShift) || is_key_pressed(KeyCode::RightShift) {
            self.want_dodge = true;
        }
    }

    fn point_in(&self, x: f32, y: f32, r: (f32, f32, f32, f32)) -> bool {
        x >= r.0 && x <= r.0 + r.2 && y >= r.1 && y <= r.1 + r.3
    }

    fn clicked(&self, r: (f32, f32, f32, f32)) -> bool {
        self.pressed_pts.iter().any(|(x, y)| self.point_in(*x, *y, r))
    }

    fn held_in(&self, r: (f32, f32, f32, f32)) -> bool {
        self.held_pts.iter().any(|(x, y)| self.point_in(*x, *y, r))
    }

    fn update(&mut self, dt: f32) {
        match self.screen {
            Screen::Title | Screen::Creator | Screen::Settings | Screen::Credits => {
                self.title_t += dt;
                if is_key_pressed(KeyCode::Escape) && self.screen != Screen::Title {
                    self.screen = if self.settings_from_pause { Screen::Playing } else { Screen::Title };
                    if self.settings_from_pause {
                        self.overlay = Overlay::Pause;
                    }
                }
            }
            Screen::Playing => {
                if self.hitstop_t > 0.0 {
                    self.hitstop_t -= dt;
                    return;
                }
                // pause / overlay keys
                if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::P) {
                    match self.overlay {
                        Overlay::None => self.overlay = Overlay::Pause,
                        Overlay::Pause => self.overlay = Overlay::None,
                        Overlay::Bag | Overlay::Shop | Overlay::Dialog | Overlay::Perks => self.overlay = Overlay::None,
                        Overlay::Busted => {}
                    }
                }
                if self.overlay == Overlay::Busted {
                    self.update_particles(dt * 0.6);
                    self.update_fires(dt * 0.6);
                    return;
                }
                if self.overlay != Overlay::None {
                    self.update_particles(dt * 0.25);
                    return;
                }
                self.run_time += dt;
                self.update_player(dt);
                if self.overlay == Overlay::Busted {
                    return;
                }
                self.update_npcs(dt);
                self.update_traffic(dt);
                self.update_projectiles(dt);
                self.process_explosions();
                self.update_fires(dt);
                self.update_particles(dt);
                self.update_loot(dt);
                self.update_loot_pickup();
                self.update_context();
                self.update_event(dt);
                self.update_quest();
                self.update_ambient(dt);
                self.process_explosions();
                // camera follow with aim lead
                let mut tx = self.player.x;
                let mut ty = self.player.y;
                if self.aim_active {
                    tx += self.aim_angle.cos() * 56.0;
                    ty += self.aim_angle.sin() * 56.0;
                }
                let lerp = (dt * 7.0).min(1.0);
                self.cam_x += (tx - self.cam_x) * lerp;
                self.cam_y += (ty - self.cam_y) * lerp;
                if self.shake_t > 0.0 {
                    self.shake_t -= dt;
                    self.shake_ox = self.rng.range(-self.shake_mag, self.shake_mag);
                    self.shake_oy = self.rng.range(-self.shake_mag, self.shake_mag);
                    if self.shake_t <= 0.0 {
                        self.shake_mag = 0.0;
                        self.shake_ox = 0.0;
                        self.shake_oy = 0.0;
                    }
                }
                // autosave
                if self.has_run {
                    self.autosave_t -= dt;
                    if self.autosave_t <= 0.0 {
                        self.autosave_t = 30.0;
                        self.request_save(0);
                    }
                }
            }
        }
        // shared timers
        self.banner_t -= dt;
        let mut i = 0;
        while i < self.toasts.len() {
            self.toasts[i].1 -= dt;
            if self.toasts[i].1 <= 0.0 {
                self.toasts.remove(i);
            } else {
                i += 1;
            }
        }
        // music scheduler (clip is ~16s)
        self.music_t -= dt;
        if self.music_t <= 0.0 {
            self.music_t = 15.5;
            if self.settings.music > 0.02 {
                if let Some(Some(s)) = self.snd.get(SND_MUSIC) {
                    set_sound_volume(s, self.settings.music * 0.9);
                    play_sound_once(s);
                }
            }
        }
    }
}

// ------------------------------------------------------------------ draw helpers
fn tw_est(text: &str, size: f32) -> f32 {
    text.chars().count() as f32 * size * 0.60
}

fn txt(text: &str, x: f32, y: f32, size: f32, c: Color) {
    draw_text(text, x, y, size, c);
}

fn txt_c(text: &str, cx: f32, y: f32, size: f32, c: Color) {
    draw_text(text, cx - tw_est(text, size) * 0.5, y, size, c);
}

fn txt_r(text: &str, x_right: f32, y: f32, size: f32, c: Color) {
    draw_text(text, x_right - tw_est(text, size), y, size, c);
}

fn panel_rect(x: f32, y: f32, w: f32, h: f32, fill: Color, border: Color) {
    draw_rectangle(x, y, w, h, fill);
    draw_rectangle_lines(x, y, w, h, 2.0, border);
    draw_rectangle(x + 3.0, y + 3.0, w - 6.0, 2.0, Color::new(1.0, 1.0, 1.0, 0.10));
}

fn bracket(x: f32, y: f32, w: f32, h: f32, len: f32, c: Color) {
    let t = 3.0;
    draw_line(x, y, x + len, y, t, c);
    draw_line(x, y, x, y + len, t, c);
    draw_line(x + w, y, x + w - len, y, t, c);
    draw_line(x + w, y, x + w, y + len, t, c);
    draw_line(x, y + h, x + len, y + h, t, c);
    draw_line(x, y + h, x, y + h - len, t, c);
    draw_line(x + w, y + h, x + w - len, y + h, t, c);
    draw_line(x + w, y + h, x + w, y + h - len, t, c);
}

fn dashed_line(x1: f32, y1: f32, x2: f32, y2: f32, c: Color) {
    let dx = x2 - x1;
    let dy = y2 - y1;
    let len = (dx * dx + dy * dy).sqrt();
    if len < 1.0 {
        return;
    }
    let steps = (len / 14.0) as i32;
    for i in 0..steps {
        if i % 2 == 1 {
            continue;
        }
        let t0 = i as f32 / steps as f32;
        let t1 = ((i + 1) as f32 / steps as f32).min(1.0);
        draw_line(x1 + dx * t0, y1 + dy * t0, x1 + dx * t1, y1 + dy * t1, 1.6, c);
    }
}

fn draw_blueprint_bg(us: f32) {
    let (w, h) = (screen_width(), screen_height());
    for i in 0..16 {
        let f = i as f32 / 15.0;
        let c = Color::new(0.05 + f * 0.03, 0.11 + f * 0.04, 0.18 + f * 0.05, 1.0);
        draw_rectangle(0.0, h * f, w, h / 15.0 + 1.0, c);
    }
    let grid_c = Color::new(0.45, 0.70, 0.90, 0.10);
    let step = 30.0 * us;
    let mut x = 0.0;
    while x <= w {
        draw_line(x, 0.0, x, h, 1.0, grid_c);
        x += step;
    }
    let mut y = 0.0;
    while y <= h {
        draw_line(0.0, y, w, y, 1.0, grid_c);
        y += step;
    }
    // dashed safe-margin frame
    let m = 14.0 * us + 6.0;
    let bc = Color::new(0.45, 0.70, 0.90, 0.45);
    dashed_line(m, m, w - m, m, bc);
    dashed_line(m, h - m, w - m, h - m, bc);
    dashed_line(m, m, m, h - m, bc);
    dashed_line(w - m, m, w - m, h - m, bc);
}

impl Game {
    fn ui(&self) -> bool {
        self.clicked((0.0, 0.0, 0.0, 0.0))
    }

    /// Immediate-mode button. Returns true on the tap/click frame.
    fn btn(&self, x: f32, y: f32, w: f32, h: f32, label: &str, active: bool, accent: bool) -> bool {
        let r = (x, y, w, h);
        let clicked = self.clicked(r);
        let border = if active || accent { col(0xF2B544) } else { col(0x8FB8D8) };
        draw_rectangle(x, y + 3.0, w, h, Color::new(0.0, 0.0, 0.0, 0.35));
        draw_rectangle(x, y, w, h, if active { col(0x2E6E8E) } else { col(0x33526E) });
        draw_rectangle(x, y, w, h * 0.42, Color::new(1.0, 1.0, 1.0, 0.10));
        draw_rectangle_lines(x, y, w, h, 2.0, border);
        // gold corner studs
        for (cx, cy) in [(x + 3.0, y + 3.0), (x + w - 6.0, y + 3.0), (x + 3.0, y + h - 6.0), (x + w - 6.0, y + h - 6.0)] {
            draw_rectangle(cx, cy, 4.0, 4.0, col(0xE8C84A));
        }
        let fs = (h * 0.42).clamp(11.0, 30.0);
        txt_c(label, x + w * 0.5, y + h * 0.5 + fs * 0.36, fs, if active { WHITE } else { col(0xE8F2FA) });
        if clicked {
            self.play(SND_CLICK);
        }
        clicked
    }

    fn round_btn(&self, cx: f32, cy: f32, r: f32, tex_idx: usize, fallback_label: &str) -> bool {
        let rect = (cx - r, cy - r, r * 2.0, r * 2.0);
        let clicked = self.clicked(rect);
        let held = self.held_in(rect);
        let a = if held { 0.88 } else { 0.62 };
        draw_circle(cx, cy, r, Color::new(0.16, 0.24, 0.34, a));
        draw_circle_lines(cx, cy, r, 2.5, if held { col(0xF2B544) } else { Color::new(0.62, 0.78, 0.92, 0.9) });
        draw_circle_lines(cx, cy, r * 0.72, 1.5, Color::new(0.62, 0.78, 0.92, 0.35));
        let mut drew = false;
        if let Some(Some(t)) = self.tex.get(tex_idx) {
            draw_texture_ex(t, cx - r * 0.78, cy - r * 0.78, WHITE, DrawTextureParams {
                dest_size: Some(vec2(r * 1.56, r * 1.56)),
                ..Default::default()
            });
            drew = true;
        }
        if !drew {
            txt_c(fallback_label, cx, cy + r * 0.3, r * 0.42, WHITE);
        }
        clicked
    }
}

// ------------------------------------------------------------------ title screen
impl Game {
    fn draw_title(&mut self) {
        let (w, h) = (screen_width(), screen_height());
        let us = (w / 1280.0).min(h / 720.0).clamp(0.55, 1.6).max(0.55);
        draw_blueprint_bg(us);
        let ink = col(0xCFE6F5);
        let gold = col(0xE8C84A);

        // ---- emblem
        let ew = (w * 0.60).clamp(320.0, 780.0);
        let eh = 92.0 * us.max(0.8);
        let ex = w * 0.5 - ew * 0.5;
        let ey = h * 0.055;
        // wings
        for side in [-1.0f32, 1.0] {
            for k in 0..3 {
                let wy = ey + eh * (0.22 + k as f32 * 0.22);
                let wl = ew * (0.22 - k as f32 * 0.045);
                let x1 = w * 0.5 + side * (ew * 0.5 - 4.0);
                let x2 = x1 + side * wl;
                draw_triangle(vec2(x1, wy), vec2(x2, wy + 7.0 * us), vec2(x1, wy + 16.0 * us), col_a(0xCFE0EE, 0.95 - k as f32 * 0.18));
            }
        }
        draw_rectangle(ex - 5.0, ey - 5.0, ew + 10.0, eh + 10.0, gold);
        draw_rectangle(ex, ey, ew, eh, col(0x2A4A66));
        draw_rectangle(ex + 3.0, ey + 3.0, ew - 6.0, eh * 0.4, Color::new(1.0, 1.0, 1.0, 0.12));
        draw_rectangle_lines(ex + 6.0, ey + 6.0, ew - 12.0, eh - 12.0, 2.0, col(0x9FC4DE));
        let fs = (eh * 0.52).clamp(24.0, 60.0);
        txt_c("CHAOS DISTRICT", w * 0.5, ey + eh * 0.66, fs, WHITE);
        // version tag
        let vw = 150.0 * us.max(0.8);
        panel_rect(w * 0.5 - vw * 0.5, ey + eh + 2.0, vw, 26.0 * us.max(0.7), col(0x1E3448), col(0x8FB8D8));
        txt_c("VERSION v0.1", w * 0.5, ey + eh + 20.0 * us.max(0.7), 15.0 * us.max(0.7), ink);
        // side dimension arrows
        dashed_line(ex - ew * 0.28, ey + eh * 0.4, ex - 12.0, ey + eh * 0.4, col_a(0x8FB8D8, 0.7));
        dashed_line(ex + ew + 12.0, ey + eh * 0.4, ex + ew + ew * 0.28, ey + eh * 0.4, col_a(0x8FB8D8, 0.7));

        // ---- left vertical menu
        let menu_x = w * 0.175;
        let menu_w = (w * 0.255).clamp(200.0, 360.0);
        let menu_y = h * 0.345;
        let bh = 52.0 * us.max(0.8);
        let labels = ["PLAY", "CHARACTER CREATOR", "SETTINGS", "CREDITS", "QUIT"];
        let mut chosen: Option<usize> = None;
        for (i, lab) in labels.iter().enumerate() {
            let y = menu_y + i as f32 * (bh + 15.0 * us.max(0.8));
            if self.btn(menu_x, y, menu_w, bh, lab, i == 0, i == 0) {
                chosen = Some(i);
            }
            // icon glyph at left
            let ix = menu_x + bh * 0.32;
            let iy = y + bh * 0.5;
            match i {
                0 => draw_triangle(vec2(ix - 6.0 * us, iy - 8.0 * us), vec2(ix - 6.0 * us, iy + 8.0 * us), vec2(ix + 8.0 * us, iy), WHITE),
                1 => {
                    draw_circle(ix, iy, 7.0 * us, col(0xF2B544));
                    draw_circle(ix - 2.0 * us, iy - 2.0 * us, 2.2 * us, col(0xB03A2C));
                    draw_circle(ix + 3.0 * us, iy + 1.0 * us, 2.2 * us, col(0x3C6EA8));
                }
                2 => {
                    draw_circle(ix, iy, 7.5 * us, col(0x39434F));
                    for k in 0..6 {
                        let a = k as f32 * std::f32::consts::TAU / 6.0;
                        draw_line(ix, iy, ix + a.cos() * 11.0 * us, iy + a.sin() * 11.0 * us, 3.5 * us, col(0x39434F));
                    }
                    draw_circle(ix, iy, 3.2 * us, col(0xCFE0EE));
                }
                3 => {
                    draw_rectangle(ix - 7.0 * us, iy - 9.0 * us, 13.0 * us, 18.0 * us, col(0xE8D9A8));
                    for k in 0..3 {
                        draw_line(ix - 4.0 * us, iy - 4.0 * us + k as f32 * 5.0 * us, ix + 3.0 * us, iy - 4.0 * us + k as f32 * 5.0 * us, 1.6 * us, col(0x6E5A34));
                    }
                }
                _ => {
                    draw_rectangle(ix - 8.0 * us, iy - 9.0 * us, 3.0 * us, 18.0 * us, col(0xCFE0EE));
                    draw_line(ix - 2.0 * us, iy, ix + 9.0 * us, iy, 3.0 * us, col(0xCFE0EE));
                    draw_triangle(vec2(ix + 4.0 * us, iy - 5.0 * us), vec2(ix + 4.0 * us, iy + 5.0 * us), vec2(ix + 10.0 * us, iy), col(0xCFE0EE));
                }
            }
        }
        // annotation
        panel_rect(w * 0.035, menu_y + bh * 1.6, w * 0.115, 58.0 * us.max(0.7), col_a(0x1E3448, 0.92), col(0x8FB8D8));
        txt_c("VERTICAL MENU", w * 0.035 + w * 0.0575, menu_y + bh * 1.6 + 22.0 * us.max(0.7), 12.0, ink);
        txt_c("BUTTONS", w * 0.035 + w * 0.0575, menu_y + bh * 1.6 + 40.0 * us.max(0.7), 12.0, ink);
        txt_c("(TOUCH)", w * 0.035 + w * 0.0575, menu_y + bh * 1.6 + 56.0 * us.max(0.7), 10.0, col(0x8FB8D8));

        // ---- character preview box (street scene)
        let bx = w * 0.52;
        let by = h * 0.345;
        let bw = (w * 0.41).min(620.0);
        let bh2 = h * 0.40;
        // scene
        draw_rectangle(bx, by, bw, bh2, col(0x1A2E4A));
        draw_rectangle(bx, by, bw, bh2 * 0.5, col(0x2A3F63));
        // buildings silhouettes
        let bld_cols = [0x2E4A6B, 0x24344E, 0x3A2E4E, 0x2A3F56];
        let mut bxcur = bx;
        let mut bi2 = 0;
        while bxcur < bx + bw - 10.0 {
            let bwid = bw * (0.16 + ((bi2 * 37) % 10) as f32 * 0.012);
            let bhei = bh2 * (0.42 + ((bi2 * 53) % 10) as f32 * 0.02);
            draw_rectangle(bxcur, by + bh2 * 0.52 - bhei, bwid, bhei, col(bld_cols[bi2 % 4]));
            // lit windows + neon sign
            for wyi in 0..3 {
                for wxi in 0..2 {
                    if (bi2 * 7 + wyi * 3 + wxi) % 3 != 0 {
                        draw_rectangle(bxcur + 6.0 + wxi as f32 * (bwid * 0.4), by + bh2 * 0.52 - bhei + 8.0 + wyi as f32 * 16.0 * us.max(0.7), 7.0 * us, 9.0 * us, col_a(0xF2C84A, 0.85));
                    }
                }
            }
            let sign_c = [0xE86FA0, 0x5FA8E8, 0xF2B544, 0x6FC96F][bi2 % 4];
            draw_rectangle(bxcur + 5.0, by + bh2 * 0.52 - bhei + 4.0, bwid * 0.45, 12.0 * us.max(0.7), col_a(sign_c, 0.9));
            bxcur += bwid + 4.0;
            bi2 += 1;
        }
        // road trapezoid + crosswalk
        let ry0 = by + bh2 * 0.52;
        draw_triangle(vec2(bx + bw * 0.30, ry0), vec2(bx + bw * 0.70, ry0), vec2(bx + bw * 0.98, by + bh2), col(0x39434F));
        draw_triangle(vec2(bx + bw * 0.30, ry0), vec2(bx + bw * 0.98, by + bh2), vec2(bx + bw * 0.02, by + bh2), col(0x39434F));
        draw_triangle(vec2(bx + bw * 0.70, ry0), vec2(bx + bw * 0.98, by + bh2), vec2(bx + bw * 0.52, by + bh2), col(0x39434F));
        for k in 0..4 {
            let fy = ry0 + (bh2 * 0.48) * (k as f32 / 4.0);
            let fx0 = bx + bw * (0.30 + 0.40 * (k as f32 / 4.0));
            let fx1 = bx + bw * (0.70 - 0.18 * (k as f32 / 4.0));
            draw_rectangle(fx0, fy, (fx1 - fx0) * 0.18, 5.0 * us.max(0.7), col_a(0xE8ECF0, 0.8));
            draw_rectangle(fx0 + (fx1 - fx0) * 0.4, fy, (fx1 - fx0) * 0.18, 5.0 * us.max(0.7), col_a(0xE8ECF0, 0.8));
            draw_rectangle(fx0 + (fx1 - fx0) * 0.8, fy, (fx1 - fx0) * 0.18, 5.0 * us.max(0.7), col_a(0xE8ECF0, 0.8));
        }
        // character standing in the street
        let char_scale = (bh2 * 0.62 / 54.0).max(0.8);
        let p = DrawParams::default();
        draw_character(bx + bw * 0.62, by + bh2 * 0.88, char_scale, &self.player.appearance.clone(), std::f32::consts::FRAC_PI_3, self.title_t, false, &p);
        // gold corner frame
        draw_rectangle_lines(bx, by, bw, bh2, 3.0, col(0x3C6EA8));
        for (cx, cy, sx, sy) in [(bx, by, 1.0, 1.0), (bx + bw, by, -1.0, 1.0), (bx, by + bh2, 1.0, -1.0), (bx + bw, by + bh2, -1.0, -1.0)] {
            draw_line(cx, cy, cx + sx * 26.0, cy, 5.0, gold);
            draw_line(cx, cy, cx, cy + sy * 26.0, 5.0, gold);
        }
        // annotation with leader arrow
        let ann_y = by - 34.0 * us.max(0.7);
        panel_rect(bx + bw * 0.72, ann_y, bw * 0.30, 44.0 * us.max(0.7), col_a(0x1E3448, 0.95), col(0x8FB8D8));
        txt_c("CHARACTER", bx + bw * 0.87, ann_y + 18.0 * us.max(0.7), 12.0 * us.max(0.7), ink);
        txt_c("PREVIEW BOX", bx + bw * 0.87, ann_y + 34.0 * us.max(0.7), 12.0 * us.max(0.7), ink);
        draw_line(bx + bw * 0.74, ann_y + 30.0, bx + bw * 0.62, by + 8.0, 2.0, col(0x8FB8D8));

        // current character plate under the box
        let pw2 = bw * 0.52;
        panel_rect(bx + bw * 0.5 - pw2 * 0.5, by + bh2 - 22.0, pw2, 44.0, col(0x1E3448), col(0x8FB8D8));
        txt(&format!("CURRENT CHARACTER:  {}", self.player.name), bx + bw * 0.5 - pw2 * 0.5 + 12.0, by + bh2 + 8.0, 15.0 * us.max(0.75), ink);

        // ---- footer plates
        let fy = h * 0.93;
        let save_txt = if self.save_data[0].is_some() { "SAVE: AUTOSAVE READY" } else { "SAVE: NO FILE — NEW GAME" };
        panel_rect(w * 0.03, fy, w * 0.20, 36.0 * us.max(0.7), col_a(0x1E3448, 0.95), col(0x8FB8D8));
        txt_c(save_txt, w * 0.13, fy + 23.0 * us.max(0.7), 12.0 * us.max(0.7), ink);
        panel_rect(w * 0.42, fy, w * 0.16, 36.0 * us.max(0.7), col_a(0x1E3448, 0.95), col(0x8FB8D8));
        txt_c("TOUCH SAFE MARGINS", w * 0.5, fy + 23.0 * us.max(0.7), 12.0 * us.max(0.7), ink);
        panel_rect(w * 0.775, fy, w * 0.195, 36.0 * us.max(0.7), col_a(0x1E3448, 0.95), col(0x8FB8D8));
        txt_c("RUST ENGINE · AUDIO ON", w * 0.8725, fy + 23.0 * us.max(0.7), 12.0 * us.max(0.7), ink);

        // keyboard shortcut
        if is_key_pressed(KeyCode::Enter) {
            chosen = Some(0);
        }
        match chosen {
            Some(0) => self.start_play(),
            Some(1) => {
                self.screen = Screen::Creator;
            }
            Some(2) => {
                self.settings_from_pause = false;
                self.screen = Screen::Settings;
            }
            Some(3) => {
                self.screen = Screen::Credits;
            }
            Some(4) => {
                self.should_quit = true;
            }
            _ => {}
        }
    }
}

// ------------------------------------------------------------------ character creator
const HAIR_COLOR_NAMES: &[&str] = &["Black", "Brown", "Chestnut", "Sandy", "Silver", "Red", "Blue", "Blonde"];
const SKIN_NAMES: &[&str] = &["Porcelain", "Fair", "Tan", "Brown", "Deep", "Rich"];

fn cycle_idx(cur: usize, max: usize, dir: i32) -> usize {
    if max == 0 {
        return 0;
    }
    ((cur as i32 + dir).rem_euclid(max as i32)) as usize
}

fn color_grid_index(c: u32) -> usize {
    COLOR_GRID.iter().position(|x| *x == c).unwrap_or(0)
}

impl Game {
    fn creator_fields(&self, tab: usize) -> Vec<&'static str> {
        match tab {
            0 => vec!["Body Type", "Skin Tone"],
            1 => vec!["Expression", "Beard", "Scar", "Tattoo"],
            2 => vec!["Hair Style", "Hair Color"],
            3 => vec!["Headwear", "Hat Color", "Eyewear"],
            4 => vec!["Garment", "Garment Color"],
            5 => vec!["Arms & Hands"],
            6 => vec!["Pants", "Pants Color", "Footwear"],
            _ => vec!["Gear"],
        }
    }

    fn creator_field_value(&self, tab: usize, fid: usize) -> String {
        let a = &self.player.appearance;
        match (tab, fid) {
            (0, 0) => BODY_TYPES[a.body_type].to_string(),
            (0, 1) => SKIN_NAMES[SKIN_TONES.iter().position(|x| *x == a.skin).unwrap_or(0)].to_string(),
            (1, 0) => EXPRESSIONS[a.expression].to_string(),
            (1, 1) => BEARDS[a.beard].to_string(),
            (1, 2) => SCARS[a.scar].to_string(),
            (1, 3) => TATTOOS[a.tattoo].to_string(),
            (2, 0) => HAIR_STYLES[a.hair_style].to_string(),
            (2, 1) => HAIR_COLOR_NAMES[HAIR_COLORS.iter().position(|x| *x == a.hair_color).unwrap_or(0)].to_string(),
            (3, 0) => HEADWEAR[a.headwear].to_string(),
            (3, 1) => format!("#{:06X}", a.head_color),
            (3, 2) => EYEWEAR[a.eyewear].to_string(),
            (4, 0) => TORSO[a.torso].to_string(),
            (4, 1) => format!("#{:06X}", a.torso_color),
            (5, 0) => ARMS[a.arms].to_string(),
            (6, 0) => LEGS[a.legs].to_string(),
            (6, 1) => format!("#{:06X}", a.legs_color),
            (6, 2) => FOOTWEAR[a.footwear].to_string(),
            (7, 0) => GEAR[a.gear].to_string(),
            _ => "-".to_string(),
        }
    }

    fn creator_cycle(&mut self, tab: usize, fid: usize, dir: i32) {
        let a = &mut self.player.appearance;
        match (tab, fid) {
            (0, 0) => a.body_type = cycle_idx(a.body_type, BODY_TYPES.len(), dir),
            (0, 1) => {
                let i = SKIN_TONES.iter().position(|x| *x == a.skin).unwrap_or(0);
                a.skin = SKIN_TONES[cycle_idx(i, SKIN_TONES.len(), dir)];
            }
            (1, 0) => a.expression = cycle_idx(a.expression, EXPRESSIONS.len(), dir),
            (1, 1) => a.beard = cycle_idx(a.beard, BEARDS.len(), dir),
            (1, 2) => a.scar = cycle_idx(a.scar, SCARS.len(), dir),
            (1, 3) => a.tattoo = cycle_idx(a.tattoo, TATTOOS.len(), dir),
            (2, 0) => a.hair_style = cycle_idx(a.hair_style, HAIR_STYLES.len(), dir),
            (2, 1) => {
                let i = HAIR_COLORS.iter().position(|x| *x == a.hair_color).unwrap_or(0);
                a.hair_color = HAIR_COLORS[cycle_idx(i, HAIR_COLORS.len(), dir)];
            }
            (3, 0) => a.headwear = cycle_idx(a.headwear, HEADWEAR.len(), dir),
            (3, 1) => a.head_color = COLOR_GRID[cycle_idx(color_grid_index(a.head_color), COLOR_GRID.len(), dir)],
            (3, 2) => a.eyewear = cycle_idx(a.eyewear, EYEWEAR.len(), dir),
            (4, 0) => a.torso = cycle_idx(a.torso, TORSO.len(), dir),
            (4, 1) => a.torso_color = COLOR_GRID[cycle_idx(color_grid_index(a.torso_color), COLOR_GRID.len(), dir)],
            (5, 0) => a.arms = cycle_idx(a.arms, ARMS.len(), dir),
            (6, 0) => a.legs = cycle_idx(a.legs, LEGS.len(), dir),
            (6, 1) => a.legs_color = COLOR_GRID[cycle_idx(color_grid_index(a.legs_color), COLOR_GRID.len(), dir)],
            (6, 2) => a.footwear = cycle_idx(a.footwear, FOOTWEAR.len(), dir),
            (7, 0) => a.gear = cycle_idx(a.gear, GEAR.len(), dir),
            _ => {}
        }
    }

    fn creator_primary_options(&self, tab: usize) -> Vec<&'static str> {
        match tab {
            0 => BODY_TYPES.to_vec(),
            1 => EXPRESSIONS.to_vec(),
            2 => HAIR_STYLES.to_vec(),
            3 => HEADWEAR.to_vec(),
            4 => TORSO.to_vec(),
            5 => ARMS.to_vec(),
            6 => LEGS.to_vec(),
            _ => GEAR.to_vec(),
        }
    }

    fn creator_primary_value(&self, tab: usize) -> usize {
        let a = &self.player.appearance;
        match tab {
            0 => a.body_type,
            1 => a.expression,
            2 => a.hair_style,
            3 => a.headwear,
            4 => a.torso,
            5 => a.arms,
            6 => a.legs,
            _ => a.gear,
        }
    }

    fn creator_set_primary(&mut self, tab: usize, v: usize) {
        let a = &mut self.player.appearance;
        match tab {
            0 => a.body_type = v,
            1 => a.expression = v,
            2 => a.hair_style = v,
            3 => a.headwear = v,
            4 => a.torso = v,
            5 => a.arms = v,
            6 => a.legs = v,
            _ => a.gear = v,
        }
    }

    fn creator_color_target(&self) -> (&'static str, u32) {
        let a = &self.player.appearance;
        match self.creator_tab {
            0 => ("SKIN", a.skin),
            2 => ("HAIR", a.hair_color),
            3 => ("HAT", a.head_color),
            4 => ("GARMENT", a.torso_color),
            6 => ("PANTS", a.legs_color),
            _ => ("GARMENT", a.torso_color),
        }
    }

    fn creator_apply_color(&mut self, c: u32) {
        let a = &mut self.player.appearance;
        match self.creator_tab {
            0 => a.skin = c,
            2 => a.hair_color = c,
            3 => a.head_color = c,
            6 => a.legs_color = c,
            _ => a.torso_color = c,
        }
    }

    fn mini_icon(&self, tab: usize, opt: usize, x: f32, y: f32, s: f32) {
        let a = &self.player.appearance;
        let cx = x;
        let cy = y;
        match tab {
            0 => {
                draw_circle(cx, cy - s * 0.28, s * 0.16, col(a.skin));
                let wd = [0.8, 1.0, 1.15, 1.35][opt.min(3)] * s;
                draw_rectangle(cx - wd * 0.32, cy - s * 0.1, wd * 0.64, s * 0.42, col(0x8FB8D8));
                draw_rectangle(cx - wd * 0.36, cy + s * 0.32, wd * 0.28, s * 0.3, col(a.legs_color));
                draw_rectangle(cx + wd * 0.08, cy + s * 0.32, wd * 0.28, s * 0.3, col(a.legs_color));
            }
            1 => {
                draw_circle(cx, cy, s * 0.34, col(a.skin));
                draw_rectangle(cx - s * 0.16, cy - s * 0.05, s * 0.09, s * 0.09, col(0x1C2129));
                draw_rectangle(cx + s * 0.07, cy - s * 0.05, s * 0.09, s * 0.09, col(0x1C2129));
                match opt {
                    1 => {
                        draw_line(cx - s * 0.2, cy - s * 0.18, cx - s * 0.02, cy - s * 0.1, 2.0, col(a.hair_color));
                        draw_line(cx + s * 0.2, cy - s * 0.18, cx + s * 0.02, cy - s * 0.1, 2.0, col(a.hair_color));
                    }
                    2 => {
                        draw_rectangle(cx - s * 0.22, cy - s * 0.2, s * 0.16, s * 0.05, col(a.hair_color));
                    }
                    _ => {
                        draw_rectangle(cx - s * 0.2, cy - s * 0.16, s * 0.15, s * 0.05, col(a.hair_color));
                        draw_rectangle(cx + s * 0.05, cy - s * 0.16, s * 0.15, s * 0.05, col(a.hair_color));
                    }
                }
                let my = cy + s * 0.16;
                match opt {
                    1 | 3 => draw_line(cx - s * 0.12, my, cx + s * 0.12, my, 2.0, col(0x6E3A2E)),
                    2 => draw_line(cx - s * 0.12, my - 2.0, cx + s * 0.12, my + 2.0, 2.0, col(0x6E3A2E)),
                    _ => draw_rectangle(cx - s * 0.09, my, s * 0.18, 2.5, col(0x8A5A44)),
                }
            }
            2 => {
                draw_rectangle(cx - s * 0.26, cy - s * 0.1, s * 0.52, s * 0.5, col(a.skin));
                draw_rectangle(cx - s * 0.28, cy - s * 0.3, s * 0.56, s * (0.16 + opt as f32 * 0.02), col(a.hair_color));
                if opt == 6 {
                    draw_rectangle(cx - s * 0.07, cy - s * 0.46, s * 0.14, s * 0.22, col(a.hair_color));
                }
                if opt == 2 || opt == 4 {
                    draw_rectangle(cx - s * 0.3, cy - s * 0.05, s * 0.09, s * 0.45, col(a.hair_color));
                    draw_rectangle(cx + s * 0.21, cy - s * 0.05, s * 0.09, s * 0.45, col(a.hair_color));
                }
            }
            3 => {
                draw_circle(cx, cy + s * 0.05, s * 0.26, col(a.skin));
                match opt {
                    1 => {
                        draw_rectangle(cx - s * 0.3, cy - s * 0.22, s * 0.6, s * 0.16, col(a.head_color));
                        draw_rectangle(cx - s * 0.34, cy - s * 0.06, s * 0.68, s * 0.07, shade(a.head_color, 0.7));
                    }
                    2 => draw_rectangle(cx - s * 0.3, cy - s * 0.26, s * 0.6, s * 0.3, col(a.head_color)),
                    3 => {
                        draw_rectangle(cx - s * 0.32, cy - s * 0.3, s * 0.64, s * 0.52, col(a.head_color));
                        draw_rectangle(cx - s * 0.32, cy - s * 0.04, s * 0.64, s * 0.1, col(0x14181E));
                    }
                    4 => {
                        draw_rectangle(cx - s * 0.28, cy - s * 0.24, s * 0.56, s * 0.16, col(0x232E42));
                        draw_rectangle(cx - s * 0.3, cy - s * 0.08, s * 0.6, s * 0.06, col(0x14181E));
                    }
                    5 => draw_rectangle(cx - s * 0.3, cy - s * 0.2, s * 0.6, s * 0.12, col(a.head_color)),
                    _ => {}
                }
            }
            4 => {
                let c = col(a.torso_color);
                draw_rectangle(cx - s * 0.26, cy - s * 0.24, s * 0.52, s * 0.48, c);
                if opt == 1 {
                    draw_rectangle(cx - s * 0.26, cy - s * 0.24, s * 0.52, s * 0.1, col(a.skin));
                }
                draw_rectangle(cx - s * 0.42, cy - s * 0.2, s * 0.16, s * 0.3, shade(a.torso_color, 0.85));
                draw_rectangle(cx + s * 0.26, cy - s * 0.2, s * 0.16, s * 0.3, shade(a.torso_color, 0.85));
                if opt == 5 || opt == 6 {
                    draw_rectangle(cx - s * 0.18, cy - s * 0.14, s * 0.36, s * 0.3, if opt == 6 { col(0x39434F) } else { col(0x4A5564) });
                }
            }
            5 => {
                draw_line(cx - s * 0.2, cy + s * 0.18, cx + s * 0.12, cy - s * 0.2, s * 0.18, col(a.skin));
                let gc = match opt { 1 => col(0x4A3320), 2 => col(0xE8E2D2), 3 => col(0x8A94A4), _ => col(a.skin) };
                draw_circle(cx + s * 0.14, cy - s * 0.22, s * 0.13, gc);
                if opt == 4 {
                    draw_rectangle(cx - s * 0.08, cy + s * 0.02, s * 0.12, s * 0.08, col(0xC8A84B));
                }
            }
            6 => {
                let lh = if opt == 3 { s * 0.3 } else { s * 0.52 };
                draw_rectangle(cx - s * 0.24, cy - s * 0.28, s * 0.2, lh, col(a.legs_color));
                draw_rectangle(cx + s * 0.04, cy - s * 0.28, s * 0.2, lh, col(a.legs_color));
                draw_rectangle(cx - s * 0.26, cy + s * 0.24, s * 0.24, s * 0.08, col(0xE8ECF0));
                draw_rectangle(cx + s * 0.02, cy + s * 0.24, s * 0.24, s * 0.08, col(0xE8ECF0));
            }
            _ => {
                match opt {
                    1 | 2 | 3 => {
                        let s2 = (opt as f32) * 0.16 + 0.2;
                        draw_rectangle(cx - s * s2 * 0.5, cy - s * s2 * 0.4, s * s2, s * s2 * 0.9, col(0x6B5136));
                        draw_rectangle(cx - s * 0.1, cy - s * s2 * 0.55, s * 0.2, s * 0.16, col(0x8A6B45));
                    }
                    4 => draw_rectangle(cx - s * 0.26, cy - s * 0.1, s * 0.52, s * 0.16, col(0xC23C3C)),
                    5 => draw_rectangle(cx - s * 0.26, cy - s * 0.1, s * 0.52, s * 0.16, col(0x3C6EA8)),
                    6 => {
                        draw_rectangle(cx - s * 0.2, cy - s * 0.05, s * 0.16, s * 0.16, col(0x39434F));
                        draw_rectangle(cx + s * 0.04, cy - s * 0.05, s * 0.16, s * 0.16, col(0x39434F));
                    }
                    _ => draw_circle(cx, cy, s * 0.1, col(0x8FB8D8)),
                }
            }
        }
    }

    fn draw_creator(&mut self) {
        let (w, h) = (screen_width(), screen_height());
        let us = (w / 1280.0).min(h / 720.0).clamp(0.55, 1.6);
        draw_blueprint_bg(us);
        let ink = col(0xCFE6F5);
        let panel_fill = col_a(0x14283E, 0.94);
        let border = col(0x6FA8CC);

        // ---- left preview panel
        let px = w * 0.035;
        let py = h * 0.06;
        let pw = w * 0.345;
        let ph = h * 0.74;
        panel_rect(px, py, pw, ph, panel_fill, border);
        bracket(px, py, pw, ph, 18.0, col(0x9FC4DE));
        let fs = 17.0 * us.max(0.75);
        panel_rect(px + 10.0, py + 8.0, 190.0 * us.max(0.75), 30.0 * us.max(0.75), col(0x1E3448), border);
        txt("CHARACTER PREVIEW", px + 18.0, py + 29.0 * us.max(0.75), fs, ink);
        // backdrop glow + grid floor
        let pcx = px + pw * 0.5;
        let pcy = py + ph * 0.52;
        draw_circle(pcx, pcy, pw * 0.30, Color::new(0.35, 0.60, 0.85, 0.12));
        let p = DrawParams::default();
        let scale = (ph * 0.60 / 54.0).max(1.2);
        let app = self.player.appearance.clone();
        draw_character(pcx, py + ph * 0.68, scale, &app, self.creator_facing, self.title_t * 1.4, false, &p);
        // rotate buttons
        let ry = py + ph * 0.80;
        let rr = 30.0 * us.max(0.8);
        let mut rot: i32 = 0;
        if self.round_btn(px + pw * 0.16, ry, rr, TX_SWAP, "<") { rot = -1; }
        if self.round_btn(px + pw * 0.84, ry, rr, TX_SWAP, ">") { rot = 1; }
        txt_c("ROTATE LEFT", px + pw * 0.16, ry + rr + 18.0 * us.max(0.8), 12.0 * us.max(0.8), ink);
        txt_c("ROTATE RIGHT", px + pw * 0.84, ry + rr + 18.0 * us.max(0.8), 12.0 * us.max(0.8), ink);
        if rot != 0 {
            self.creator_facing += rot as f32 * std::f32::consts::FRAC_PI_4;
        }
        // name selector
        let ny = py + ph - 58.0 * us.max(0.8);
        let cur_name = PLAYER_NAMES.iter().position(|n| *n == self.player.name).unwrap_or(0);
        if self.btn(px + pw * 0.30, ny, 34.0 * us.max(0.8), 30.0 * us.max(0.8), "<", false, false) {
            self.player.name = PLAYER_NAMES[cycle_idx(cur_name, PLAYER_NAMES.len(), -1)].to_string();
        }
        panel_rect(px + pw * 0.30 + 40.0 * us.max(0.8), ny, pw * 0.40, 30.0 * us.max(0.8), col(0x0E1E30), border);
        txt_c(&self.player.name.clone(), px + pw * 0.5, ny + 21.0 * us.max(0.8), 14.0 * us.max(0.8), col(0xF2B544));
        if self.btn(px + pw * 0.30 + pw * 0.40 + 46.0 * us.max(0.8), ny, 34.0 * us.max(0.8), 30.0 * us.max(0.8), ">", false, false) {
            self.player.name = PLAYER_NAMES[cycle_idx(cur_name, PLAYER_NAMES.len(), 1)].to_string();
        }
        // damage toggles
        let ty = py + ph - 22.0 * us.max(0.8);
        let mut toggle_d = false;
        let mut toggle_b = false;
        if self.damage_toggle(px + 14.0, ty, "DAMAGE", self.player.appearance.damage_state) { toggle_d = true; }
        if self.damage_toggle(px + pw * 0.40, ty, "BLOOD/DIRT", self.player.appearance.blood_dirt) { toggle_b = true; }
        if toggle_d { self.player.appearance.damage_state = !self.player.appearance.damage_state; }
        if toggle_b { self.player.appearance.blood_dirt = !self.player.appearance.blood_dirt; }
        txt_r("12-LAYER", px + pw - 12.0, ty + 12.0 * us.max(0.8), 11.0, ink);
        txt_r("MODULAR", px + pw - 12.0, ty + 25.0 * us.max(0.8), 11.0, ink);

        // ---- right side: tabs
        let tabs = ["BODY", "FACE", "HAIR", "HEAD", "TORSO", "ARMS", "LEGS", "GEAR"];
        let rx = w * 0.405;
        let rw = w * 0.56;
        let tab_y = h * 0.06;
        let tab_h = 64.0 * us.max(0.85);
        let tab_w = rw / 8.0;
        let mut new_tab: Option<usize> = None;
        for (i, lab) in tabs.iter().enumerate() {
            let x = rx + i as f32 * tab_w;
            let active = self.creator_tab == i;
            draw_rectangle(x, tab_y, tab_w, tab_h, if active { col(0x2E6E8E) } else { col(0x223E58) });
            draw_rectangle_lines(x, tab_y, tab_w, tab_h, 2.0, if active { col(0xF2B544) } else { col(0x6FA8CC) });
            self.mini_icon(i, self.creator_primary_value(i), x + tab_w * 0.5, tab_y + tab_h * 0.36, tab_w * 0.52);
            txt_c(lab, x + tab_w * 0.5, tab_y + tab_h * 0.88, (tab_w * 0.21).clamp(9.0, 16.0), ink);
            if self.clicked((x, tab_y, tab_w, tab_h)) {
                new_tab = Some(i);
            }
        }
        if let Some(t) = new_tab {
            self.creator_tab = t;
            self.play(SND_CLICK);
        }
        let oy = tab_y + tab_h + 10.0;
        let oh = h * 0.47;
        panel_rect(rx, oy, rw, oh, panel_fill, border);
        // field rows (arrows)
        let fields = self.creator_fields(self.creator_tab);
        let row_h = 34.0 * us.max(0.8);
        let mut cycle_req: Option<(usize, i32)> = None;
        for (fi, lab) in fields.iter().enumerate() {
            let fy = oy + 12.0 + fi as f32 * row_h;
            txt(lab, rx + 16.0, fy + row_h * 0.62, 14.0 * us.max(0.8), ink);
            let val = self.creator_field_value(self.creator_tab, fi);
            let vw = rw * 0.34;
            let vx = rx + rw * 0.30;
            panel_rect(vx, fy + 2.0, vw, row_h - 6.0, col(0x0E1E30), col(0x4A7CA8));
            txt_c(&val, vx + vw * 0.5, fy + row_h * 0.62, 13.0 * us.max(0.8), col(0xFFE8A0));
            if self.btn(vx - 40.0 * us.max(0.8), fy + 2.0, 34.0 * us.max(0.8), row_h - 6.0, "<", false, false) {
                cycle_req = Some((fi, -1));
            }
            if self.btn(vx + vw + 6.0, fy + 2.0, 34.0 * us.max(0.8), row_h - 6.0, ">", false, false) {
                cycle_req = Some((fi, 1));
            }
        }
        if let Some((fi, dir)) = cycle_req {
            let tab = self.creator_tab;
            self.creator_cycle(tab, fi, dir);
        }
        // option grid for primary field
        let gy = oy + 12.0 + fields.len() as f32 * row_h + 10.0;
        let opts = self.creator_primary_options(self.creator_tab);
        let cur = self.creator_primary_value(self.creator_tab);
        let cols = 4usize;
        let cell_w = rw * 0.155;
        let cell_h = (oh - (gy - oy) - 14.0) / ((opts.len() + cols - 1) / cols).max(1) as f32;
        let mut set_primary: Option<usize> = None;
        for (oi, name) in opts.iter().enumerate() {
            let gx = rx + 16.0 + (oi % cols) as f32 * (cell_w + 10.0);
            let gyy = gy + (oi / cols) as f32 * cell_h;
            let sel = oi == cur;
            draw_rectangle(gx, gyy, cell_w, cell_h - 6.0, if sel { col(0x2E5E7E) } else { col(0x1A3049) });
            draw_rectangle_lines(gx, gyy, cell_w, cell_h - 6.0, 2.0, if sel { col(0xF2B544) } else { col(0x4A7CA8) });
            self.mini_icon(self.creator_tab, oi, gx + cell_w * 0.5, gyy + (cell_h - 6.0) * 0.38, cell_w * 0.62);
            txt_c(name, gx + cell_w * 0.5, gyy + cell_h - 12.0, (cell_w * 0.115).clamp(8.0, 13.0), ink);
            if self.clicked((gx, gyy, cell_w, cell_h - 6.0)) {
                set_primary = Some(oi);
            }
        }
        if let Some(v) = set_primary {
            let tab = self.creator_tab;
            self.creator_set_primary(tab, v);
            self.play(SND_CLICK);
        }

        // ---- color swatches + NPC impact
        let sy = oy + oh + 12.0;
        let sw2 = rw * 0.52;
        panel_rect(rx, sy, sw2, 92.0 * us.max(0.85), panel_fill, border);
        let (target_name, target_color) = self.creator_color_target();
        txt(&format!("COLOR SWATCH GRID -> {}", target_name), rx + 14.0, sy + 20.0 * us.max(0.85), 13.0 * us.max(0.85), ink);
        let mut chosen_color: Option<u32> = None;
        let scw = (sw2 - 28.0) / 7.0;
        for (i, c) in COLOR_GRID.iter().enumerate() {
            let gx = rx + 14.0 + (i % 7) as f32 * scw + 2.0;
            let gyy = sy + 28.0 * us.max(0.85) + (i / 7) as f32 * 30.0 * us.max(0.85);
            draw_rectangle(gx, gyy, scw - 5.0, 24.0 * us.max(0.85), col(*c));
            draw_rectangle_lines(gx, gyy, scw - 5.0, 24.0 * us.max(0.85), 2.0, col(0x0A141F));
            if *c == target_color {
                draw_rectangle_lines(gx - 2.0, gyy - 2.0, scw - 1.0, 24.0 * us.max(0.85) + 4.0, 2.5, col(0xF2B544));
            }
            if self.clicked((gx, gyy, scw - 5.0, 24.0 * us.max(0.85))) {
                chosen_color = Some(*c);
            }
        }
        if let Some(c) = chosen_color {
            self.creator_apply_color(c);
            self.play(SND_CLICK);
        }
        // NPC reaction impact
        let ix = rx + sw2 + 12.0;
        let iw = rw - sw2 - 12.0;
        panel_rect(ix, sy, iw, 92.0 * us.max(0.85), panel_fill, border);
        txt("NPC REACTION IMPACT", ix + 14.0, sy + 20.0 * us.max(0.85), 13.0 * us.max(0.85), ink);
        let cha = self.player.appearance.charisma_bonus();
        let ste = self.player.appearance.stealth_bonus();
        let arm = (self.player.appearance.armor() * 100.0) as i32;
        let rows = [
            (format!("{:+} CHARISMA", cha), if cha >= 0 { col(0x6FC96F) } else { col(0xE86A6A) }),
            (format!("{:+} STEALTH", ste), if ste >= 0 { col(0x6FC96F) } else { col(0xE86A6A) }),
            (format!("{}% ARMOR", arm), col(0xCFE6F5)),
        ];
        for (i, (t, c)) in rows.iter().enumerate() {
            txt(t, ix + 16.0, sy + (40.0 + i as f32 * 19.0) * us.max(0.85), 14.0 * us.max(0.85), *c);
        }
        if self.player.appearance.identity_hidden() {
            txt("IDENTITY HIDDEN", ix + 16.0, sy + (40.0 + 3.0 * 19.0) * us.max(0.85) - 6.0, 12.0 * us.max(0.8), col(0xFFE8A0));
        }

        // ---- bottom bar
        let by = h * 0.925;
        let bh = 52.0 * us.max(0.85);
        if self.btn(w * 0.035, by, w * 0.17, bh, "RANDOMIZE", false, false) {
            self.player.appearance = Appearance::random(&mut self.rng);
            self.toast("Random look rolled!");
        }
        // save slot selector
        let slot_x = w * 0.22;
        if self.btn(slot_x, by, 40.0 * us.max(0.85), bh, "<", false, false) {
            self.creator_slot = (self.creator_slot - 1).clamp(1, 3);
        }
        let slot_label = format!("SAVE SLOT {}", self.creator_slot);
        if self.btn(slot_x + 46.0 * us.max(0.85), by, w * 0.16, bh, &slot_label, false, false) {
            self.request_save(self.creator_slot);
            self.toast(&format!("Character saved to slot {}", self.creator_slot));
        }
        if self.btn(slot_x + 46.0 * us.max(0.85) + w * 0.16 + 6.0, by, 40.0 * us.max(0.85), bh, ">", false, false) {
            self.creator_slot = (self.creator_slot + 1).clamp(1, 3);
        }
        // enter city
        let ew = w * 0.20;
        if self.btn(w - ew - w * 0.035, by, ew, bh, "ENTER CITY ->", true, true) {
            if !self.has_run {
                let seed = self.rng.next_u64();
                self.start_new_game(seed);
            } else {
                self.screen = Screen::Playing;
                self.overlay = Overlay::None;
                self.request_save(0);
            }
        }
        txt_c("12+ LAYERS · OUTFIT AFFECTS NPC REACTIONS, PRICES & STEALTH", w * 0.5, h * 0.985, 12.0, col_a(0x8FB8D8, 0.9));
    }

    fn damage_toggle(&self, x: f32, y: f32, label: &str, on: bool) -> bool {
        let us = (screen_width() / 1280.0).min(screen_height() / 720.0).clamp(0.55, 1.6);
        let w = 118.0 * us.max(0.8);
        let h = 34.0 * us.max(0.8);
        let clicked = self.clicked((x, y, w, h));
        draw_circle(x + 14.0 * us.max(0.8), y + h * 0.35, 9.0 * us.max(0.8), if on { col(0x5FA8E8) } else { col(0x39434F) });
        draw_rectangle_lines(x, y, w, h, 2.0, col(0x6FA8CC));
        txt(label, x + 30.0 * us.max(0.8), y + h * 0.62, 12.0 * us.max(0.8), if on { WHITE } else { col(0x9FC4DE) });
        let _ = us;
        clicked
    }
}

// ------------------------------------------------------------------ settings & credits
impl Game {
    fn draw_help_panel(&self, x: f32, y: f32, w: f32, h: f32) {
        panel_rect(x, y, w, h, col_a(0x14283E, 0.97), col(0x6FA8CC));
        let ink = col(0xCFE6F5);
        let lines: &[&str] = &[
            "HOW TO PLAY",
            "",
            "TOUCH: left stick moves. Right stick: drag to AIM,",
            "release to FIRE / SWING / THROW (short drag = cancel).",
            "Buttons: Interact, Vehicle, Reload, Swap, Dodge,",
            "Grenade, Melee. Crouch toggle = stealth.",
            "",
            "KEYBOARD: WASD move · Mouse aim · Space attack",
            "E interact · F enter vehicle · R reload · Tab swap",
            "Q throwable · Shift dodge-roll · C crouch · I bag",
            "Esc/P pause · while driving: WASD gas/brake/steer,",
            "Space handbrake.",
            "",
            "TIP: drag THROWABLES farther for longer throws.",
            "Ruined buildings leave scrap. Gas tanks go BOOM.",
            "Wanted stars decay when no one sees you.",
        ];
        let fs = 14.0;
        for (i, l) in lines.iter().enumerate() {
            let c = if i == 0 { col(0xF2B544) } else { ink };
            txt(l, x + 16.0, y + 28.0 + i as f32 * (fs + 5.0), fs, c);
        }
    }

    fn draw_settings(&mut self) {
        let (w, h) = (screen_width(), screen_height());
        let us = (w / 1280.0).min(h / 720.0).clamp(0.55, 1.6);
        if self.settings_from_pause && self.screen == Screen::Settings {
            self.draw_world();
            draw_rectangle(0.0, 0.0, w, h, Color::new(0.0, 0.0, 0.05, 0.55));
        } else {
            draw_blueprint_bg(us);
        }
        let ink = col(0xCFE6F5);
        let pw = (w * 0.52).clamp(320.0, 640.0);
        let ph = h * 0.66;
        let px = w * 0.5 - pw * 0.5;
        let py = h * 0.5 - ph * 0.5;
        panel_rect(px, py, pw, ph, col_a(0x14283E, 0.97), col(0x6FA8CC));
        txt_c("SETTINGS", w * 0.5, py + 40.0 * us.max(0.8), 28.0 * us.max(0.8), col(0xF2B544));
        let row_y = py + 70.0;
        let rh = 46.0 * us.max(0.8);
        let bw = 52.0 * us.max(0.8);
        // music / sfx sliders as -/+ steppers
        let mut rows: Vec<(&str, f32)> = vec![("MUSIC", self.settings.music), ("SFX", self.settings.sfx)];
        for (i, (lab, val)) in rows.iter().enumerate() {
            let yy = row_y + i as f32 * rh;
            txt(lab, px + 24.0, yy + rh * 0.62, 17.0 * us.max(0.8), ink);
            let bar_x = px + pw * 0.30;
            let bar_w = pw * 0.42;
            draw_rectangle(bar_x, yy + 12.0, bar_w, 14.0, col(0x0E1E30));
            draw_rectangle(bar_x, yy + 12.0, bar_w * val, 14.0, col(0x5FA8E8));
            draw_rectangle_lines(bar_x, yy + 12.0, bar_w, 14.0, 2.0, col(0x8FB8D8));
            if self.btn(bar_x - bw - 8.0, yy + 4.0, bw, rh - 10.0, "-", false, false) {
                if i == 0 { self.settings.music = (self.settings.music - 0.1).clamp(0.0, 1.0); }
                else { self.settings.sfx = (self.settings.sfx - 0.1).clamp(0.0, 1.0); }
            }
            if self.btn(bar_x + bar_w + 8.0, yy + 4.0, bw, rh - 10.0, "+", false, false) {
                if i == 0 { self.settings.music = (self.settings.music + 0.1).clamp(0.0, 1.0); }
                else { self.settings.sfx = (self.settings.sfx + 0.1).clamp(0.0, 1.0); }
            }
        }
        let ty = row_y + 2.0 * rh;
        if self.btn(px + 24.0, ty, pw * 0.44, rh - 8.0, &format!("SCREEN SHAKE: {}", if self.settings.shake { "ON" } else { "OFF" }), self.settings.shake, false) {
            self.settings.shake = !self.settings.shake;
        }
        if self.btn(px + pw * 0.52, ty, pw * 0.44, rh - 8.0, &format!("DAMAGE NUMBERS: {}", if self.settings.dmg_numbers { "ON" } else { "OFF" }), self.settings.dmg_numbers, false) {
            self.settings.dmg_numbers = !self.settings.dmg_numbers;
        }
        let qy = ty + rh;
        let qname = ["LOW", "MEDIUM", "HIGH"][self.settings.quality as usize];
        if self.btn(px + 24.0, qy, pw * 0.44, rh - 8.0, &format!("PARTICLES: {}", qname), false, false) {
            self.settings.quality = (self.settings.quality + 1) % 3;
        }
        if self.btn(px + pw * 0.52, qy, pw * 0.44, rh - 8.0, &format!("HELP: {}", if self.show_help { "ON" } else { "OFF" }), self.show_help, false) {
            self.show_help = !self.show_help;
        }
        let ry = qy + rh + 8.0;
        if self.btn(px + 24.0, ry, pw * 0.44, rh - 8.0, "RESET ALL SAVES", false, false) {
            self.save_data = [None, None, None, None];
            for s in 0..4 {
                self.pending_deletes.push(save_filename(s));
            }
            self.has_run = false;
            self.toast("All saves deleted.");
            if self.settings_from_pause {
                self.player = fresh_player(self.player.appearance.clone(), self.player.name.clone());
            }
        }
        if self.btn(px + pw * 0.52, ry, pw * 0.44, rh - 8.0, "BACK", true, true) {
            if self.settings_from_pause {
                self.screen = Screen::Playing;
                self.overlay = Overlay::Pause;
            } else {
                self.screen = Screen::Title;
            }
            self.request_save(0);
        }
        if self.show_help {
            let hw = (w * 0.46).clamp(300.0, 560.0);
            self.draw_help_panel(w - hw - w * 0.03, py, hw, ph);
        }
        // apply live volumes
        if let Some(Some(s)) = self.snd.get(SND_MUSIC) {
            set_sound_volume(s, self.settings.music * 0.9);
        }
    }

    fn draw_credits(&mut self) {
        let (w, h) = (screen_width(), screen_height());
        let us = (w / 1280.0).min(h / 720.0).clamp(0.55, 1.6);
        draw_blueprint_bg(us);
        let ink = col(0xCFE6F5);
        let pw = (w * 0.56).clamp(320.0, 680.0);
        let ph = h * 0.62;
        let px = w * 0.5 - pw * 0.5;
        let py = h * 0.5 - ph * 0.5;
        panel_rect(px, py, pw, ph, col_a(0x14283E, 0.97), col(0x6FA8CC));
        txt_c("CREDITS", w * 0.5, py + 48.0 * us.max(0.8), 30.0 * us.max(0.8), col(0xF2B544));
        let lines: &[&str] = &[
            "CHAOS DISTRICT v0.1",
            "Metropolis Mayhem — an original top-down sandbox.",
            "",
            "Engine: Rust + macroquad (mini quad) · Android via cargo-quad-apk",
            "Every sprite is drawn procedurally: 12+ layered pixel",
            "outfits, destructible city, living NPC routines and a",
            "dynamic random-event engine (turf wars, airdrops, fires...).",
            "",
            "Sound effects & music generated in-repo (WAV).",
            "Touch buttons are transparent RGBA PNGs (assets/buttons).",
            "",
            "No copyrighted assets. Made for mayhem.",
        ];
        for (i, l) in lines.iter().enumerate() {
            txt_c(l, w * 0.5, py + 96.0 + i as f32 * 30.0 * us.max(0.8), 16.0 * us.max(0.8), ink);
        }
        if self.btn(w * 0.5 - 110.0 * us.max(0.8), py + ph - 64.0 * us.max(0.8), 220.0 * us.max(0.8), 44.0 * us.max(0.8), "BACK", true, true) {
            self.screen = Screen::Title;
        }
    }
}

fn save_filename(slot: i32) -> String {
    format!("chaos_save_{}.txt", slot)
}

fn hash01(seed: u32, i: u32) -> f32 {
    let mut x = seed ^ (i.wrapping_mul(2654435761));
    x ^= x >> 13;
    x = x.wrapping_mul(1274126177);
    x ^= x >> 16;
    (x % 10000) as f32 / 10000.0
}

// ------------------------------------------------------------------ world rendering
impl Game {
    fn to_screen(&self, x: f32, y: f32) -> (f32, f32) {
        let zoom = self.view_zoom();
        (
            (x - self.cam_x) * zoom + screen_width() * 0.5 + self.shake_ox,
            (y - self.cam_y) * zoom + screen_height() * 0.5 + self.shake_oy,
        )
    }

    fn draw_world(&mut self) {
        let (w, h) = (screen_width(), screen_height());
        let zoom = self.view_zoom();
        // clamp camera inside the island
        let half_w = w * 0.5 / zoom;
        let half_h = h * 0.5 / zoom;
        if half_w * 2.0 < WORLD_W {
            self.cam_x = self.cam_x.clamp(half_w, WORLD_W - half_w);
        } else {
            self.cam_x = WORLD_W * 0.5;
        }
        if half_h * 2.0 < WORLD_H {
            self.cam_y = self.cam_y.clamp(half_h, WORLD_H - half_h);
        } else {
            self.cam_y = WORLD_H * 0.5;
        }
        let (vx0, vy0) = (self.cam_x - half_w - 60.0, self.cam_y - half_h - 60.0);
        let (vx1, vy1) = (self.cam_x + half_w + 60.0, self.cam_y + half_h + 60.0);

        // base + district tint blocks
        let base_d = district_at(self.cam_x, self.cam_y);
        draw_rectangle(0.0, 0.0, w, h, base_d.ground_color());
        let district_rects: [(f32, f32, f32, f32, District); 8] = [
            (1500.0, 700.0, 1000.0, 1000.0, District::Downtown),
            (0.0, 1500.0, 1300.0, 900.0, District::Slums),
            (0.0, 0.0, 1250.0, 800.0, District::Luxury),
            (2100.0, 1500.0, 1100.0, 900.0, District::Industrial),
            (1200.0, 380.0, 850.0, 770.0, District::Park),
            (2350.0, 0.0, 850.0, 900.0, District::Suburban),
            (2550.0, 1850.0, 650.0, 550.0, District::Port),
            (1350.0, 0.0, 950.0, 320.0, District::Military),
        ];
        for (dx, dy, dw, dh, dist) in district_rects {
            let (sx0, sy0) = self.to_screen(dx, dy);
            let (sx1, sy1) = self.to_screen(dx + dw, dy + dh);
            if sx1 < 0.0 || sy1 < 0.0 || sx0 > w || sy0 > h {
                continue;
            }
            let mut c = dist.ground_color();
            c.a = 0.85;
            draw_rectangle(sx0, sy0, sx1 - sx0, sy1 - sy0, c);
        }
        // park paths
        let (psx, psy) = self.to_screen(1200.0, 380.0);
        let (psx1, psy1) = self.to_screen(2050.0, 1150.0);
        if psx1 > 0.0 && psy1 > 0.0 && psx < w && psy < h {
            draw_rectangle(psx, psy + (psy1 - psy) * 0.45, psx1 - psx, 26.0 * zoom, col(0xC9B89A));
            draw_rectangle(psx + (psx1 - psx) * 0.45, psy, 26.0 * zoom, psy1 - psy, col(0xC9B89A));
        }
        // port water strip (south edge)
        let (wx0, wy0) = self.to_screen(2550.0, 2330.0);
        let (wx1, wy1) = self.to_screen(WORLD_W, WORLD_H);
        if wx1 > 0.0 && wy1 > 0.0 && wx0 < w && wy0 < h {
            draw_rectangle(wx0, wy0, wx1 - wx0, wy1 - wy0, col(0x2A6EA8));
            for k in 0..8 {
                let lx = wx0 + (k as f32) * 90.0 * zoom + ((self.run_time * 20.0 + k as f32 * 37.0) % 40.0);
                draw_line(lx, wy0 + 12.0 * zoom, lx + 30.0 * zoom, wy0 + 12.0 * zoom, 2.0, col_a(0xBFE4FF, 0.6));
                draw_line(lx + 20.0 * zoom, wy0 + 34.0 * zoom, lx + 52.0 * zoom, wy0 + 34.0 * zoom, 2.0, col_a(0xBFE4FF, 0.45));
            }
        }
        // roads
        let road_c = col(0x3A3F46);
        let side_c = col(0x9AA0A8);
        let line_c = col_a(0xE8E2C8, 0.75);
        let first_ix = ((vx0 / ROAD_STEP).floor() * ROAD_STEP).max(0.0);
        let mut ix = first_ix;
        while ix <= vx1.min(WORLD_W) {
            let (sx0, _) = self.to_screen(ix - ROAD_W * 0.5, 0.0);
            draw_rectangle(sx0, 0.0, ROAD_W * zoom, h, road_c);
            draw_line(sx0, 0.0, sx0, h, 3.0, side_c);
            draw_line(sx0 + ROAD_W * zoom, 0.0, sx0 + ROAD_W * zoom, h, 3.0, side_c);
            // center dashes
            let mut yy = (vy0 / 72.0).floor() * 72.0;
            while yy < vy1 {
                let (_, sy0) = self.to_screen(0.0, yy);
                draw_rectangle(sx0 + ROAD_W * zoom * 0.48, sy0, 4.0 * zoom, 30.0 * zoom, line_c);
                yy += 72.0;
            }
            ix += ROAD_STEP;
        }
        let first_iy = ((vy0 / ROAD_STEP).floor() * ROAD_STEP).max(0.0);
        let mut iy = first_iy;
        while iy <= vy1.min(WORLD_H) {
            let (_, sy0) = self.to_screen(0.0, iy - ROAD_W * 0.5);
            draw_rectangle(0.0, sy0, w, ROAD_W * zoom, road_c);
            draw_line(0.0, sy0, w, sy0, 3.0, side_c);
            draw_line(0.0, sy0 + ROAD_W * zoom, w, sy0 + ROAD_W * zoom, 3.0, side_c);
            let mut xx = (vx0 / 72.0).floor() * 72.0;
            while xx < vx1 {
                let (sx0, _) = self.to_screen(xx, 0.0);
                draw_rectangle(sx0, sy0 + ROAD_W * zoom * 0.48, 30.0 * zoom, 4.0 * zoom, line_c);
                xx += 72.0;
            }
            iy += ROAD_STEP;
        }
        // crosswalks at visible intersections
        let mut jx = first_ix;
        while jx <= vx1.min(WORLD_W) {
            let mut jy = first_iy;
            while jy <= vy1.min(WORLD_H) {
                let (cx, cy) = self.to_screen(jx, jy);
                if cx > -90.0 && cx < w + 90.0 && cy > -90.0 && cy < h + 90.0 {
                    for k in 0..4 {
                        let off = (-30.0 + k as f32 * 20.0) * zoom;
                        draw_rectangle(cx + off, cy - ROAD_W * zoom * 0.5 - 12.0 * zoom, 10.0 * zoom, 12.0 * zoom, col_a(0xE8ECF0, 0.75));
                        draw_rectangle(cx + off, cy + ROAD_W * zoom * 0.5, 10.0 * zoom, 12.0 * zoom, col_a(0xE8ECF0, 0.75));
                        draw_rectangle(cx - ROAD_W * zoom * 0.5 - 12.0 * zoom, cy + off, 12.0 * zoom, 10.0 * zoom, col_a(0xE8ECF0, 0.75));
                        draw_rectangle(cx + ROAD_W * zoom * 0.5, cy + off, 12.0 * zoom, 10.0 * zoom, col_a(0xE8ECF0, 0.75));
                    }
                }
                jy += ROAD_STEP;
            }
            jx += ROAD_STEP;
        }
        // island border fence
        let (b0x, b0y) = self.to_screen(0.0, 0.0);
        let (b1x, b1y) = self.to_screen(WORLD_W, WORLD_H);
        draw_rectangle_lines(b0x, b0y, b1x - b0x, b1y - b0y, 4.0, col_a(0xE8C84A, 0.5));
        // military red-zone dashed border
        let (mrx, mry) = self.to_screen(1350.0, 8.0);
        let (mrx1, mry1) = self.to_screen(2300.0, 320.0);
        if mrx1 > 0.0 && mry1 > 0.0 && mrx < w && mry < h {
            draw_rectangle_lines(mrx, mry, mrx1 - mrx, mry1 - mry, 2.0, col_a(0xE86A6A, 0.65));
            txt("MILITARY RED ZONE", mrx + 8.0, mry + 18.0, 13.0 * zoom.max(0.8), col(0xF2A0A0));
        }

        // stations (drawn under entities)
        for st in &self.world.stations.clone() {
            if st.x < vx0 - 80.0 || st.x > vx1 + 80.0 || st.y < vy0 - 80.0 || st.y > vy1 + 80.0 {
                continue;
            }
            self.draw_station(st, zoom);
        }

        // y-sorted draw list: (y, code, idx) code 0 bldg 1 prop 2 vehicle 3 npc -1 player
        let mut list: Vec<(f32, i32, i32)> = Vec::new();
        for (i, b) in self.world.buildings.iter().enumerate() {
            if b.x + b.w < vx0 || b.x > vx1 || b.y + b.h < vy0 - 40.0 || b.y > vy1 {
                continue;
            }
            list.push((b.y + b.h, 0, i as i32));
        }
        for (i, p) in self.world.props.iter().enumerate() {
            if p.x < vx0 - 60.0 || p.x > vx1 + 60.0 || p.y < vy0 - 60.0 || p.y > vy1 + 60.0 {
                continue;
            }
            list.push((p.y, 1, i as i32));
        }
        for (i, v) in self.vehicles.iter().enumerate() {
            if v.x < vx0 - 90.0 || v.x > vx1 + 90.0 || v.y < vy0 - 90.0 || v.y > vy1 + 90.0 {
                continue;
            }
            list.push((v.y, 2, i as i32));
        }
        for (i, n) in self.npcs.iter().enumerate() {
            if n.state == 7 || n.state == 4 && n.corpse_t < 20.0 && false {
                continue;
            }
            if n.x < vx0 - 60.0 || n.x > vx1 + 60.0 || n.y < vy0 - 60.0 || n.y > vy1 + 60.0 {
                continue;
            }
            if n.state != 7 {
                list.push((n.y, 3, i as i32));
            }
        }
        if self.player.in_vehicle.is_none() {
            list.push((self.player.y, 4, -1));
        }
        list.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        for (_, code, idx) in list {
            match code {
                0 => self.draw_building(idx as usize, zoom),
                1 => self.draw_prop(idx as usize, zoom),
                2 => self.draw_vehicle(idx as usize, zoom),
                3 => self.draw_npc(idx as usize, zoom),
                _ => self.draw_player_char(zoom),
            }
        }

        // loot drops (under particles)
        for l in self.loot.clone() {
            if l.x < vx0 || l.x > vx1 || l.y < vy0 || l.y > vy1 {
                continue;
            }
            self.draw_loot(&l, zoom);
        }
        // quest marker beacon
        if let Some((qx, qy)) = self.quest_marker() {
            let (sx, sy) = self.to_screen(qx, qy);
            if sx > -40.0 && sx < w + 40.0 && sy > -40.0 && sy < h + 40.0 {
                let bob = (self.run_time * 3.0).sin() * 5.0;
                draw_circle(sx, sy - 54.0 * zoom + bob, 7.0 * zoom, col(0x6FC96F));
                draw_line(sx, sy - 47.0 * zoom + bob, sx, sy - 18.0 * zoom, 2.5 * zoom, col(0x6FC96F));
                draw_circle_lines(sx, sy, 16.0 * zoom, 2.0, col_a(0x6FC96F, 0.8));
            }
        }
        // event marker
        if let Some(ev) = &self.event.clone() {
            let (sx, sy) = self.to_screen(ev.x, ev.y);
            if sx > -60.0 && sx < w + 60.0 && sy > -60.0 && sy < h + 60.0 {
                let pulse = 1.0 + (self.run_time * 4.0).sin() * 0.15;
                draw_circle_lines(sx, sy, 26.0 * zoom * pulse, 3.0, col(0xF2B544));
                txt_c("!", sx, sy - 44.0 * zoom, 26.0 * zoom, col(0xF2B544));
            }
            if ev.kind == 5 && ev.stage == 0 {
                // parachute canopy over the crate
                let bob = (self.run_time * 1.2).sin() * 4.0;
                draw_poly(sx, sy - 70.0 * zoom + bob, 12, 26.0 * zoom, 0.0, col(0xE86A3A));
                draw_line(sx - 20.0 * zoom, sy - 64.0 * zoom + bob, sx - 4.0 * zoom, sy - 8.0 * zoom, 1.5, col(0xE8ECF0));
                draw_line(sx + 20.0 * zoom, sy - 64.0 * zoom + bob, sx + 4.0 * zoom, sy - 8.0 * zoom, 1.5, col(0xE8ECF0));
            }
            if ev.kind == 3 && ev.stage == 1 {
                let cps = [(ev.x + 400.0, ev.y), (ev.x + 400.0, ev.y + 400.0), (ev.x, ev.y + 400.0)];
                let ci = ev.checkpoint.min(2);
                let (cxw, cyw) = cps[ci];
                let (sx2, sy2) = self.to_screen(cxw.clamp(80.0, WORLD_W - 80.0), cyw.clamp(80.0, WORLD_H - 80.0));
                draw_circle_lines(sx2, sy2, 30.0 * zoom, 3.0, col(0x6FC96F));
                draw_rectangle(sx2 - 3.0 * zoom, sy2 - 90.0 * zoom, 6.0 * zoom, 90.0 * zoom, col_a(0x6FC96F, 0.45));
            }
        }

        // projectiles
        for p in self.projectiles.clone() {
            let (sx, sy) = self.to_screen(p.x, p.y);
            if sx < -40.0 || sx > w + 40.0 || sy < -40.0 || sy > h + 40.0 {
                continue;
            }
            match p.kind {
                0 => {
                    let a = p.vy.atan2(p.vx);
                    draw_line(sx - a.cos() * 10.0 * zoom, sy - a.sin() * 10.0 * zoom, sx, sy, 2.5 * zoom, col(0xF2E2A0));
                }
                1 => {
                    let a = p.vy.atan2(p.vx);
                    let tip = (sx + a.cos() * 10.0 * zoom, sy + a.sin() * 10.0 * zoom);
                    let back = (sx - a.cos() * 9.0 * zoom, sy - a.sin() * 9.0 * zoom);
                    let perp = a + std::f32::consts::FRAC_PI_2;
                    draw_triangle(
                        vec2(tip.0, tip.1),
                        vec2(back.0 + perp.cos() * 4.0 * zoom, back.1 + perp.sin() * 4.0 * zoom),
                        vec2(back.0 - perp.cos() * 4.0 * zoom, back.1 - perp.sin() * 4.0 * zoom),
                        col(0x5F7350),
                    );
                    draw_circle(sx - a.cos() * 12.0 * zoom, sy - a.sin() * 12.0 * zoom, 5.0 * zoom, col_a(0xF28A3C, 0.9));
                }
                2 => {
                    let sh_y = sy + (30.0 - p.z) * 0.4 * zoom;
                    draw_poly(sx, sh_y, 8, 5.0 * zoom, 0.0, Color::new(0.0, 0.0, 0.0, 0.3));
                    let dc = WEAPONS[p.weapon].color;
                    draw_circle(sx, sy - p.z * 0.35 * zoom, 4.5 * zoom, col(dc));
                }
                3 => {
                    let a = p.vy.atan2(p.vx);
                    draw_circle(sx, sy, 3.5 * zoom, col(0xC8CED8));
                    draw_line(sx - a.cos() * 7.0 * zoom, sy - a.sin() * 7.0 * zoom, sx, sy, 2.0 * zoom, col(0x8A94A4));
                }
                _ => {
                    draw_circle(sx, sy, 6.0 * zoom, col_a(0xF28A3C, 0.85));
                }
            }
        }
        // particles
        for pt in self.particles.clone() {
            let (sx, sy) = self.to_screen(pt.x, pt.y);
            if sx < -20.0 || sx > w + 20.0 || sy < -20.0 || sy > h + 20.0 {
                continue;
            }
            let life_f = 1.0 - (pt.life / pt.max_life).min(1.0);
            let mut c = col(pt.color);
            c.a = pt.alpha * life_f;
            match pt.kind {
                2 => {
                    let m = (pt.vx * pt.vx + pt.vy * pt.vy).sqrt().max(1.0);
                    draw_line(sx - pt.vx / m * 8.0 * zoom, sy - pt.vy / m * 8.0 * zoom, sx, sy, pt.size * 0.7 * zoom, c);
                }
                1 => draw_circle(sx, sy, pt.size * zoom, c),
                _ => draw_rectangle(sx - pt.size * zoom * 0.5, sy - pt.size * zoom * 0.5, pt.size * zoom, pt.size * zoom, c),
            }
        }
        // fire zone scorch bases
        for f in &self.fires.clone() {
            let (sx, sy) = self.to_screen(f.x, f.y);
            draw_poly(sx, sy, 10, f.r * zoom * 0.8, 0.0, Color::new(0.05, 0.03, 0.03, 0.45));
        }
        // damage numbers
        for (dx, dy, text, _, color) in &self.dmg_numbers.clone() {
            let (sx, sy) = self.to_screen(*dx, *dy);
            txt_c(text, sx, sy, 17.0 * zoom.max(0.8), col(*color));
        }
        // exercise/action stars above player while acting
        if self.player.action_kind == 1 || self.player.action_kind == 3 {
            let (sx, sy) = self.to_screen(self.player.x, self.player.y);
            txt_c("WORKOUT!", sx, sy - 66.0 * zoom, 14.0 * zoom.max(0.8), col(0xFFE8A0));
        }

        // ---- night darkness + glows
        let hour = self.time_min / 60.0;
        let darkness: f32 = if hour < 5.5 || hour > 19.0 {
            0.46
        } else if hour < 7.0 || hour > 17.5 {
            0.22
        } else {
            0.0
        };
        if darkness > 0.0 {
            draw_rectangle(0.0, 0.0, w, h, Color::new(0.02, 0.05, 0.16, darkness));
            // streetlight & window glows (fake additive circles)
            for p in &self.world.props {
                if p.kind != 3 || p.broken {
                    continue;
                }
                if p.x < vx0 || p.x > vx1 || p.y < vy0 || p.y > vy1 {
                    continue;
                }
                let (sx, sy) = self.to_screen(p.x, p.y - 26.0);
                draw_circle(sx, sy, 44.0 * zoom, Color::new(1.0, 0.85, 0.5, 0.08));
                draw_circle(sx, sy, 20.0 * zoom, Color::new(1.0, 0.88, 0.55, 0.13));
            }
        }
        // rain
        if self.weather > 0 {
            let drops = if self.weather == 2 { 130 } else { 80 };
            let speed = if self.weather == 2 { 900.0 } else { 620.0 };
            for i in 0..drops {
                let fx = hash01(99, i as u32 * 2);
                let fy = hash01(99, i as u32 * 2 + 1);
                let x = (fx * w + self.run_time * 120.0) % w;
                let y = (fy * h + self.run_time * speed) % h;
                draw_line(x, y, x - 5.0, y + 16.0, 1.4, Color::new(0.75, 0.9, 1.0, 0.35));
            }
        }
        // aim trajectory (screen space overlay, under HUD)
        if self.aim_active && self.player.in_vehicle.is_none() && self.overlay == Overlay::None {
            self.draw_aim_trajectory(zoom);
        }
    }

    fn draw_aim_trajectory(&self, zoom: f32) {
        let (pxs, pys) = self.to_screen(self.player.x, self.player.y - 18.0);
        let def = self.equipped_def();
        let aim = self.player.aim;
        let reach = (def.range * zoom * self.aim_mag.max(0.25)).min(screen_width() * 0.9);
        match def.kind {
            WeaponKind::Melee | WeaponKind::Improvised => {
                // swing wedge
                let segs = 10;
                for i in 0..segs {
                    let a0 = aim - 0.9 + (i as f32 / segs as f32) * 1.8;
                    let a1 = aim - 0.9 + ((i + 1) as f32 / segs as f32) * 1.8;
                    draw_triangle(
                        vec2(pxs, pys),
                        vec2(pxs + a0.cos() * reach, pys + a0.sin() * reach),
                        vec2(pxs + a1.cos() * reach, pys + a1.sin() * reach),
                        Color::new(1.0, 0.95, 0.6, 0.10),
                    );
                }
            }
            WeaponKind::Throwable | WeaponKind::Explosive => {
                // parabolic dotted arc to landing point
                let total = reach;
                let steps = 16;
                for i in 1..=steps {
                    let t = i as f32 / steps as f32;
                    let lx = pxs + aim.cos() * total * t;
                    let ly = pys + aim.sin() * total * t - (t * 1.0 - t * t) * 46.0 * zoom;
                    draw_circle(lx, ly, 2.6 * zoom, Color::new(1.0, 0.85, 0.4, 0.85));
                }
                let ex = pxs + aim.cos() * total;
                let ey = pys + aim.sin() * total;
                draw_circle_lines(ex, ey, 8.0 * zoom, 2.0, col(0xF2B544));
            }
            _ => {
                // straight fire line + crosshair
                let steps = 18;
                for i in 1..=steps {
                    if i % 2 == 0 {
                        continue;
                    }
                    let t = i as f32 / steps as f32;
                    draw_circle(pxs + aim.cos() * reach * t, pys + aim.sin() * reach * t, 2.2 * zoom, Color::new(1.0, 0.8, 0.35, 0.8));
                }
                let ex = pxs + aim.cos() * reach;
                let ey = pys + aim.sin() * reach;
                draw_circle_lines(ex, ey, 9.0 * zoom, 2.0, col(0xF2B544));
                draw_line(ex - 13.0 * zoom, ey, ex - 5.0 * zoom, ey, 2.0, col(0xF2B544));
                draw_line(ex + 5.0 * zoom, ey, ex + 13.0 * zoom, ey, 2.0, col(0xF2B544));
                draw_line(ex, ey - 13.0 * zoom, ex, ey - 5.0 * zoom, 2.0, col(0xF2B544));
                draw_line(ex, ey + 5.0 * zoom, ex, ey + 13.0 * zoom, 2.0, col(0xF2B544));
            }
        }
    }

    fn draw_station(&self, st: &Station, zoom: f32) {
        let (sx, sy) = self.to_screen(st.x, st.y);
        let u = zoom;
        draw_poly(sx, sy + 4.0 * u, 10, 16.0 * u, 0.0, Color::new(0.0, 0.0, 0.0, 0.3));
        match st.kind {
            0 => {
                // punch bag on frame
                draw_rectangle(sx - 14.0 * u, sy - 34.0 * u, 4.0 * u, 34.0 * u, col(0x39434F));
                draw_rectangle(sx + 10.0 * u, sy - 34.0 * u, 4.0 * u, 34.0 * u, col(0x39434F));
                draw_rectangle(sx - 14.0 * u, sy - 38.0 * u, 28.0 * u, 5.0 * u, col(0x39434F));
                let sway = (self.run_time * 2.0 + st.x * 0.01).sin() * 1.5 * u;
                draw_rectangle(sx - 6.0 * u + sway, sy - 32.0 * u, 12.0 * u, 26.0 * u, col(0xB03A2C));
                draw_rectangle(sx - 6.0 * u + sway, sy - 20.0 * u, 12.0 * u, 4.0 * u, col(0x8A94A4));
            }
            1 => {
                draw_rectangle(sx - 18.0 * u, sy - 22.0 * u, 36.0 * u, 22.0 * u, col(0x2B2F36));
                draw_rectangle(sx - 18.0 * u, sy - 26.0 * u, 36.0 * u, 5.0 * u, col(0x5FA8E8));
                draw_line(sx - 18.0 * u, sy - 16.0 * u, sx + 18.0 * u, sy - 16.0 * u, 2.0 * u, col(0x8A94A4));
            }
            2 => {
                draw_rectangle(sx - 20.0 * u, sy - 4.0 * u, 40.0 * u, 6.0 * u, col(0x5C4A36));
                draw_line(sx - 12.0 * u, sy - 20.0 * u, sx + 12.0 * u, sy - 20.0 * u, 3.0 * u, col(0x8A94A4));
                draw_circle(sx - 14.0 * u, sy - 20.0 * u, 6.0 * u, col(0x23272C));
                draw_circle(sx + 14.0 * u, sy - 20.0 * u, 6.0 * u, col(0x23272C));
            }
            3 => {
                draw_rectangle(sx - 20.0 * u, sy - 34.0 * u, 40.0 * u, 34.0 * u, col(0x6E5136));
                let book_cols = [0xB03A2C, 0x3C6EA8, 0x6FA84F, 0xE8C84A];
                for r in 0..2 {
                    draw_line(sx - 18.0 * u, sy - (20.0 - r as f32 * 16.0) * u, sx + 18.0 * u, sy - (20.0 - r as f32 * 16.0) * u, 2.0 * u, col(0x4A3826));
                    for b in 0..5 {
                        draw_rectangle(sx - 16.0 * u + b as f32 * 8.0 * u, sy - (30.0 - r as f32 * 16.0) * u, 5.0 * u, 11.0 * u, col(book_cols[(b + r) % 4]));
                    }
                }
            }
            _ => {
                draw_rectangle(sx - 18.0 * u, sy - 12.0 * u, 36.0 * u, 5.0 * u, col(0x8A6B45));
                draw_rectangle(sx - 18.0 * u, sy - 20.0 * u, 36.0 * u, 4.0 * u, col(0x9A7A58));
                draw_rectangle(sx - 14.0 * u, sy - 7.0 * u, 5.0 * u, 10.0 * u, col(0x39434F));
                draw_rectangle(sx + 9.0 * u, sy - 7.0 * u, 5.0 * u, 10.0 * u, col(0x39434F));
            }
        }
        if dist(st.x, st.y, self.player.x, self.player.y) < 150.0 {
            txt_c(st.name, sx, sy - 48.0 * u, 12.0 * u.max(0.8), col(0xFFE8A0));
        }
    }
}

impl Game {
    fn draw_building(&self, idx: usize, zoom: f32) {
        let b = &self.world.buildings[idx];
        let (x0, y0) = self.to_screen(b.x, b.y);
        let (x1, y1) = self.to_screen(b.x + b.w, b.y + b.h);
        let bw = x1 - x0;
        let bh = y1 - y0;
        let u = zoom;
        if b.destroyed {
            draw_rectangle(x0, y0, bw, bh, col(0x4A4640));
            for i in 0..14 {
                let fx = hash01(b.seed, i * 3);
                let fy = hash01(b.seed, i * 3 + 1);
                let s = (6.0 + hash01(b.seed, i * 3 + 2) * 16.0) * u;
                draw_rectangle(x0 + fx * (bw - s), y0 + fy * (bh - s), s, s * 0.7, col(if i % 2 == 0 { 0x6E665C } else { 0x5A554E }));
            }
            if bw > 60.0 * u {
                txt_c("DEMOLISHED", x0 + bw * 0.5, y0 + bh * 0.55, 13.0 * u.max(0.8), col_a(0xD8DEE6, 0.7));
            }
            return;
        }
        // shadow
        draw_rectangle(x0 + 10.0 * u, y0 + 12.0 * u, bw, bh, Color::new(0.0, 0.0, 0.0, 0.28));
        // south wall (front face)
        let wall_h = 16.0 * u;
        draw_rectangle(x0, y1 - wall_h, bw, wall_h, col(b.wall));
        draw_rectangle(x0, y1 - wall_h, bw, 3.0 * u, shade(b.wall, 1.25));
        // roof
        draw_rectangle(x0, y0, bw, bh - wall_h, col(b.roof));
        draw_rectangle(x0, y0, bw, 4.0 * u, shade(b.roof, 1.3));
        draw_rectangle_lines(x0 + 3.0 * u, y0 + 3.0 * u, bw - 6.0 * u, bh - wall_h - 6.0 * u, 2.0, shade(b.roof, 0.65));
        // roof details (deterministic from seed)
        for i in 0..3 {
            if hash01(b.seed, i * 7 + 1) > 0.45 {
                let fx = 0.12 + hash01(b.seed, i * 7 + 2) * 0.7;
                let fy = 0.15 + hash01(b.seed, i * 7 + 3) * 0.55;
                let s = (12.0 + hash01(b.seed, i * 7 + 4) * 18.0) * u;
                draw_rectangle(x0 + fx * bw - s * 0.5, y0 + fy * (bh - wall_h) - s * 0.5, s, s * 0.7, col(0x8A94A4));
                draw_rectangle_lines(x0 + fx * bw - s * 0.5, y0 + fy * (bh - wall_h) - s * 0.5, s, s * 0.7, 1.5, col(0x39434F));
            }
        }
        if b.kind == BLD_FACTORY {
            // chimney
            draw_rectangle(x0 + bw * 0.72, y0 + 6.0 * u, 14.0 * u, 22.0 * u, col(0x8A5A44));
            draw_rectangle(x0 + bw * 0.72, y0 + 6.0 * u, 14.0 * u, 5.0 * u, col(0x5C3A28));
        }
        if matches!(b.kind, BLD_VILLA) && hash01(b.seed, 55) > 0.5 {
            // pool in the yard corner of the roof plot
            draw_rectangle(x0 + bw * 0.62, y0 + 8.0 * u, bw * 0.3, (bh - wall_h) * 0.4, col(0x5FB8D8));
            draw_rectangle_lines(x0 + bw * 0.62, y0 + 8.0 * u, bw * 0.3, (bh - wall_h) * 0.4, 2.0, col(0xE8ECF0));
        }
        // windows on south wall
        let night = self.night_now();
        let cols = ((bw / (26.0 * u)).max(1.0) as i32).min(10);
        for cxi in 0..cols {
            let wx = x0 + 8.0 * u + cxi as f32 * (bw - 16.0 * u) / cols.max(1) as f32;
            let lit = hash01(b.seed, 100 + cxi as u32) > 0.4;
            let wc = if night && lit { col(0xF2C84A) } else if lit { col(0x9FC4DE) } else { col(0x22344E) };
            draw_rectangle(wx, y1 - wall_h + 4.0 * u, 9.0 * u, 9.0 * u, wc);
        }
        // shop sign
        if b.kind == BLD_SHOP && bw > 70.0 * u {
            let open = self.shop_open_now(b.shop_type);
            let sign_w = (bw * 0.72).min(190.0);
            let sx = x0 + bw * 0.5 - sign_w * 0.5;
            let sy = y1 - wall_h - 16.0 * u;
            draw_rectangle(sx, sy, sign_w, 15.0 * u, col(b.sign));
            if bw > 110.0 * u {
                let fs = 11.0 * u.max(0.75);
                let label = if open { b.name.clone() } else { format!("{} · CLOSED", b.name) };
                txt_c(&label, x0 + bw * 0.5, sy + 11.5 * u, fs, col(0x14181E));
            }
            draw_circle(sx + sign_w - 8.0 * u, sy - 6.0 * u, 4.0 * u, if open { col(0x6FC96F) } else { col(0xE86A6A) });
        }
        // special building marks
        if b.kind == BLD_SPECIAL && bw > 80.0 * u {
            let fs = 13.0 * u.max(0.8);
            if b.name.contains("HOSPITAL") {
                let cx = x0 + bw * 0.5;
                draw_rectangle(cx - 4.0 * u, y1 - wall_h - 30.0 * u, 8.0 * u, 22.0 * u, col(0xE86A6A));
                draw_rectangle(cx - 11.0 * u, y1 - wall_h - 23.0 * u, 22.0 * u, 8.0 * u, col(0xE86A6A));
            } else if b.name.contains("POLICE") {
                draw_poly(x0 + bw * 0.5, y1 - wall_h - 18.0 * u, 5, 9.0 * u, 0.0, col(0xF2B544));
            }
            txt_c(&b.name, x0 + bw * 0.5, y1 - wall_h - 34.0 * u, fs, col(0xFFE8A0));
        }
        // door
        let door_w = 14.0 * u;
        draw_rectangle(x0 + bw * 0.5 - door_w * 0.5, y1 - wall_h, door_w, wall_h, col(0x2A2118));
        // damage cracks
        let frac = (b.hp / b.max_hp).clamp(0.0, 1.0);
        if frac < 0.75 {
            for i in 0..4 {
                let fx = hash01(b.seed, 300 + i * 5);
                let fy = hash01(b.seed, 301 + i * 5);
                let cx = x0 + fx * bw;
                let cy = y0 + fy * (bh - wall_h);
                draw_line(cx, cy, cx + (hash01(b.seed, 302 + i * 5) - 0.4) * 40.0 * u, cy + (hash01(b.seed, 303 + i * 5)) * 26.0 * u, 2.0, col_a(0x1A1A1A, 0.7));
            }
        }
        if frac < 0.4 {
            draw_rectangle(x0, y0, bw, bh, Color::new(0.1, 0.08, 0.06, 0.35));
        }
        // hp bar when damaged & nearby
        if frac < 0.98 && bw > 50.0 * u && dist(b.cx(), b.cy(), self.player.x, self.player.y) < 420.0 {
            let wbar = bw.min(90.0 * u);
            draw_rectangle(x0 + bw * 0.5 - wbar * 0.5, y0 - 12.0 * u, wbar, 6.0 * u, col(0x14181E));
            draw_rectangle(x0 + bw * 0.5 - wbar * 0.5, y0 - 12.0 * u, wbar * frac, 6.0 * u, col(0xE86A3A));
        }
    }

    fn draw_prop(&self, idx: usize, zoom: f32) {
        let p = &self.world.props[idx];
        let (sx, sy) = self.to_screen(p.x, p.y);
        let u = zoom;
        draw_poly(sx, sy + 3.0 * u, 10, p.radius() * 0.85 * u, 0.0, Color::new(0.0, 0.0, 0.0, 0.28));
        if p.broken {
            // debris stub
            draw_rectangle(sx - 8.0 * u, sy - 3.0 * u, 16.0 * u, 5.0 * u, col(0x6E665C));
            draw_rectangle(sx - 3.0 * u, sy - 6.0 * u, 7.0 * u, 4.0 * u, col(0x5A554E));
            return;
        }
        match p.kind {
            0 => {
                // crate
                draw_rectangle(sx - 11.0 * u, sy - 16.0 * u, 22.0 * u, 18.0 * u, col(0xA87C50));
                draw_line(sx - 11.0 * u, sy - 16.0 * u, sx + 11.0 * u, sy + 2.0 * u, 2.5 * u, col(0x7A5A38));
                draw_line(sx + 11.0 * u, sy - 16.0 * u, sx - 11.0 * u, sy + 2.0 * u, 2.5 * u, col(0x7A5A38));
                draw_rectangle(sx - 11.0 * u, sy - 16.0 * u, 22.0 * u, 4.0 * u, col(0xC89862));
            }
            1 => {
                draw_rectangle(sx - 9.0 * u, sy - 18.0 * u, 18.0 * u, 19.0 * u, col(0x5A6E7A));
                draw_rectangle(sx - 11.0 * u, sy - 21.0 * u, 22.0 * u, 5.0 * u, col(0x7A8E9E));
                draw_line(sx - 9.0 * u, sy - 12.0 * u, sx + 9.0 * u, sy - 12.0 * u, 2.0 * u, col(0x39434F));
                if p.cooldown > 0.0 {
                    draw_circle(sx, sy - 26.0 * u, 3.0 * u, col(0x8A94A4));
                }
            }
            2 => {
                draw_rectangle(sx - 24.0 * u, sy - 20.0 * u, 48.0 * u, 24.0 * u, col(0x3E6E4E));
                draw_rectangle(sx - 24.0 * u, sy - 24.0 * u, 48.0 * u, 6.0 * u, col(0x548C66));
                draw_line(sx - 24.0 * u, sy - 14.0 * u, sx + 24.0 * u, sy - 14.0 * u, 2.5 * u, col(0x2A4A36));
                draw_circle(sx - 16.0 * u, sy + 5.0 * u, 4.0 * u, col(0x23272C));
                draw_circle(sx + 16.0 * u, sy + 5.0 * u, 4.0 * u, col(0x23272C));
            }
            3 => {
                // lamp post
                draw_line(sx, sy, sx, sy - 34.0 * u, 3.5 * u, col(0x39434F));
                draw_circle(sx, sy - 37.0 * u, 5.5 * u, if self.night_now() { col(0xFFE8A0) } else { col(0xC9D2DC) });
                if self.night_now() {
                    // warm cone glow hint
                    draw_triangle(vec2(sx, sy - 32.0 * u), vec2(sx - 16.0 * u, sy), vec2(sx + 16.0 * u, sy), Color::new(1.0, 0.9, 0.55, 0.10));
                }
            }
            4 => {
                draw_rectangle(sx - 4.0 * u, sy - 12.0 * u, 8.0 * u, 13.0 * u, col(0xC23C3C));
                draw_circle(sx, sy - 14.0 * u, 4.5 * u, col(0xE86A6A));
                draw_rectangle(sx - 6.0 * u, sy - 4.0 * u, 12.0 * u, 3.0 * u, col(0x8A94A4));
            }
            5 => {
                draw_rectangle(sx - 16.0 * u, sy - 10.0 * u, 32.0 * u, 8.0 * u, col(0xE8ECF0));
                for k in 0..3 {
                    draw_rectangle(sx - 16.0 * u + k as f32 * 11.0 * u, sy - 10.0 * u, 6.0 * u, 8.0 * u, col(0xE87E30));
                }
                draw_rectangle(sx - 12.0 * u, sy - 2.0 * u, 4.0 * u, 6.0 * u, col(0x39434F));
                draw_rectangle(sx + 8.0 * u, sy - 2.0 * u, 4.0 * u, 6.0 * u, col(0x39434F));
            }
            6 => {
                draw_triangle(vec2(sx, sy - 16.0 * u), vec2(sx - 8.0 * u, sy + 2.0 * u), vec2(sx + 8.0 * u, sy + 2.0 * u), col(0xE87830));
                draw_rectangle(sx - 5.0 * u, sy - 9.0 * u, 10.0 * u, 3.0 * u, col(0xE8ECF0));
            }
            7 => {
                draw_rectangle(sx - 8.0 * u, sy - 14.0 * u, 16.0 * u, 4.0 * u, col(0x7A8898));
                draw_rectangle(sx - 8.0 * u, sy - 24.0 * u, 16.0 * u, 8.0 * u, col(0x8A9AB0));
                draw_line(sx - 6.0 * u, sy - 10.0 * u, sx - 6.0 * u, sy + 2.0 * u, 2.5 * u, col(0x4A5564));
                draw_line(sx + 6.0 * u, sy - 10.0 * u, sx + 6.0 * u, sy + 2.0 * u, 2.5 * u, col(0x4A5564));
            }
            8 => {
                // explosive gas tank
                draw_rectangle(sx - 8.0 * u, sy - 22.0 * u, 16.0 * u, 24.0 * u, col(0xC23C3C));
                draw_circle(sx, sy - 22.0 * u, 8.0 * u, col(0xD84A4A));
                draw_rectangle(sx - 8.0 * u, sy - 13.0 * u, 16.0 * u, 4.0 * u, col(0xF2C84A));
                draw_rectangle(sx - 3.0 * u, sy - 30.0 * u, 6.0 * u, 6.0 * u, col(0x8A94A4));
            }
            9 => {
                draw_rectangle(sx - 2.5 * u, sy - 14.0 * u, 5.0 * u, 15.0 * u, col(0x6E5136));
                let sway = (self.run_time * 0.8 + p.seed as f32) .sin() * 1.2 * u;
                for (ox, oy, r) in [(0.0, -26.0, 15.0), (-9.0, -18.0, 11.0), (9.0, -19.0, 11.0), (0.0, -32.0, 10.0)] {
                    draw_circle(sx + ox * u + sway, sy + oy * u, r * u, col(0x3E7A3A));
                }
                draw_circle(sx - 3.0 * u + sway, sy - 30.0 * u, 6.0 * u, col(0x548C4E));
            }
            10 => {
                draw_rectangle(sx - 16.0 * u, sy - 10.0 * u, 32.0 * u, 4.0 * u, col(0x8A6B45));
                draw_rectangle(sx - 16.0 * u, sy - 17.0 * u, 32.0 * u, 4.0 * u, col(0x9A7A58));
                draw_rectangle(sx - 12.0 * u, sy - 6.0 * u, 4.0 * u, 8.0 * u, col(0x39434F));
                draw_rectangle(sx + 8.0 * u, sy - 6.0 * u, 4.0 * u, 8.0 * u, col(0x39434F));
            }
            11 => {
                // shipping container
                let cc = [0xC2544A, 0x3C6EA8, 0x6FA84F, 0xC97B3C][(p.seed % 4) as usize];
                draw_rectangle(sx - 34.0 * u, sy - 20.0 * u, 68.0 * u, 24.0 * u, col(cc));
                draw_rectangle(sx - 34.0 * u, sy - 20.0 * u, 68.0 * u, 5.0 * u, shade(cc, 1.25));
                for k in 0..6 {
                    draw_line(sx - 28.0 * u + k as f32 * 11.0 * u, sy - 18.0 * u, sx - 28.0 * u + k as f32 * 11.0 * u, sy + 2.0 * u, 2.0 * u, shade(cc, 0.75));
                }
            }
            12 => {
                draw_rectangle(sx - 8.0 * u, sy - 16.0 * u, 16.0 * u, 18.0 * u, col(0x3C6EA8));
                draw_line(sx - 8.0 * u, sy - 10.0 * u, sx + 8.0 * u, sy - 10.0 * u, 2.5 * u, col(0x2A4E7A));
                draw_line(sx - 8.0 * u, sy - 4.0 * u, sx + 8.0 * u, sy - 4.0 * u, 2.5 * u, col(0x2A4E7A));
            }
            13 => {
                // statue on pedestal
                draw_rectangle(sx - 15.0 * u, sy - 8.0 * u, 30.0 * u, 10.0 * u, col(0x9AA6B4));
                draw_rectangle(sx - 10.0 * u, sy - 14.0 * u, 20.0 * u, 6.0 * u, col(0xB8C2CE));
                draw_line(sx, sy - 14.0 * u, sx, sy - 30.0 * u, 7.0 * u, col(0xC9B89A));
                draw_circle(sx, sy - 35.0 * u, 5.0 * u, col(0xC9B89A));
                draw_line(sx, sy - 28.0 * u, sx + 12.0 * u, sy - 34.0 * u, 4.0 * u, col(0xC9B89A));
            }
            14 => {
                draw_circle(sx, sy - 6.0 * u, 10.0 * u, col(0x23272C));
                draw_circle(sx, sy - 6.0 * u, 5.0 * u, col(0x39434F));
                draw_circle(sx, sy - 17.0 * u, 8.0 * u, col(0x2B2F36));
                draw_circle(sx, sy - 17.0 * u, 3.5 * u, col(0x4A5564));
            }
            15 => {
                // sign post
                draw_line(sx, sy, sx, sy - 26.0 * u, 3.0 * u, col(0x8A94A4));
                draw_rectangle(sx - 11.0 * u, sy - 34.0 * u, 22.0 * u, 10.0 * u, col(0xC23C3C));
                draw_rectangle(sx - 8.0 * u, sy - 31.0 * u, 16.0 * u, 4.0 * u, col(0xE8ECF0));
            }
            16 => {
                draw_rectangle(sx - 5.0 * u, sy - 13.0 * u, 10.0 * u, 15.0 * u, col(0xC23C3C));
                draw_rectangle(sx - 2.0 * u, sy - 17.0 * u, 4.0 * u, 5.0 * u, col(0x23272C));
                draw_line(sx - 5.0 * u, sy - 6.0 * u, sx + 5.0 * u, sy - 6.0 * u, 2.0 * u, col(0xE8ECF0));
            }
            _ => {
                draw_rectangle(sx - 8.0 * u, sy - 10.0 * u, 16.0 * u, 12.0 * u, col(0x8A94A4));
            }
        }
        // damage if cracked
        let frac = (p.hp / p.max_hp).clamp(0.0, 1.0);
        if frac < 0.6 && !p.broken && p.radius() > 11.0 {
            draw_line(sx - 6.0 * u, sy - 14.0 * u, sx + 2.0 * u, sy - 6.0 * u, 2.0, col_a(0x14181E, 0.8));
            draw_line(sx + 2.0 * u, sy - 6.0 * u, sx - 3.0 * u, sy + 1.0 * u, 2.0, col_a(0x14181E, 0.8));
        }
    }

    fn local_quad(&self, cx: f32, cy: f32, ang: f32, lx: f32, ly: f32, w: f32, h: f32, c: Color) {
        let cos = ang.cos();
        let sin = ang.sin();
        let pts = [
            (lx, ly), (lx + w, ly), (lx + w, ly + h), (lx, ly + h),
        ];
        let mut vs = Vec::new();
        for (px2, py2) in pts {
            vs.push(vec2(cx + px2 * cos - py2 * sin, cy + px2 * sin + py2 * cos));
        }
        draw_triangle(vs[0], vs[1], vs[2], c);
        draw_triangle(vs[0], vs[2], vs[3], c);
    }

    fn draw_vehicle(&self, idx: usize, zoom: f32) {
        let v = &self.vehicles[idx];
        let (sx, sy) = self.to_screen(v.x, v.y);
        let u = zoom;
        let (len, wid) = vehicle_dims(v.kind);
        let l = len * u;
        let wd = wid * u;
        // shadow
        self.local_quad(sx + 4.0 * u, sy + 5.0 * u, v.angle, -l * 0.5, -wd * 0.5, l, wd, Color::new(0.0, 0.0, 0.0, 0.3));
        let body = if v.wrecked { col(0x2B2B2B) } else { col(v.color) };
        // wheels
        for (lx, ly) in [(-l * 0.34, -wd * 0.55), (l * 0.24, -wd * 0.55), (-l * 0.34, wd * 0.42), (l * 0.24, wd * 0.42)] {
            self.local_quad(sx, sy, v.angle, lx, ly, l * 0.16, wd * 0.16, col(0x14181E));
        }
        // body
        self.local_quad(sx, sy, v.angle, -l * 0.5, -wd * 0.5, l, wd, body);
        self.local_quad(sx, sy, v.angle, -l * 0.5, -wd * 0.5, l, wd * 0.3, shade(v.color, if v.wrecked { 0.6 } else { 1.2 }));
        match v.kind {
            5 => {
                // police: white doors band + light bar
                self.local_quad(sx, sy, v.angle, -l * 0.12, -wd * 0.5, l * 0.3, wd, col(0xE8ECF0));
                let flash = (self.run_time * 5.0) % 2.0 < 1.0;
                self.local_quad(sx, sy, v.angle, -l * 0.08, -wd * 0.12, l * 0.09, wd * 0.24, col(if flash { 0xF23C3C } else { 0x7A1E1E }));
                self.local_quad(sx, sy, v.angle, l * 0.01, -wd * 0.12, l * 0.09, wd * 0.24, col(if flash { 0x1E3A7A } else { 0x3C8AF2 }));
                if self.night_now() {
                    draw_circle(sx, sy, wd * 0.8, Color::new(if flash { 1.0 } else { 0.3 }, 0.2, if flash { 0.3 } else { 1.0 }, 0.10));
                }
            }
            1 => {
                self.local_quad(sx, sy, v.angle, -l * 0.05, -wd * 0.16, l * 0.12, wd * 0.32, col(0xF2C84A));
            }
            4 => {
                // armored plating
                self.local_quad(sx, sy, v.angle, -l * 0.42, -wd * 0.44, l * 0.84, wd * 0.18, col(0x4A5564));
                self.local_quad(sx, sy, v.angle, -l * 0.42, wd * 0.26, l * 0.84, wd * 0.18, col(0x4A5564));
                self.local_quad(sx, sy, v.angle, -l * 0.2, -wd * 0.28, l * 0.24, wd * 0.56, col(0x39434F));
            }
            6 => {
                // cargo box
                self.local_quad(sx, sy, v.angle, -l * 0.48, -wd * 0.52, l * 0.52, wd * 1.04, col(0xC9D2DC));
                self.local_quad(sx, sy, v.angle, -l * 0.48, -wd * 0.1, l * 0.52, wd * 0.2, col(0xC2544A));
            }
            7 => {
                // motorcycle slim body
                self.local_quad(sx, sy, v.angle, -l * 0.3, -wd * 0.3, l * 0.55, wd * 0.6, col(v.color));
            }
            _ => {}
        }
        // cabin / windows
        if v.kind != 6 && v.kind != 7 {
            let cab_x = if v.kind == 3 || v.kind == 4 { -l * 0.32 } else { -l * 0.18 };
            let cab_w = if v.kind == 3 || v.kind == 4 { l * 0.3 } else { l * 0.34 };
            self.local_quad(sx, sy, v.angle, cab_x, -wd * 0.36, cab_w, wd * 0.72, col(0x22344E));
            self.local_quad(sx, sy, v.angle, cab_x + cab_w - l * 0.05, -wd * 0.36, l * 0.05, wd * 0.72, col(0x9FC4DE));
        }
        if v.kind == 7 {
            self.local_quad(sx, sy, v.angle, l * 0.12, -wd * 0.3, l * 0.18, wd * 0.6, col(0x22344E));
        }
        // headlights at night
        if self.night_now() && !v.wrecked {
            let hx = sx + v.angle.cos() * l * 0.5;
            let hy = sy + v.angle.sin() * l * 0.5;
            draw_triangle(
                vec2(hx, hy),
                vec2(hx + v.angle.cos() * 66.0 * u - v.angle.sin() * 20.0 * u, hy + v.angle.sin() * 66.0 * u + v.angle.cos() * 20.0 * u),
                vec2(hx + v.angle.cos() * 66.0 * u + v.angle.sin() * 20.0 * u, hy + v.angle.sin() * 66.0 * u - v.angle.cos() * 20.0 * u),
                Color::new(1.0, 0.9, 0.55, 0.10),
            );
        }
        // damage dents
        let frac = (v.hp / v.max_hp).clamp(0.0, 1.0);
        if frac < 0.65 && !v.wrecked {
            self.local_quad(sx, sy, v.angle, -l * 0.1, -wd * 0.3, l * 0.16, wd * 0.24, col_a(0x14181E, 0.55));
        }
        // driver (npc or player) sitting in the vehicle
        let mut driver_app: Option<Appearance> = None;
        if self.player.in_vehicle == Some(idx) {
            driver_app = Some(self.player.appearance.clone());
        } else if v.driver_npc >= 0 {
            if let Some(ni) = self.npc_index_by_id(v.driver_npc as u32) {
                driver_app = Some(self.npcs[ni].appearance.clone());
            }
        }
        if let Some(app) = driver_app {
            let back = 8.0 * u;
            let dp = DrawParams { driving: true, aim_angle: v.angle, ..Default::default() };
            draw_character(sx - v.angle.cos() * back, sy - v.angle.sin() * back + 10.0 * u, 0.82 * u, &app, v.angle, 0.0, false, &dp);
        }
        // name when close (player on foot)
        if self.player.in_vehicle.is_none() && dist(v.x, v.y, self.player.x, self.player.y) < 130.0 {
            let nm = vehicle_name(v.kind);
            let label = if v.wrecked { format!("{} (WRECKED)", nm) } else { nm.to_string() };
            txt_c(&label, sx, sy - wd * 0.5 - 30.0 * u, 12.0 * u.max(0.8), col(0xE8F2FA));
            if frac < 0.99 {
                let wbar = l.min(70.0 * u);
                draw_rectangle(sx - wbar * 0.5, sy - wd * 0.5 - 24.0 * u, wbar, 5.0 * u, col(0x14181E));
                draw_rectangle(sx - wbar * 0.5, sy - wd * 0.5 - 24.0 * u, wbar * frac, 5.0 * u, col(if frac > 0.35 { 0x6FC96F } else { 0xE86A3A }));
            }
        }
    }

    fn npc_draw_params(&self, n: &Npc) -> DrawParams {
        let wdef = &WEAPONS[n.weapon];
        let atk = if n.attack_cd > WEAPONS[n.weapon].cooldown - 0.18 { 0.3 } else { -1.0 };
        DrawParams {
            aim_angle: if n.state == 2 || n.state == 3 { n.aim } else { n.angle },
            attack_t: if n.state == 2 { atk } else { -1.0 },
            hurt_flash: (n.hurt_t * 3.0).clamp(0.0, 1.0),
            driving: false,
            dead: n.state == 4,
            crouch: false,
            weapon_color: wdef.color,
            has_weapon: wdef.name != "Fists",
            gun: matches!(wdef.kind, WeaponKind::Firearm | WeaponKind::Chaos),
        }
    }

    fn draw_npc(&self, idx: usize, zoom: f32) {
        let n = &self.npcs[idx];
        let (sx, sy) = self.to_screen(n.x, n.y);
        if sx < -70.0 || sx > screen_width() + 70.0 || sy < -90.0 || sy > screen_height() + 70.0 {
            return;
        }
        let u = zoom;
        let p = self.npc_draw_params(n);
        let facing = if n.state == 2 || n.state == 3 { n.aim } else { n.angle };
        draw_character(sx, sy, 1.0 * u, &n.appearance, facing, n.walk_phase, n.moving, &p);
        if n.state == 4 {
            return;
        }
        let pd = dist(n.x, n.y, self.player.x, self.player.y);
        // faction / role markers
        let marker_y = sy - 62.0 * u;
        match n.role {
            ROLE_GANGSTER => {
                let c = if n.faction == 1 { col(0xE86A6A) } else { col(0x6FA8E8) };
                draw_triangle(vec2(sx, marker_y + 6.0 * u), vec2(sx - 5.0 * u, marker_y - 3.0 * u), vec2(sx + 5.0 * u, marker_y - 3.0 * u), c);
            }
            ROLE_POLICE => {
                draw_poly(sx, marker_y, 5, 5.5 * u, 0.0, col(0xF2B544));
            }
            ROLE_LUNATIC => {
                draw_circle(sx, marker_y, 8.0 * u, col(0xF2F4F6));
                txt_c("!", sx, marker_y + 5.0 * u, 13.0 * u, col(0xC23C3C));
            }
            ROLE_HUNTER => {
                draw_circle(sx, marker_y, 7.0 * u, col(0x23272C));
                txt_c("?", sx, marker_y + 4.0 * u, 11.0 * u, col(0xF2B544));
            }
            _ => {}
        }
        if n.state == 6 {
            txt_c("CALLING...", sx, sy - 58.0 * u, 11.0 * u.max(0.8), col(0xFFE8A0));
        }
        if pd < 280.0 || n.hp < n.max_hp {
            let fs = 11.0 * u.max(0.75);
            txt_c(&n.name, sx, sy - 52.0 * u, fs, col(0xE8F2FA));
            if n.hp < n.max_hp {
                let wbar = 36.0 * u;
                draw_rectangle(sx - wbar * 0.5, sy - 48.0 * u, wbar, 4.5 * u, col(0x14181E));
                draw_rectangle(sx - wbar * 0.5, sy - 48.0 * u, wbar * (n.hp / n.max_hp).clamp(0.0, 1.0), 4.5 * u, col(0xE86A6A));
            }
        }
    }

    fn draw_player_char(&self, zoom: f32) {
        let p0 = &self.player;
        let (sx, sy) = self.to_screen(p0.x, p0.y);
        let u = zoom;
        // selection ring
        draw_poly(sx, sy + 2.0 * u, 12, 15.0 * u, 0.0, Color::new(0.45, 0.85, 1.0, 0.5));
        let w = &p0.weapons[p0.equipped.min(p0.weapons.len() - 1)];
        let wdef = &WEAPONS[w.def];
        let dp = DrawParams {
            aim_angle: p0.aim,
            attack_t: p0.attack_t,
            hurt_flash: (p0.hurt_t * 2.6).clamp(0.0, 1.0),
            driving: false,
            dead: false,
            crouch: p0.crouch || p0.dodge_t > 0.0,
            weapon_color: wdef.color,
            has_weapon: wdef.name != "Fists",
            gun: matches!(wdef.kind, WeaponKind::Firearm | WeaponKind::Chaos),
        };
        let mut app = p0.appearance.clone();
        if p0.dirty > 0.55 {
            app.blood_dirt = true;
        }
        draw_character(sx, sy, 1.05 * u, &app, p0.angle, p0.walk_phase, p0.moving, &dp);
        // aim direction tick
        let ta = p0.aim;
        let tx2 = sx + ta.cos() * 22.0 * u;
        let ty2 = sy - 14.0 * u + ta.sin() * 22.0 * u;
        draw_triangle(
            vec2(tx2 + ta.cos() * 6.0 * u, ty2 + ta.sin() * 6.0 * u),
            vec2(tx2 - ta.perp().cos() * 4.0 * u, ty2 - ta.perp().sin() * 4.0 * u),
            vec2(tx2 + ta.perp().cos() * 4.0 * u, ty2 + ta.perp().sin() * 4.0 * u),
            col(0xF2B544),
        );
        if p0.reload_t > 0.0 {
            txt_c("RELOADING...", sx, sy - 64.0 * u, 12.0 * u.max(0.8), col(0xFFE8A0));
        }
    }

    fn draw_loot(&self, l: &LootDrop, zoom: f32) {
        let (sx, sy) = self.to_screen(l.x, l.y);
        let u = zoom;
        let bob = (l.bob * 3.0).sin() * 2.0 * u;
        draw_poly(sx, sy, 10, 10.0 * u, 0.0, Color::new(0.0, 0.0, 0.0, 0.3));
        match &l.kind {
            LootKind::Cash(_) => {
                draw_rectangle(sx - 9.0 * u, sy - 12.0 * u + bob, 18.0 * u, 10.0 * u, col(0x6FA84F));
                draw_rectangle_lines(sx - 9.0 * u, sy - 12.0 * u + bob, 18.0 * u, 10.0 * u, 1.5, col(0x2A4A2A));
                txt_c("$", sx, sy - 4.0 * u + bob, 11.0 * u.max(0.8), col(0xE8F2FA));
            }
            LootKind::Item(id, _) => {
                let def = &ITEMS[item_by_id(id)];
                let c = match def.kind {
                    ItemKind::Med => col(0xF4F1EA),
                    ItemKind::Food => col(0xF2A03C),
                    ItemKind::Drink => col(0x5FA8D8),
                    ItemKind::Material => col(0xC9A86A),
                    ItemKind::Ammo => col(0x8A94A4),
                    ItemKind::Book => col(0x8E5FA8),
                    ItemKind::Valuable => col(0xF2C84A),
                    ItemKind::Tool => col(0x6FA8E8),
                };
                draw_rectangle(sx - 7.0 * u, sy - 14.0 * u + bob, 14.0 * u, 14.0 * u, c);
                draw_rectangle_lines(sx - 7.0 * u, sy - 14.0 * u + bob, 14.0 * u, 14.0 * u, 1.5, col(0x14181E));
                if def.kind == ItemKind::Med {
                    draw_rectangle(sx - 1.8 * u, sy - 11.0 * u + bob, 3.6 * u, 8.0 * u, col(0xC23C3C));
                    draw_rectangle(sx - 4.0 * u, sy - 8.8 * u + bob, 8.0 * u, 3.6 * u, col(0xC23C3C));
                }
            }
            LootKind::Weapon(def) => {
                let wd = &WEAPONS[*def];
                let glow = 10.0 * u * (1.0 + (l.bob * 4.0).sin() * 0.15);
                draw_poly(sx, sy - 8.0 * u + bob, 6, glow, l.bob, col_a(wd.rarity.color(), 0.35));
                if matches!(wd.kind, WeaponKind::Firearm | WeaponKind::Chaos) {
                    draw_line(sx - 9.0 * u, sy - 6.0 * u + bob, sx + 10.0 * u, sy - 12.0 * u + bob, 4.0 * u, col(wd.color));
                } else {
                    draw_line(sx - 8.0 * u, sy - 13.0 * u + bob, sx + 9.0 * u, sy - 4.0 * u + bob, 3.5 * u, col(wd.color));
                }
            }
            LootKind::Nothing => {}
        }
        if dist(l.x, l.y, self.player.x, self.player.y) < 110.0 {
            let label = match &l.kind {
                LootKind::Cash(n) => format!("${}", n),
                LootKind::Item(id, q) => if *q > 1 { format!("{} x{}", ITEMS[item_by_id(id)].name, q) } else { ITEMS[item_by_id(id)].name.to_string() },
                LootKind::Weapon(d) => WEAPONS[*d].name.to_string(),
                LootKind::Nothing => String::new(),
            };
            if !label.is_empty() {
                let fs = 11.0 * u.max(0.75);
                let tw2 = tw_est(&label, fs) + 10.0;
                draw_rectangle(sx - tw2 * 0.5, sy - 34.0 * u, tw2, 16.0 * u.max(0.8), Color::new(0.05, 0.08, 0.12, 0.75));
                txt_c(&label, sx, sy - 34.0 * u + 12.0 * u.max(0.8), fs, col(0xFFE8A0));
            }
        }
    }
}

// angle helper used by the player aim tick
trait Perp {
    fn perp(&self) -> f32;
}
impl Perp for f32 {
    fn perp(&self) -> f32 {
        self + std::f32::consts::FRAC_PI_2
    }
}

// ------------------------------------------------------------------ HUD
fn draw_star(cx: f32, cy: f32, r: f32, c: Color) {
    let mut pts = Vec::new();
    for i in 0..10 {
        let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
        let rr = if i % 2 == 0 { r } else { r * 0.45 };
        pts.push(vec2(cx + a.cos() * rr, cy + a.sin() * rr));
    }
    for i in 1..9 {
        draw_triangle(pts[0], pts[i], pts[i + 1], c);
    }
}

impl Game {
    fn draw_hud(&mut self) {
        let (w, h) = (screen_width(), screen_height());
        let us = (w / 1280.0).min(h / 720.0).clamp(0.55, 1.5).max(0.75);
        let ink = col(0xE8F2FA);
        let p = &self.player;

        // ---- top-left bars
        let bx = 16.0 * us;
        let by = 14.0 * us;
        let bw2 = 230.0 * us;
        let bh2 = 20.0 * us;
        // heart icon
        draw_circle(bx + 8.0 * us, by + 7.0 * us, 6.0 * us, col(0xF27A8A));
        draw_circle(bx + 16.0 * us, by + 7.0 * us, 6.0 * us, col(0xF27A8A));
        draw_triangle(vec2(bx + 3.0 * us, by + 10.0 * us), vec2(bx + 21.0 * us, by + 10.0 * us), vec2(bx + 12.0 * us, by + 22.0 * us), col(0xF27A8A));
        draw_rectangle(bx + 28.0 * us, by, bw2, bh2, Color::new(0.05, 0.08, 0.12, 0.78));
        draw_rectangle(bx + 28.0 * us, by + 2.0, bw2 * (p.hp / p.max_hp).clamp(0.0, 1.0), bh2 - 4.0, col(0xE86A7A));
        draw_rectangle(bx + 28.0 * us, by + 2.0, bw2 * (p.hp / p.max_hp).clamp(0.0, 1.0), (bh2 - 4.0) * 0.4, Color::new(1.0, 1.0, 1.0, 0.25));
        draw_rectangle_lines(bx + 28.0 * us, by, bw2, bh2, 1.8, col(0x9FC4DE));
        panel_rect(bx + 28.0 * us + bw2 + 8.0 * us, by, 44.0 * us, bh2, col_a(0x1E3448, 0.9), col(0x8FB8D8));
        txt_c("HP", bx + 28.0 * us + bw2 + 8.0 * us + 22.0 * us, by + bh2 * 0.72, 12.0 * us, ink);
        // stamina
        let sy2 = by + bh2 + 8.0 * us;
        draw_triangle(vec2(bx + 14.0 * us, sy2), vec2(bx + 4.0 * us, sy2 + 12.0 * us), vec2(bx + 12.0 * us, sy2 + 12.0 * us), col(0xF2D24A));
        draw_triangle(vec2(bx + 12.0 * us, sy2 + 10.0 * us), vec2(bx + 20.0 * us, sy2 + 20.0 * us), vec2(bx + 12.0 * us, sy2 + 20.0 * us), col(0xF2D24A));
        draw_rectangle(bx + 28.0 * us, sy2, bw2, bh2, Color::new(0.05, 0.08, 0.12, 0.78));
        draw_rectangle(bx + 28.0 * us, sy2 + 2.0, bw2 * (p.stamina / 100.0).clamp(0.0, 1.0), bh2 - 4.0, col(0xA8D85F));
        draw_rectangle_lines(bx + 28.0 * us, sy2, bw2, bh2, 1.8, col(0x9FC4DE));
        panel_rect(bx + 28.0 * us + bw2 + 8.0 * us, sy2, 86.0 * us, bh2, col_a(0x1E3448, 0.9), col(0x8FB8D8));
        txt_c("STAMINA", bx + 28.0 * us + bw2 + 8.0 * us + 43.0 * us, sy2 + bh2 * 0.72, 11.0 * us, ink);
        // wanted stars
        let wy = sy2 + bh2 + 10.0 * us;
        let stars = p.wanted;
        for i in 0..5 {
            let filled = stars >= i as f32 + 0.75;
            let half = stars >= i as f32 + 0.3 && !filled;
            let c = if filled { col(0xF2C84A) } else if half { col_a(0xF2C84A, 0.55) } else { col_a(0x8A94A4, 0.5) };
            draw_star(bx + 14.0 * us + i as f32 * 30.0 * us, wy + 10.0 * us, 12.0 * us, c);
        }
        panel_rect(bx + 28.0 * us + bw2 * 0.62, wy - 2.0, 76.0 * us, bh2, col_a(0x1E3448, 0.9), col(0x8FB8D8));
        txt_c("WANTED", bx + 28.0 * us + bw2 * 0.62 + 38.0 * us, wy + bh2 * 0.55, 11.0 * us, ink);
        // cash
        let cy2 = wy + bh2 + 8.0 * us;
        let cash_txt = format!("${}", p.cash);
        draw_rectangle(bx, cy2, tw_est(&cash_txt, 17.0 * us) + 40.0 * us, 26.0 * us, Color::new(0.05, 0.08, 0.12, 0.78));
        draw_rectangle_lines(bx, cy2, tw_est(&cash_txt, 17.0 * us) + 40.0 * us, 26.0 * us, 1.8, col(0xC9A84B));
        txt("$", bx + 10.0 * us, cy2 + 19.0 * us, 17.0 * us, col(0xF2C84A));
        txt(&cash_txt[1..], bx + 24.0 * us, cy2 + 19.0 * us, 17.0 * us, col(0xFFE8A0));
        // buffs row
        if !p.buffs.is_empty() {
            let mut fx = bx + tw_est(&cash_txt, 17.0 * us) + 52.0 * us;
            for (st, amt, t) in p.buffs.clone() {
                let label = format!("+{} {} {:.0}s", amt as i32, STAT_NAMES[st].to_uppercase(), t);
                let lw = tw_est(&label, 11.0 * us) + 12.0;
                draw_rectangle(fx, cy2, lw, 26.0 * us, Color::new(0.08, 0.18, 0.10, 0.8));
                draw_rectangle_lines(fx, cy2, lw, 26.0 * us, 1.5, col(0x6FC96F));
                txt_c(&label, fx + lw * 0.5, cy2 + 18.0 * us, 11.0 * us, col(0xBFF2C8));
                fx += lw + 8.0;
            }
        }
        // bag quick button
        let bag_r = (bx, cy2 + 34.0 * us, 92.0 * us, 30.0 * us);
        if self.btn(bag_r.0, bag_r.1, bag_r.2, bag_r.3, "BAG [I]", false, false) {
            self.overlay = Overlay::Bag;
        }

        // ---- toasts
        let mut ty = by + 3.0 * (bh2 + 30.0 * us);
        for (msg, t) in self.toasts.clone() {
            let a = (t / 1.2).clamp(0.0, 1.0);
            let tw3 = tw_est(&msg, 14.0 * us) + 20.0;
            draw_rectangle(bx, ty, tw3, 28.0 * us, Color::new(0.05, 0.10, 0.16, 0.85 * a));
            draw_rectangle_lines(bx, ty, tw3, 28.0 * us, 1.5, col_a(0x8FB8D8, a));
            txt(msg.as_str(), bx + 10.0, ty + 19.0 * us, 14.0 * us, col_a(0xE8F2FA, a));
            ty += 34.0 * us;
        }

        // ---- pause button
        if self.round_btn(w - 36.0 * us, 36.0 * us, 25.0 * us, TX_PAUSE, "II") {
            self.overlay = Overlay::Pause;
        }
        // ---- minimap
        self.draw_minimap(us);
        // ---- objective / banner (top center)
        self.draw_objective(us);
        // ---- combo
        if self.player.combo >= 3 {
            let pulse = 1.0 + (self.combo_t * 8.0).sin() * 0.06;
            let fs = 27.0 * us * pulse;
            txt_c(&format!("x{} COMBO!", self.player.combo), w * 0.5, h * 0.30, fs, col(0xF2B544));
        }
        // ---- tutorial hints early on
        if self.run_time < 30.0 && self.overlay == Overlay::None {
            let hints = [
                "LEFT STICK: MOVE · RIGHT STICK: DRAG TO AIM, RELEASE TO FIRE",
                "TAP INTERACT near cars, shops, trash & people",
                "GRAB GUNS, raid shops, outrun your WANTED stars!",
                "Find the GYM in the park to train STR / AGI / END",
            ];
            let idx = ((self.run_time / 7.0) as usize).min(3);
            let msg = hints[idx];
            let tw4 = tw_est(msg, 13.0 * us) + 24.0;
            let hy = h - 150.0 * us;
            draw_rectangle(w * 0.5 - tw4 * 0.5, hy, tw4, 26.0 * us, Color::new(0.05, 0.10, 0.16, 0.82));
            draw_rectangle_lines(w * 0.5 - tw4 * 0.5, hy, tw4, 26.0 * us, 1.5, col(0x8FB8D8));
            txt_c(msg, w * 0.5, hy + 18.0 * us, 13.0 * us, ink);
        }
        // low HP vignette
        let hpf = self.player.hp / self.player.max_hp;
        if hpf < 0.3 {
            let a = 0.20 + 0.12 * (self.run_time * 5.0).sin();
            draw_rectangle_lines(4.0, 4.0, w - 8.0, h - 8.0, 10.0, Color::new(0.85, 0.15, 0.15, a.max(0.05)));
        }

        // ---- weapon slots bottom center
        self.draw_weapon_slots(us);
        // ---- touch controls
        self.draw_touch_controls(us);
        // ---- weapon/ammo readout bottom-right above stick
        let wdef = self.equipped_def().clone();
        let win = self.player.weapons[self.player.equipped.min(self.player.weapons.len() - 1)].clone();
        let ammo_txt = match wdef.kind {
            WeaponKind::Firearm | WeaponKind::Chaos => format!("{}/{}", win.mag, self.reserve_ammo(wdef.ammo)),
            WeaponKind::Throwable | WeaponKind::Explosive => format!("x{}", win.count),
            _ => format!("{:.0}%", win.durability * 100.0),
        };
        let ax = w - 16.0 * us;
        let ay = h - 268.0 * us;
        let panel_w = 168.0 * us;
        panel_rect(ax - panel_w, ay, panel_w, 52.0 * us, Color::new(0.05, 0.10, 0.16, 0.85), col(0x8FB8D8));
        txt_c(wdef.name, ax - panel_w * 0.5, ay + 20.0 * us, 14.0 * us, ink);
        txt_c(&ammo_txt, ax - panel_w * 0.5, ay + 41.0 * us, 16.0 * us, col(0xFFE8A0));
        if self.player.reload_t > 0.0 {
            let frac = 1.0 - self.player.reload_t / wdef.reload_time.max(0.01);
            draw_rectangle(ax - panel_w, ay + 56.0 * us, panel_w * frac.clamp(0.0, 1.0), 6.0 * us, col(0xF2C84A));
        }
    }

    fn draw_minimap(&self, us: f32) {
        let (w, _h) = (screen_width(), screen_height());
        let r = 64.0 * us.max(0.8);
        let cx = w - r - 14.0 * us;
        let cy = 128.0 * us.max(0.8) + r * 0.4;
        draw_circle(cx, cy, r, Color::new(0.04, 0.08, 0.13, 0.88));
        // district blocks (scaled whole-world)
        let sx = |wx: f32| cx + (wx / WORLD_W - 0.5) * 2.0 * r * 0.92;
        let sy = |wy: f32| cy + (wy / WORLD_H - 0.5) * 2.0 * r * 0.92;
        let blocks: [(f32, f32, f32, f32, u32); 8] = [
            (1500.0, 700.0, 1000.0, 1000.0, 0x4A6E8E),
            (0.0, 1500.0, 1300.0, 900.0, 0x8E6E4A),
            (0.0, 0.0, 1250.0, 800.0, 0x6E8E5A),
            (2100.0, 1500.0, 1100.0, 900.0, 0x8E7E5A),
            (1200.0, 380.0, 850.0, 770.0, 0x3E7A3A),
            (2350.0, 0.0, 850.0, 900.0, 0x7A9E6E),
            (2550.0, 1850.0, 650.0, 550.0, 0x5A7E9E),
            (1350.0, 0.0, 950.0, 320.0, 0x9E5A5A),
        ];
        for (bx, by, bw3, bh3, c) in blocks {
            let x0 = sx(bx);
            let y0 = sy(by);
            let x1 = sx(bx + bw3);
            let y1 = sy(by + bh3);
            draw_rectangle(x0, y0, (x1 - x0).min(cx + r - x0), (y1 - y0).min(cy + r - y0), col_a(c, 0.55));
        }
        // roads
        let rc = Color::new(0.75, 0.82, 0.90, 0.5);
        for i in 0..=8 {
            let x = sx(i as f32 * ROAD_STEP);
            draw_line(x, cy - r, x, cy + r, 1.0, rc);
        }
        for i in 0..=6 {
            let y = sy(i as f32 * ROAD_STEP);
            draw_line(cx - r, y, cx + r, y, 1.0, rc);
        }
        // entities
        let dot = |wx: f32, wy: f32, rad: f32, c: Color| {
            let x = sx(wx);
            let y = sy(wy);
            if (x - cx).powi(2) + (y - cy).powi(2) <= (r - 2.0).powi(2) {
                draw_circle(x, y, rad, c);
            }
        };
        for n in &self.npcs {
            if n.state == 4 || n.state == 7 {
                continue;
            }
            let c = match n.role {
                ROLE_POLICE => col(0x5FA8E8),
                ROLE_GANGSTER => if n.faction == 1 { col(0xE86A6A) } else { col(0x6FA8FF) },
                ROLE_LUNATIC | ROLE_HUNTER => col(0xF2B544),
                _ => continue,
            };
            dot(n.x, n.y, 2.6 * us, c);
        }
        if let Some(ev) = &self.event {
            let pulse = 3.5 + (self.run_time * 5.0).sin() * 1.2;
            dot(ev.x, ev.y, pulse * us, col(0xF2B544));
        }
        if let Some((qx, qy)) = self.quest_marker() {
            dot(qx, qy, 4.0 * us, col(0x6FC96F));
        }
        // player arrow
        let (px2, py2) = (sx(self.player.x), sy(self.player.y));
        let a = self.player.angle;
        draw_triangle(
            vec2(px2 + a.cos() * 7.0 * us, py2 + a.sin() * 7.0 * us),
            vec2(px2 - a.cos() * 5.0 * us - a.sin() * 4.0 * us, py2 - a.sin() * 5.0 * us + a.cos() * 4.0 * us),
            vec2(px2 - a.cos() * 5.0 * us + a.sin() * 4.0 * us, py2 - a.sin() * 5.0 * us - a.cos() * 4.0 * us),
            WHITE,
        );
        draw_circle_lines(cx, cy, r, 2.5, col(0x9FC4DE));
        txt_c("N", cx, cy - r - 4.0 * us, 13.0 * us.max(0.8), col(0xE8F2FA));
        // district + clock plate
        let dname = district_at(self.player.x, self.player.y).name();
        let hh = (self.time_min / 60.0) as i32;
        let mm = (self.time_min % 60.0) as i32;
        let clock = format!("{:02}:{:02} {}", hh, mm, if self.weather == 0 { "CLEAR" } else if self.weather == 1 { "RAIN" } else { "STORM" });
        let label = format!("{} · {}", dname, clock);
        let lw = tw_est(&label, 10.5 * us.max(0.8)) + 16.0;
        draw_rectangle(cx - lw * 0.5, cy + r + 6.0, lw, 20.0 * us.max(0.8), Color::new(0.04, 0.08, 0.13, 0.85));
        draw_rectangle_lines(cx - lw * 0.5, cy + r + 6.0, lw, 20.0 * us.max(0.8), 1.5, col(0x8FB8D8));
        txt_c(&label, cx, cy + r + 6.0 + 14.5 * us.max(0.8), 10.5 * us.max(0.8), col(0xCFE6F5));
    }

    fn draw_objective(&self, us: f32) {
        let (w, _h) = (screen_width(), screen_height());
        let ink = col(0xE8F2FA);
        let mut text = String::new();
        if let Some(q) = &self.player.quest {
            let d = dist(q.x, q.y, self.player.x, self.player.y) as i32;
            text = format!("JOB: {} · {}m · ${}", quest_short(q), d / 10, q.reward);
        }
        if let Some(ev) = &self.event {
            let obj = self.event_objective();
            if !text.is_empty() {
                text.push_str("   |   ");
            }
            text.push_str(&obj);
            let _ = ev;
        }
        if !text.is_empty() {
            let tw3 = (tw_est(&text, 13.0 * us) + 24.0).min(w * 0.62);
            let x = w * 0.5 - tw3 * 0.5;
            draw_rectangle(x, 10.0 * us, tw3, 26.0 * us, Color::new(0.04, 0.08, 0.13, 0.85));
            draw_rectangle_lines(x, 10.0 * us, tw3, 26.0 * us, 1.5, col(0xF2B544));
            txt_c(&text, w * 0.5, 10.0 * us + 18.0 * us, 13.0 * us, ink);
            if let Some(ev) = &self.event {
                let total = match ev.kind { 0 => 75.0, 1 => 120.0, 3 => if ev.stage == 0 { 90.0 } else { 50.0 }, _ => 90.0 };
                let frac = (ev.timer / total).clamp(0.0, 1.0);
                draw_rectangle(x, 40.0 * us, tw3 * frac, 5.0 * us, col(0xF2B544));
            }
        }
        if self.banner_t > 0.0 && !self.banner.is_empty() {
            let a = (self.banner_t / 1.2).clamp(0.0, 1.0);
            let fs = 30.0 * us;
            txt_c(&self.banner, w * 0.5 + 2.0, 92.0 * us + 2.0, fs, Color::new(0.0, 0.0, 0.0, 0.6 * a));
            txt_c(&self.banner, w * 0.5, 92.0 * us, fs, col_a(0xF2B544, a));
        }
    }

    fn draw_weapon_slots(&mut self, us: f32) {
        let (w, h) = (screen_width(), screen_height());
        let size = 56.0 * us;
        let gap = 8.0 * us;
        let total = size * 6.0 + gap * 5.0;
        let x0 = w * 0.5 - total * 0.5;
        let y0 = h - size - 12.0 * us;
        // gather display data first (owned)
        let eq = self.player.equipped.min(self.player.weapons.len() - 1);
        let eq_def = self.player.weapons[eq].def;
        let eq_mag = match WEAPONS[eq_def].kind {
            WeaponKind::Firearm | WeaponKind::Chaos => {
                let m = self.player.weapons[eq].mag;
                format!("{}/{}", m, self.reserve_ammo(WEAPONS[eq_def].ammo))
            }
            WeaponKind::Throwable | WeaponKind::Explosive => format!("x{}", self.player.weapons[eq].count),
            _ => String::new(),
        };
        let next_def: Option<usize> = if self.player.weapons.len() > 1 {
            Some(self.player.weapons[(eq + 1) % self.player.weapons.len()].def)
        } else { None };
        let mut throw_def: Option<usize> = None;
        for wd in &self.player.weapons {
            let d = &WEAPONS[wd.def];
            if (d.kind == WeaponKind::Throwable || d.kind == WeaponKind::Explosive) && wd.count > 0 {
                throw_def = Some(wd.def);
                break;
            }
        }
        let throw_count = throw_def.map(|d| {
            self.player.weapons.iter().filter(|x| x.def == d).map(|x| x.count).sum::<i32>()
        }).unwrap_or(0);
        let heal_count = self.item_count("medkit") + self.item_count("bandage");
        let ammo_count = self.reserve_ammo(WEAPONS[eq_def].ammo);
        let mut slots: Vec<(String, String, u32, bool)> = Vec::new();
        slots.push((short_weapon_name(WEAPONS[eq_def].name), eq_mag, WEAPONS[eq_def].color, true));
        slots.push(match next_def {
            Some(d) => (short_weapon_name(WEAPONS[d].name), String::new(), WEAPONS[d].color, false),
            None => ("FISTS".to_string(), String::new(), 0xE8B088, false),
        });
        slots.push(match throw_def {
            Some(d) => (short_weapon_name(WEAPONS[d].name), format!("x{}", throw_count), WEAPONS[d].color, false),
            None => ("THROW".to_string(), "—".to_string(), 0x8A94A4, false),
        });
        slots.push(("HEAL".to_string(), format!("{}", heal_count), 0xF27A8A, false));
        slots.push((ammo_label(WEAPONS[eq_def].ammo).to_string(), format!("{}", ammo_count), 0xE8C84A, false));
        slots.push(("BAG".to_string(), String::new(), 0x8FB8D8, false));
        let mut tapped: Option<usize> = None;
        for (i, (label, sub, c, active)) in slots.iter().enumerate() {
            let x = x0 + i as f32 * (size + gap);
            let rect = (x, y0, size, size);
            let clicked = self.clicked(rect);
            draw_rectangle(x, y0, size, size, if *active { col(0x2E6E8E) } else { Color::new(0.10, 0.17, 0.25, 0.88) });
            draw_rectangle_lines(x, y0, size, size, 2.0, if *active { col(0xF2B544) } else { col(0x6FA8CC) });
            // icon
            let cx = x + size * 0.5;
            let cyi = y0 + size * 0.36;
            if i == 3 {
                draw_rectangle(cx - 3.0 * us, cyi - 8.0 * us, 6.0 * us, 16.0 * us, col(0xF27A8A));
                draw_rectangle(cx - 8.0 * us, cyi - 3.0 * us, 16.0 * us, 6.0 * us, col(0xF27A8A));
            } else if i == 5 {
                draw_rectangle(cx - 9.0 * us, cyi - 8.0 * us, 18.0 * us, 15.0 * us, col(0x6FA8CC));
                draw_rectangle(cx - 5.0 * us, cyi - 12.0 * us, 10.0 * us, 5.0 * us, col(0x39434F));
            } else if i == 4 {
                draw_rectangle(cx - 2.5 * us, cyi - 9.0 * us, 5.0 * us, 9.0 * us, col(0xF2C84A));
                draw_rectangle(cx - 2.5 * us, cyi, 5.0 * us, 9.0 * us, col(0xC9A84B));
            } else {
                let wd = &WEAPONS[*c as usize % WEAPONS.len()];
                let _ = wd;
                draw_line(cx - 11.0 * us, cyi + 6.0 * us, cx + 11.0 * us, cyi - 6.0 * us, 4.0 * us, col(*c));
            }
            txt_c(label, cx, y0 + size * 0.78, 10.0 * us, col(0xE8F2FA));
            if !sub.is_empty() {
                txt_c(sub, cx, y0 + size * 0.97, 9.0 * us, col(0xFFE8A0));
            }
            if clicked {
                tapped = Some(i);
            }
        }
        if let Some(i) = tapped {
            self.play(SND_CLICK);
            match i {
                0 | 1 => self.cycle_weapon(),
                2 => self.quick_throwable(),
                3 => {
                    if self.item_count("medkit") > 0 {
                        self.use_item("medkit");
                    } else if self.item_count("bandage") > 0 {
                        self.use_item("bandage");
                    } else if self.item_count("painkillers") > 0 {
                        self.use_item("painkillers");
                    } else {
                        self.toast("No healing items! Buy or craft bandages.");
                    }
                }
                4 => self.start_reload(),
                _ => {
                    self.overlay = Overlay::Bag;
                    self.bag_tab = 0;
                }
            }
        }
    }

    fn draw_touch_controls(&mut self, us: f32) {
        let (w, h) = (screen_width(), screen_height());
        let s = us.max(0.8);
        if self.overlay != Overlay::None {
            return;
        }
        if let Some(vi) = self.player.in_vehicle {
            // ---- driving cluster
            let gz = gas_zone(w, h);
            let bz = brake_zone(w, h);
            let dz = drift_zone(w, h);
            let gas_c = (gz.0 + gz.2 * 0.5, gz.1 + gz.3 * 0.5);
            let brake_c = (bz.0 + bz.2 * 0.5, bz.1 + bz.3 * 0.5);
            let drift_c = (dz.0 + dz.2 * 0.5, dz.1 + dz.3 * 0.5);
            self.round_btn(gas_c.0, gas_c.1, 38.0 * s, TX_GAS, "GAS");
            self.round_btn(brake_c.0, brake_c.1, 38.0 * s, TX_BRAKE, "BRK");
            self.round_btn(drift_c.0, drift_c.1, 34.0 * s, TX_DRIFT, "DRFT");
            txt_c("GAS", gas_c.0, gas_c.1 + 52.0 * s, 11.0 * s, col(0xBFF2C8));
            txt_c("BRAKE", brake_c.0, brake_c.1 + 52.0 * s, 11.0 * s, col(0xF2B8B8));
            txt_c("DRIFT", drift_c.0, drift_c.1 + 48.0 * s, 11.0 * s, col(0xFFE8A0));
            // exit / repair on the left
            let exit_c = (150.0 * s, h - 290.0 * s);
            if self.round_btn(exit_c.0, exit_c.1, 34.0 * s, TX_EXIT_VEHICLE, "EXIT") {
                self.exit_vehicle();
            }
            txt_c("EXIT [F]", exit_c.0, exit_c.1 + 48.0 * s, 11.0 * s, col(0xE8F2FA));
            let rep_c = (150.0 * s, h - 205.0 * s);
            let kits = self.item_count("repair_kit");
            if self.round_btn(rep_c.0, rep_c.1, 34.0 * s, TX_REPAIR, "FIX") {
                if kits > 0 && self.player.action_kind == 0 {
                    self.remove_item("repair_kit", 1);
                    self.player.action_kind = 4;
                    self.player.action_t = 1.2;
                    self.player.action_arg = vi;
                    self.toast("Repairing...");
                } else {
                    self.toast("Need a Repair Kit (craft: scrap + cloth)");
                }
            }
            txt_c(&format!("REPAIR x{}", kits), rep_c.0, rep_c.1 + 48.0 * s, 11.0 * s, col(0xE8F2FA));
            // steering stick (left, dynamic)
            self.draw_stick(true, s);
            // speed plate
            let sp = (self.vehicles[vi].vx.powi(2) + self.vehicles[vi].vy.powi(2)).sqrt();
            let kmh = (sp * 0.36) as i32;
            let vname = vehicle_name(self.vehicles[vi].kind);
            let plate = format!("{} · {} KM/H", vname.to_uppercase(), kmh);
            let tw3 = tw_est(&plate, 14.0 * s) + 20.0;
            draw_rectangle(w * 0.5 - tw3 * 0.5, h - 118.0 * s, tw3, 26.0 * s, Color::new(0.05, 0.10, 0.16, 0.85));
            draw_rectangle_lines(w * 0.5 - tw3 * 0.5, h - 118.0 * s, tw3, 26.0 * s, 1.5, col(0x8FB8D8));
            txt_c(&plate, w * 0.5, h - 118.0 * s + 18.0 * s, 14.0 * s, col(0xE8F2FA));
            let hpf = (self.vehicles[vi].hp / self.vehicles[vi].max_hp).clamp(0.0, 1.0);
            draw_rectangle(w * 0.5 - tw3 * 0.5, h - 88.0 * s, tw3 * hpf, 6.0 * s, col(if hpf > 0.35 { 0x6FC96F } else { 0xE86A3A }));
            return;
        }

        // ---- on foot
        self.draw_stick(true, s);
        self.draw_stick(false, s);
        let anchor = (w - 150.0 * s, h - 150.0 * s);
        let r = 34.0 * s;
        let mut act: Option<&str> = None;
        if self.round_btn(anchor.0, anchor.1 - 138.0 * s, r, TX_RELOAD, "RLD") { act = Some("reload"); }
        txt_c("RELOAD", anchor.0, anchor.1 - 138.0 * s + r + 14.0 * s, 10.0 * s, col(0xE8F2FA));
        if self.round_btn(anchor.0 + 98.0 * s, anchor.1 + 6.0 * s, r, TX_SWAP, "SWP") { act = Some("swap"); }
        txt_c("SWAP", anchor.0 + 98.0 * s, anchor.1 + 6.0 * s + r + 14.0 * s, 10.0 * s, col(0xE8F2FA));
        if self.round_btn(anchor.0 - 128.0 * s, anchor.1 + 44.0 * s, r, TX_DODGE, "ROLL") { act = Some("dodge"); }
        txt_c("DODGE", anchor.0 - 128.0 * s, anchor.1 + 44.0 * s + r + 14.0 * s, 10.0 * s, col(0xE8F2FA));
        if self.round_btn(anchor.0 - 128.0 * s, anchor.1 - 58.0 * s, r, TX_MELEE, "HIT") { act = Some("melee"); }
        txt_c("MELEE", anchor.0 - 128.0 * s, anchor.1 - 58.0 * s + r + 14.0 * s, 10.0 * s, col(0xE8F2FA));
        if self.round_btn(anchor.0 + 92.0 * s, anchor.1 - 96.0 * s, r, TX_GRENADE, "BOOM") { act = Some("throw"); }
        txt_c("THROW", anchor.0 + 92.0 * s, anchor.1 - 96.0 * s + r + 14.0 * s, 10.0 * s, col(0xE8F2FA));
        // contextual interact (hidden unless a target is in range)
        if self.context != Context::None {
            let ic = (anchor.0 - 128.0 * s, anchor.1 - 162.0 * s);
            let tex = match self.context {
                Context::Vehicle(_) => TX_ENTER_VEHICLE,
                Context::Trash(_) => TX_LOOT,
                Context::PropPickup(_) => TX_PICKUP,
                _ => TX_INTERACT,
            };
            let big = r * 1.25;
            draw_circle(ic.0, ic.1, big + 6.0 * s, Color::new(0.95, 0.72, 0.25, 0.25 + 0.1 * (self.run_time * 4.0).sin() as f32));
            if self.round_btn(ic.0, ic.1, big, tex, "USE") {
                act = Some("interact");
            }
            // prompt label above the button
            let lw = tw_est(&self.context_label, 12.0 * s) + 16.0;
            draw_rectangle(ic.0 - lw * 0.5, ic.1 - big - 30.0 * s, lw, 22.0 * s, Color::new(0.05, 0.10, 0.16, 0.9));
            draw_rectangle_lines(ic.0 - lw * 0.5, ic.1 - big - 30.0 * s, lw, 22.0 * s, 1.5, col(0xF2B544));
            txt_c(&self.context_label.clone(), ic.0, ic.1 - big - 30.0 * s + 16.0 * s, 12.0 * s, col(0xFFE8A0));
        }
        // stealth/crouch toggle (left cluster)
        let cc = (158.0 * s, h - 292.0 * s);
        draw_circle(cc.0, cc.1, 30.0 * s, if self.crouch_toggle { Color::new(0.95, 0.72, 0.25, 0.55) } else { Color::new(0.16, 0.24, 0.34, 0.62) });
        draw_circle_lines(cc.0, cc.1, 30.0 * s, 2.5, if self.crouch_toggle { col(0xF2B544) } else { col(0x9FC4DE) });
        txt_c("CR", cc.0, cc.1 + 8.0 * s, 15.0 * s, col(0xE8F2FA));
        txt_c("STEALTH", cc.0, cc.1 + 44.0 * s, 10.0 * s, col(0xE8F2FA));
        if self.clicked((cc.0 - 30.0 * s, cc.1 - 30.0 * s, 60.0 * s, 60.0 * s)) {
            self.crouch_toggle = !self.crouch_toggle;
            self.play(SND_CLICK);
            self.toast(if self.crouch_toggle { "Stealth crouch ON (harder to spot)" } else { "Stealth crouch OFF" });
        }
        match act {
            Some("reload") => self.start_reload(),
            Some("swap") => self.cycle_weapon(),
            Some("dodge") => {
                self.want_dodge = true;
            }
            Some("melee") => {
                let a = self.player.angle;
                self.player_attack(a, false);
            }
            Some("throw") => self.quick_throwable(),
            Some("interact") => self.do_context(),
            _ => {}
        }
    }

    fn draw_stick(&self, left: bool, s: f32) {
        let (w, h) = (screen_width(), screen_height());
        let (ox, oy, tx, ty, active) = if left {
            match self.move_touch {
                Some((_, a, b, c, d)) => (a, b, c, d, true),
                None => (150.0 * s, h - 150.0 * s, 150.0 * s, h - 150.0 * s, false),
            }
        } else {
            match self.aim_touch {
                Some((_, a, b, c, d)) => (a, b, c, d, true),
                None => (w - 150.0 * s, h - 150.0 * s, w - 150.0 * s, h - 150.0 * s, false),
            }
        };
        let base_r = 62.0 * s;
        let mut kx = tx - ox;
        let mut ky = ty - oy;
        let km = (kx * kx + ky * ky).sqrt();
        let max_off = 40.0 * s;
        if km > max_off {
            kx = kx / km * max_off;
            ky = ky / km * max_off;
        }
        let alpha = if active { 0.95 } else { 0.42 };
        let tex = if left { TX_STICK_BASE } else { TX_AIM_BASE };
        let mut drew = false;
        if let Some(Some(t)) = self.tex.get(tex) {
            draw_texture_ex(t, ox - base_r, oy - base_r, WHITE, DrawTextureParams {
                dest_size: Some(vec2(base_r * 2.0, base_r * 2.0)),
                ..Default::default()
            });
            drew = true;
        }
        if !drew {
            draw_circle(ox, oy, base_r, Color::new(0.16, 0.24, 0.34, 0.55 * alpha));
            draw_circle_lines(ox, oy, base_r, 2.5, Color::new(0.62, 0.78, 0.92, alpha));
        }
        // knob
        let kr = 26.0 * s;
        let mut drew_k = false;
        if let Some(Some(t)) = self.tex.get(TX_STICK_KNOB) {
            draw_texture_ex(t, ox + kx - kr, oy + ky - kr, WHITE, DrawTextureParams {
                dest_size: Some(vec2(kr * 2.0, kr * 2.0)),
                ..Default::default()
            });
            drew_k = true;
        }
        if !drew_k {
            draw_circle(ox + kx, oy + ky, kr, Color::new(0.35, 0.46, 0.60, 0.85 * alpha));
            draw_circle_lines(ox + kx, oy + ky, kr, 2.0, Color::new(0.75, 0.88, 1.0, alpha));
        }
        if !left {
            txt_c("AIM", ox, oy + base_r + 15.0 * s, 10.0 * s, col_a(0xE8F2FA, alpha));
        } else {
            txt_c("MOVE", ox, oy + base_r + 15.0 * s, 10.0 * s, col_a(0xE8F2FA, alpha));
        }
    }
}

fn quest_short(q: &Quest) -> &'static str {
    match q.kind {
        0 => "DELIVER PACKAGE",
        1 => "FETCH FOOD",
        2 => "STEAL THE RIDE",
        _ => "BEAT THE GANG",
    }
}

fn short_weapon_name(name: &str) -> String {
    let first = name.split(' ').next().unwrap_or(name);
    if name.len() <= 9 {
        name.to_uppercase()
    } else {
        first.to_uppercase()
    }
}

fn ammo_label(ammo: u8) -> String {
    match ammo {
        AMMO_LIGHT => "AMMO L".to_string(),
        AMMO_SHELL => "AMMO S".to_string(),
        AMMO_RIFLE => "AMMO R".to_string(),
        AMMO_HEAVY => "AMMO H".to_string(),
        _ => "AMMO".to_string(),
    }
}

// ------------------------------------------------------------------ crafting actions
impl Game {
    fn craft_recipe(&mut self, ri: usize) {
        if ri >= RECIPES.len() {
            return;
        }
        let r = &RECIPES[ri];
        let (name, result_weapon, result_item, mats, min_int) = (r.name, r.result_weapon, r.result_item, r.mats, r.min_int);
        if self.stat(STAT_INT) < min_int {
            self.toast(&format!("Need INT {:.0} for {}", min_int, name));
            return;
        }
        // special weapon prerequisites
        let mut special_weapon_pos: Option<usize> = None;
        if name == "Nailed Bat" {
            match self.player.weapons.iter().position(|w| w.def == weapon_by_name("Wooden Bat")) {
                Some(p) => special_weapon_pos = Some(p),
                None => { self.toast("Need a Wooden Bat in your weapons"); return; }
            }
        }
        if name == "Spiked Knuckles" {
            match self.player.weapons.iter().position(|w| w.def == weapon_by_name("Brass Knuckles")) {
                Some(p) => special_weapon_pos = Some(p),
                None => { self.toast("Need Brass Knuckles in your weapons"); return; }
            }
        }
        for (id, qty) in mats {
            if qty > 0 && self.item_count(id) < qty {
                self.toast(&format!("Need {}x {}", qty, ITEMS[item_by_id(id)].name));
                return;
            }
        }
        if self.weight_total() > self.weight_capacity() + 30.0 {
            self.toast("Too heavy to craft more!");
            return;
        }
        for (id, qty) in mats {
            if qty > 0 {
                self.remove_item(id, qty);
            }
        }
        if let Some(pos) = special_weapon_pos {
            if pos < self.player.weapons.len() {
                self.player.weapons.remove(pos);
            }
        }
        if result_weapon >= 0 {
            let wi = result_weapon as usize;
            if self.add_weapon(wi) {
                self.player.equipped = self.player.weapons.iter().rposition(|w| w.def == wi).unwrap_or(0);
            }
            self.toast(&format!("Crafted {}!", WEAPONS[wi].name));
        }
        if result_item >= 0 {
            let id = ITEMS[result_item as usize].id;
            self.add_item(id, 1);
            self.toast(&format!("Crafted {}!", ITEMS[result_item as usize].name));
        }
        self.play(SND_PICKUP);
        self.gain_stat_xp(STAT_INT, 0.6);
        self.gain_xp(3.0);
        self.cleanup_spent_weapons();
    }

    fn apply_mod(&mut self, kind: u8) {
        let eq = self.player.equipped.min(self.player.weapons.len() - 1);
        let (def_idx, mods) = (self.player.weapons[eq].def, self.player.weapons[eq].mods);
        let d = &WEAPONS[def_idx];
        if !matches!(d.kind, WeaponKind::Firearm | WeaponKind::Chaos) {
            self.toast("Mods fit guns only!");
            return;
        }
        let (bit, costs): (u32, &[(&str, i32)]) = match kind {
            0 => (1, &[("scrap", 2), ("car_part", 1)]),
            1 => (2, &[("scrap", 2), ("cloth", 1)]),
            _ => (4, &[("scrap", 1), ("cloth", 1)]),
        };
        if mods & bit != 0 {
            self.toast("Already installed!");
            return;
        }
        for (id, q) in costs {
            if self.item_count(id) < *q {
                self.toast(&format!("Need {}x {}", q, ITEMS[item_by_id(id)].name));
                return;
            }
        }
        for (id, q) in costs {
            self.remove_item(id, *q);
        }
        self.player.weapons[eq].mods |= bit;
        if bit == 1 {
            self.player.weapons[eq].mag = self.player.weapons[eq].effective_mag();
        }
        let label = match kind { 0 => "Extended Mag", 1 => "Silencer", _ => "Sight" };
        self.toast(&format!("Installed {} on {}", label, d.name));
        self.play(SND_PICKUP);
        self.gain_stat_xp(STAT_INT, 0.5);
    }

    fn fix_weapon(&mut self, wi: usize) {
        if wi >= self.player.weapons.len() {
            return;
        }
        if self.item_count("scrap") < 1 {
            self.toast("Need 1x Scrap to fix");
            return;
        }
        self.remove_item("scrap", 1);
        self.player.weapons[wi].durability = 1.0;
        self.toast(&format!("Fixed {}", WEAPONS[self.player.weapons[wi].def].name));
        self.play(SND_PICKUP);
    }
}

fn draw_wrapped(text: &str, x: f32, y: f32, max_w: f32, size: f32, c: Color) -> f32 {
    let mut yy = y;
    let mut line = String::new();
    for word in text.split(' ') {
        let trial = if line.is_empty() { word.to_string() } else { format!("{} {}", line, word) };
        if tw_est(&trial, size) > max_w && !line.is_empty() {
            txt(&line, x, yy, size, c);
            yy += size * 1.25;
            line = word.to_string();
        } else {
            line = trial;
        }
    }
    if !line.is_empty() {
        txt(&line, x, yy, size, c);
        yy += size * 1.25;
    }
    yy - y
}

// ------------------------------------------------------------------ overlays
impl Game {
    fn draw_bag(&mut self) {
        let (w, h) = (screen_width(), screen_height());
        let us = (w / 1280.0).min(h / 720.0).clamp(0.55, 1.5).max(0.75);
        draw_rectangle(0.0, 0.0, w, h, Color::new(0.02, 0.04, 0.08, 0.72));
        let px = w * 0.06;
        let py = h * 0.06;
        let pw = w * 0.88;
        let ph = h * 0.88;
        panel_rect(px, py, pw, ph, col_a(0x14283E, 0.98), col(0x6FA8CC));
        let ink = col(0xCFE6F5);
        txt(&format!("BAG — {} · LV {} · ${}", self.player.name, self.player.level, self.player.cash), px + 18.0, py + 34.0 * us, 20.0 * us, col(0xF2B544));
        if self.btn(px + pw - 52.0 * us, py + 10.0 * us, 42.0 * us, 36.0 * us, "X", false, false) {
            self.overlay = Overlay::None;
        }
        // weight bar
        let wt = self.weight_total();
        let wc = self.weight_capacity();
        let wfrac = (wt / wc).clamp(0.0, 1.0);
        let wy = py + 46.0 * us;
        draw_rectangle(px + 18.0, wy, pw * 0.4, 12.0 * us, col(0x0E1E30));
        draw_rectangle(px + 18.0, wy, pw * 0.4 * wfrac, 12.0 * us, if wfrac > 0.9 { col(0xE86A3A) } else { col(0x5FA8E8) });
        txt(&format!("WEIGHT {:.1} / {:.1} KG", wt, wc), px + pw * 0.4 + 28.0, wy + 11.0 * us, 12.0 * us, ink);
        // tabs
        let tab_y = py + 68.0 * us;
        let tabs = ["WEAPONS", "ITEMS", "CRAFT"];
        let mut new_tab: Option<u8> = None;
        for (i, t) in tabs.iter().enumerate() {
            if self.btn(px + 18.0 + i as f32 * (150.0 * us), tab_y, 140.0 * us, 38.0 * us, t, self.bag_tab == i as u8, false) {
                new_tab = Some(i as u8);
            }
        }
        if let Some(t) = new_tab {
            self.bag_tab = t;
            self.bag_scroll = 0;
        }
        let content_y = tab_y + 48.0 * us;
        let content_h = py + ph - content_y - 16.0;
        let row_h = 52.0 * us;
        match self.bag_tab {
            0 => {
                let total = self.player.weapons.len();
                let visible = (content_h / row_h).max(1.0) as usize;
                if self.bag_scroll > total.saturating_sub(1) {
                    self.bag_scroll = total.saturating_sub(1);
                }
                let list: Vec<(usize, WeaponInst)> = self.player.weapons.iter().cloned().enumerate().collect();
                let max_scroll = total.saturating_sub(visible);
                let mut equip_req: Option<usize> = None;
                let mut fix_req: Option<usize> = None;
                for (row, (wi, inst)) in list.iter().skip(self.bag_scroll).take(visible).enumerate() {
                    let yy = content_y + row as f32 * row_h;
                    let d = &WEAPONS[inst.def];
                    panel_rect(px + 18.0, yy, pw - 36.0, row_h - 6.0, col_a(0x1B324C, 0.95), col_a(0x4A7CA8, 0.8));
                    draw_rectangle(px + 22.0, yy + 5.0, 46.0 * us, 16.0 * us, col(d.rarity.color()));
                    txt_c(d.rarity.name(), px + 22.0 + 23.0 * us, yy + 17.0 * us, 9.0 * us, col(0x14181E));
                    txt(&format!("{} [{}]", d.name, if self.player.equipped == *wi { "EQUIPPED" } else { "DMG {:.0}" }.replace("DMG {:.0}", &format!("DMG {:.0}", inst.damage()))), px + 76.0 * us, yy + 18.0 * us, 15.0 * us, ink);
                    txt(&format!("{} · Source: {}", d.source, ""), px + 76.0 * us, yy + 36.0 * us, 11.0 * us, col(0x8FB8D8));
                    // durability bar
                    let dbx = px + pw * 0.55;
                    draw_rectangle(dbx, yy + 10.0 * us, 120.0 * us, 10.0 * us, col(0x0E1E30));
                    draw_rectangle(dbx, yy + 10.0 * us, 120.0 * us * inst.durability.clamp(0.0, 1.0), 10.0 * us, col(if inst.durability > 0.4 { 0x6FC96F } else { 0xE86A3A }));
                    let ammo_txt = match d.kind {
                        WeaponKind::Firearm | WeaponKind::Chaos => format!("MAG {}/{} RES {}", inst.mag, inst.effective_mag(), self.reserve_ammo(d.ammo)),
                        WeaponKind::Throwable | WeaponKind::Explosive => format!("COUNT x{}", inst.count),
                        _ => format!("COND {:.0}%", inst.durability * 100.0),
                    };
                    txt(&ammo_txt, dbx, yy + 36.0 * us, 11.0 * us, col(0xFFE8A0));
                    if inst.mods != 0 {
                        let mut mt = String::from("MODS:");
                        if inst.mods & 1 != 0 { mt.push_str(" EXT"); }
                        if inst.mods & 2 != 0 { mt.push_str(" SIL"); }
                        if inst.mods & 4 != 0 { mt.push_str(" SIGHT"); }
                        txt(&mt, dbx + 130.0 * us, yy + 18.0 * us, 11.0 * us, col(0xB07FE8));
                    }
                    let equipped_here = self.player.equipped == *wi;
                    if !equipped_here {
                        if self.btn(px + pw - 190.0 * us, yy + 7.0 * us, 92.0 * us, row_h - 20.0 * us, "EQUIP", false, false) {
                            equip_req = Some(*wi);
                        }
                    }
                    if inst.durability < 0.65 && d.name != "Fists" {
                        if self.btn(px + pw - 92.0 * us, yy + 7.0 * us, 74.0 * us, row_h - 20.0 * us, "FIX 1xSCRAP", false, false) {
                            fix_req = Some(*wi);
                        }
                    }
                }
                if let Some(wi) = equip_req {
                    self.player.equipped = wi;
                    self.toast(&format!("Equipped {}", WEAPONS[self.player.weapons[wi].def].name));
                }
                if let Some(wi) = fix_req {
                    self.fix_weapon(wi);
                }
                self.scroll_buttons(px + pw - 90.0 * us, py + ph - 44.0 * us, self.bag_scroll, max_scroll, us);
            }
            1 => {
                let list = self.player.items.clone();
                let total = list.len();
                let visible = (content_h / row_h).max(1.0) as usize;
                let max_scroll = total.saturating_sub(visible);
                if self.bag_scroll > max_scroll {
                    self.bag_scroll = max_scroll;
                }
                let mut use_req: Option<String> = None;
                for (row, (id, qty)) in list.iter().skip(self.bag_scroll).take(visible).enumerate() {
                    let yy = content_y + row as f32 * row_h;
                    let def = &ITEMS[item_by_id(id)];
                    panel_rect(px + 18.0, yy, pw - 36.0, row_h - 6.0, col_a(0x1B324C, 0.95), col_a(0x4A7CA8, 0.8));
                    let kind_txt = match def.kind {
                        ItemKind::Food => "FOOD", ItemKind::Drink => "DRINK", ItemKind::Med => "MED",
                        ItemKind::Material => "MAT", ItemKind::Ammo => "AMMO", ItemKind::Book => "BOOK",
                        ItemKind::Valuable => "LOOT", ItemKind::Tool => "TOOL",
                    };
                    draw_rectangle(px + 22.0, yy + 5.0, 52.0 * us, 16.0 * us, col(0x39434F));
                    txt_c(kind_txt, px + 22.0 + 26.0 * us, yy + 17.0 * us, 9.0 * us, col(0xE8F2FA));
                    txt(&format!("{} x{}", def.name, qty), px + 84.0 * us, yy + 18.0 * us, 15.0 * us, ink);
                    let extra = match def.kind {
                        ItemKind::Ammo => format!("{} rounds in reserve (auto-reloads)", qty),
                        ItemKind::Book => "Read to permanently raise a stat".to_string(),
                        ItemKind::Med | ItemKind::Food | ItemKind::Drink => {
                            let mut s = String::new();
                            if def.heal != 0.0 { s.push_str(&format!("Heal {:+.0} ", def.heal)); }
                            if def.stat >= 0 {
                                s.push_str(&format!("· {} {:+.1} ({}s)", STAT_NAMES[def.stat as usize], def.stat_amt, def.buff_secs as i32));
                            }
                            s
                        }
                        _ => format!("Sell for ${} · craft material", def.price),
                    };
                    txt(&extra, px + 84.0 * us, yy + 36.0 * us, 11.0 * us, col(0x8FB8D8));
                    txt(&format!("{:.1}kg", def.weight * *qty as f32), px + pw * 0.62, yy + 18.0 * us, 12.0 * us, ink);
                    let usable = matches!(def.kind, ItemKind::Food | ItemKind::Drink | ItemKind::Med | ItemKind::Book);
                    if usable && self.btn(px + pw - 120.0 * us, yy + 7.0 * us, 102.0 * us, row_h - 20.0 * us, "USE", false, true) {
                        use_req = Some(id.clone());
                    }
                }
                if total == 0 {
                    txt_c("Your bag is empty. Go loot something!", px + pw * 0.5, content_y + 40.0, 15.0 * us, ink);
                }
                if let Some(id) = use_req {
                    self.use_item(&id);
                }
                self.scroll_buttons(px + pw - 90.0 * us, py + ph - 44.0 * us, self.bag_scroll, max_scroll, us);
            }
            _ => {
                let mut craft_req: Option<usize> = None;
                let mut mod_req: Option<u8> = None;
                let mut yy = content_y;
                for (ri, r) in RECIPES.iter().enumerate() {
                    panel_rect(px + 18.0, yy, pw - 36.0, 52.0 * us, col_a(0x1B324C, 0.95), col_a(0x4A7CA8, 0.8));
                    txt(&r.name, px + 30.0, yy + 18.0 * us, 15.0 * us, ink);
                    let mut mats_txt = format!("{} · INT>={}\n", r.desc, r.min_int as i32);
                    let _ = &mut mats_txt;
                    txt(&format!("{}  ·  INT>={:.0}", r.desc, r.min_int), px + 30.0, yy + 36.0 * us, 11.0 * us, col(0x8FB8D8));
                    // material availability
                    let mut mx = px + pw * 0.52;
                    for (id, q) in r.mats {
                        if q <= 0 { continue; }
                        let have = self.item_count(id);
                        let label = format!("{} {}/{}", ITEMS[item_by_id(id)].name, have, q);
                        txt(&label, mx, yy + 18.0 * us, 11.0 * us, if have >= q { col(0x6FC96F) } else { col(0xE86A6A) });
                        mx += tw_est(&label, 11.0 * us) + 14.0;
                    }
                    if self.btn(px + pw - 150.0 * us, yy + 9.0 * us, 132.0 * us, 34.0 * us, "CRAFT", false, true) {
                        craft_req = Some(ri);
                    }
                    yy += 58.0 * us;
                    if yy > py + ph - 120.0 * us {
                        break;
                    }
                }
                // weapon mods for equipped gun
                let eq = self.player.equipped.min(self.player.weapons.len() - 1);
                let (eq_def, eq_mods) = (self.player.weapons[eq].def, self.player.weapons[eq].mods);
                let is_gun = matches!(WEAPONS[eq_def].kind, WeaponKind::Firearm | WeaponKind::Chaos);
                txt(&format!("WEAPON MODS (equipped: {})", WEAPONS[eq_def].name), px + 18.0, yy + 16.0 * us, 13.0 * us, col(0xB07FE8));
                yy += 24.0 * us;
                let mod_defs: [(u8, &str, u32); 3] = [
                    (0, "EXT MAG · 2SCRAP+PART", 1),
                    (1, "SILENCER · 2SCRAP+CLOTH", 2),
                    (2, "SIGHT · SCRAP+CLOTH", 4),
                ];
                for (mk, label, bit) in mod_defs {
                    let owned = eq_mods & bit != 0;
                    let lab = if owned { format!("{} OWNED", label) } else if !is_gun { format!("{} (GUNS ONLY)", label) } else { label.to_string() };
                    if !owned && is_gun && self.btn(px + 18.0, yy, 250.0 * us, 34.0 * us, &lab, false, false) {
                        mod_req = Some(mk);
                    } else {
                        panel_rect(px + 18.0, yy, 250.0 * us, 34.0 * us, col_a(0x1B324C, 0.9), col_a(0x4A7CA8, 0.6));
                        txt_c(&lab, px + 18.0 + 125.0 * us, yy + 22.0 * us, 12.0 * us, if owned { col(0x6FC96F) } else { col(0x7A8898) });
                    }
                    txt("mods are installed instantly (INT craft)", px + 282.0 * us, yy + 22.0 * us, 11.0 * us, col(0x8FB8D8));
                    yy += 40.0 * us;
                }
                if let Some(ri) = craft_req {
                    self.craft_recipe(ri);
                }
                if let Some(mk) = mod_req {
                    self.apply_mod(mk);
                }
            }
        }
    }

    fn scroll_buttons(&mut self, x: f32, y: f32, cur: usize, max_scroll: usize, us: f32) {
        if max_scroll == 0 {
            return;
        }
        if self.btn(x, y, 38.0 * us, 34.0 * us, "^", cur > 0, false) {
            self.bag_scroll = self.bag_scroll.saturating_sub(1);
        }
        if self.btn(x + 44.0 * us, y, 38.0 * us, 34.0 * us, "v", cur < max_scroll, false) {
            self.bag_scroll = (self.bag_scroll + 1).min(max_scroll);
        }
    }

    fn draw_shop(&mut self) {
        let (w, h) = (screen_width(), screen_height());
        let us = (w / 1280.0).min(h / 720.0).clamp(0.55, 1.5).max(0.75);
        draw_rectangle(0.0, 0.0, w, h, Color::new(0.02, 0.04, 0.08, 0.72));
        let bi = match self.shop_bldg {
            Some(v) => v,
            None => {
                self.overlay = Overlay::None;
                return;
            }
        };
        let bld = self.world.buildings[bi].clone();
        let pw = (w * 0.72).clamp(320.0, 780.0);
        let ph = h * 0.84;
        let px = w * 0.5 - pw * 0.5;
        let py = h * 0.5 - ph * 0.5;
        panel_rect(px, py, pw, ph, col_a(0x14283E, 0.98), col(0x6FA8CC));
        let ink = col(0xCFE6F5);
        txt(&bld.name, px + 18.0, py + 32.0 * us, 20.0 * us, col(0xF2B544));
        txt(&format!("{} · Your cash ${} · prices scale with CHARISMA & WANTED", shop_type_name(bld.shop_type), self.player.cash), px + 18.0, py + 56.0 * us, 12.0 * us, col(0x8FB8D8));
        if self.btn(px + pw - 52.0 * us, py + 10.0 * us, 42.0 * us, 36.0 * us, "X", false, false) {
            self.overlay = Overlay::None;
        }
        let content_y = py + 76.0 * us;
        let row_h = 44.0 * us;
        let visible = (((py + ph - content_y - 70.0 * us) / row_h).max(1.0)) as usize;
        let total = self.shop_entries.len();
        let max_scroll = total.saturating_sub(visible);
        if self.bag_scroll > max_scroll {
            self.bag_scroll = max_scroll;
        }
        let entries = self.shop_entries.clone();
        let mut buy_req: Option<usize> = None;
        for (row, e) in entries.iter().skip(self.bag_scroll).take(visible).enumerate() {
            let yy = content_y + row as f32 * row_h;
            panel_rect(px + 18.0, yy, pw - 36.0, row_h - 6.0, col_a(0x1B324C, 0.95), col_a(0x4A7CA8, 0.8));
            txt(&e.label, px + 30.0, yy + 19.0 * us, 15.0 * us, ink);
            if e.weapon >= 0 {
                let wd = &WEAPONS[e.weapon as usize];
                txt(&format!("[{}] {}", wd.rarity.name(), wd.source), px + 30.0 + tw_est(&e.label, 15.0 * us) + 14.0, yy + 19.0 * us, 10.0 * us, col(wd.rarity.color()));
            }
            txt(&format!("${}", e.price), px + pw * 0.68, yy + 19.0 * us, 15.0 * us, col(0xFFE8A0));
            if self.btn(px + pw - 118.0 * us, yy + 6.0 * us, 100.0 * us, row_h - 18.0 * us, "BUY", false, true) {
                buy_req = Some(self.bag_scroll + row);
            }
        }
        if let Some(ei) = buy_req {
            self.buy_entry(ei);
        }
        let by = py + ph - 62.0 * us;
        if self.btn(px + 18.0, by, 200.0 * us, 44.0 * us, "SELL JUNK+LOOT", false, false) {
            self.sell_valuables();
        }
        let rob_label = if bld.rob_cooldown > 0.0 { "REGISTER EMPTY" } else { "ROB REGISTER!" };
        if self.btn(px + 230.0 * us, by, 210.0 * us, 44.0 * us, &rob_label, bld.rob_cooldown <= 0.0, false) {
            self.rob_shop();
        }
        if self.btn(px + pw - 118.0 * us, by, 100.0 * us, 44.0 * us, "LEAVE", true, true) {
            self.overlay = Overlay::None;
        }
        self.scroll_buttons(px + pw - 90.0 * us, py + ph - 110.0 * us, self.bag_scroll, max_scroll, us);
    }

    fn draw_dialog(&mut self) {
        let (w, h) = (screen_width(), screen_height());
        let us = (w / 1280.0).min(h / 720.0).clamp(0.55, 1.5).max(0.75);
        draw_rectangle(0.0, 0.0, w, h, Color::new(0.02, 0.04, 0.08, 0.45));
        let ni = match self.dialog_npc {
            Some(id) => match self.npc_index_by_id(id) {
                Some(v) => v,
                None => {
                    self.overlay = Overlay::None;
                    return;
                }
            },
            None => {
                self.overlay = Overlay::None;
                return;
            }
        };
        let npc = self.npcs[ni].clone();
        let pw = (w * 0.80).clamp(320.0, 840.0);
        let ph = 236.0 * us.max(0.85);
        let px = w * 0.5 - pw * 0.5;
        let py = h - ph - 14.0;
        panel_rect(px, py, pw, ph, col_a(0x14283E, 0.98), col(0x6FA8CC));
        // portrait
        let app = npc.appearance.clone();
        let dp = DrawParams::default();
        draw_character(px + 62.0 * us.max(0.85), py + ph - 18.0, 1.7 * us.max(0.85), &app, std::f32::consts::FRAC_PI_2, self.run_time * 1.5, false, &dp);
        let role_name = match npc.role {
            ROLE_POLICE => "POLICE OFFICER",
            ROLE_GANGSTER => if npc.faction == 1 { "RED GANGSTER" } else if npc.faction == 2 { "BLUE GANGSTER" } else { "THUG" },
            ROLE_SHOPKEEPER => "SHOPKEEPER",
            ROLE_RICH => "RICH CIVILIAN",
            ROLE_WORKER => "WORKER",
            ROLE_MEDIC => "MEDIC",
            ROLE_LUNATIC => "ARMED LUNATIC",
            ROLE_HUNTER => "BOUNTY HUNTER",
            _ => "CIVILIAN",
        };
        let ink = col(0xCFE6F5);
        draw_rectangle(px + 118.0 * us.max(0.85), py + 10.0 * us.max(0.85), tw_est(&npc.name, 15.0 * us.max(0.85)) + tw_est(role_name, 10.0 * us.max(0.85)) + 30.0, 26.0 * us.max(0.85), col(0x1E3448));
        txt(&npc.name, px + 128.0 * us.max(0.85), py + 28.0 * us.max(0.85), 15.0 * us.max(0.85), col(0xF2B544));
        txt(role_name, px + 128.0 * us.max(0.85) + tw_est(&npc.name, 15.0 * us.max(0.85)) + 12.0, py + 28.0 * us.max(0.85), 10.0 * us.max(0.85), col(0x8FB8D8));
        draw_wrapped(&self.dialog_text.clone(), px + 118.0 * us.max(0.85), py + 58.0 * us.max(0.85), pw - 140.0 * us.max(0.85), 15.0 * us.max(0.85), ink);
        // options
        let opt2 = if npc.role == ROLE_POLICE { "BRIBE?" } else { "BEG" };
        let opts = ["CHAT", "JOB", opt2, "THREAT", "LEAVE"];
        let bw0 = (pw - 40.0) / 5.0;
        let mut chosen: Option<usize> = None;
        for (i, o) in opts.iter().enumerate() {
            if self.btn(px + 14.0 + i as f32 * (bw0 + 6.0), py + ph - 52.0 * us.max(0.85), bw0, 40.0 * us.max(0.85), o, i == 4, false) {
                chosen = Some(i);
            }
        }
        if let Some(i) = chosen {
            self.dialog_option(i);
        }
    }

    fn draw_perks(&mut self) {
        let (w, h) = (screen_width(), screen_height());
        let us = (w / 1280.0).min(h / 720.0).clamp(0.55, 1.5).max(0.75);
        draw_rectangle(0.0, 0.0, w, h, Color::new(0.02, 0.04, 0.08, 0.72));
        let pw = (w * 0.84).clamp(340.0, 900.0);
        let ph = h * 0.88;
        let px = w * 0.5 - pw * 0.5;
        let py = h * 0.5 - ph * 0.5;
        panel_rect(px, py, pw, ph, col_a(0x14283E, 0.98), col(0x6FA8CC));
        let ink = col(0xCFE6F5);
        txt(&format!("CHARACTER — {} · LEVEL {}", self.player.name, self.player.level), px + 18.0, py + 32.0 * us, 19.0 * us, col(0xF2B544));
        // xp bar
        let need = 90.0 * (self.player.level as f32).powf(1.3);
        draw_rectangle(px + 18.0, py + 44.0 * us, pw * 0.45, 12.0 * us, col(0x0E1E30));
        draw_rectangle(px + 18.0, py + 44.0 * us, pw * 0.45 * (self.player.xp / need).clamp(0.0, 1.0), 12.0 * us, col(0xB07FE8));
        txt(&format!("XP {:.0}/{:.0} · PERK POINTS: {}", self.player.xp, need, self.player.perk_points), px + pw * 0.45 + 28.0, py + 55.0 * us, 13.0 * us, ink);
        if self.btn(px + pw - 130.0 * us, py + 10.0 * us, 112.0 * us, 38.0 * us, "RESUME", true, true) {
            self.overlay = Overlay::None;
        }
        // stats left column
        let sx0 = px + 18.0;
        let sw2 = pw * 0.44;
        txt("STATS (UNCAPPED — train, read, eat, drive!)", sx0, py + 82.0 * us, 13.0 * us, col(0x8FB8D8));
        for i in 0..9 {
            let yy = py + (104.0 + i as f32 * 34.0) * us;
            let v = self.player.stats[i];
            let need2 = 8.0 + v * 1.4;
            let mut eff = format!("{:.1}", v);
            let buff: f32 = self.player.buffs.iter().filter(|(s, _, _)| *s == i).map(|(_, a, _)| *a).sum();
            if buff != 0.0 {
                eff = format!("{:.1} ({:+.1})", v, buff);
            }
            txt(STAT_NAMES[i], sx0, yy + 13.0 * us, 13.0 * us, ink);
            draw_rectangle(sx0 + 130.0 * us, yy + 6.0 * us, sw2 - 220.0 * us, 9.0 * us, col(0x0E1E30));
            draw_rectangle(sx0 + 130.0 * us, yy + 6.0 * us, (sw2 - 220.0 * us) * (self.player.stat_prog[i] / need2).clamp(0.0, 1.0), 9.0 * us, col(0x5FA8E8));
            txt_r(&eff, sx0 + sw2 - 6.0, yy + 13.0 * us, 13.0 * us, col(0xFFE8A0));
        }
        txt("Train: park GYMS · Read books · Eat buff foods · Drive far", sx0, py + (104.0 + 9.0 * 34.0 + 8.0) * us, 11.0 * us, col(0x8FB8D8));
        // reputation
        let ry = py + (104.0 + 9.0 * 34.0 + 34.0) * us;
        txt("REPUTATION", sx0, ry + 12.0 * us, 13.0 * us, col(0x8FB8D8));
        let rep_names = ["POLICE", "RED GANG", "BLUE GANG", "CIVILIANS", "WORKERS"];
        for i in 0..5 {
            let yy = ry + (22.0 + i as f32 * 22.0) * us;
            let v = self.player.reputation[i];
            txt(rep_names[i], sx0, yy + 11.0 * us, 12.0 * us, ink);
            let mid = sx0 + 150.0 * us;
            draw_rectangle(mid - 70.0 * us, yy + 4.0 * us, 140.0 * us, 8.0 * us, col(0x0E1E30));
            if v >= 0.0 {
                draw_rectangle(mid, yy + 4.0 * us, 70.0 * us * (v / 100.0), 8.0 * us, col(0x6FC96F));
            } else {
                draw_rectangle(mid - 70.0 * us * (-v / 100.0), yy + 4.0 * us, 70.0 * us * (-v / 100.0), 8.0 * us, col(0xE86A6A));
            }
            txt(&format!("{:+.0}", v), mid + 78.0 * us, yy + 11.0 * us, 12.0 * us, if v >= 0.0 { col(0x6FC96F) } else { col(0xE86A6A) });
        }
        // perks right column
        let px2 = px + pw * 0.52;
        let pw2 = pw * 0.45;
        txt("PERKS", px2, py + 82.0 * us, 13.0 * us, col(0x8FB8D8));
        let mut buy_req: Option<String> = None;
        for (i, perk) in PERKS.iter().enumerate() {
            let yy = py + (104.0 + i as f32 * 40.0) * us;
            if yy > py + ph - 50.0 * us {
                break;
            }
            let owned = self.has_perk(perk.id);
            panel_rect(px2, yy, pw2, 36.0 * us, col_a(0x1B324C, 0.95), col_a(0x4A7CA8, 0.7));
            txt(perk.name, px2 + 12.0, yy + 15.0 * us, 13.0 * us, if owned { col(0xF2B544) } else { ink });
            txt(perk.desc, px2 + 12.0, yy + 30.0 * us, 10.0 * us, col(0x8FB8D8));
            if owned {
                txt_r("OWNED", px2 + pw2 - 12.0, yy + 16.0 * us, 12.0 * us, col(0x6FC96F));
            } else if self.btn(px2 + pw2 - 84.0 * us, yy + 5.0 * us, 72.0 * us, 26.0 * us, "BUY 1PT", self.player.perk_points > 0, false) {
                buy_req = Some(perk.id.to_string());
            }
        }
        if let Some(id) = buy_req {
            if self.player.perk_points > 0 {
                self.player.perk_points -= 1;
                self.player.perks.push(id.clone());
                self.toast(&format!("Perk learned: {}", PERKS.iter().find(|p| p.id == id).map(|p| p.name).unwrap_or("?")));
                self.play(SND_LEVELUP);
                self.player.max_hp = self.derived_max_hp();
            }
        }
    }

    fn draw_pause(&mut self) {
        let (w, h) = (screen_width(), screen_height());
        let us = (w / 1280.0).min(h / 720.0).clamp(0.55, 1.5).max(0.75);
        draw_rectangle(0.0, 0.0, w, h, Color::new(0.02, 0.04, 0.08, 0.66));
        let pw = 360.0 * us.max(0.85);
        let ph = 500.0 * us.max(0.85);
        let px = w * 0.5 - pw * 0.5;
        let py = h * 0.5 - ph * 0.5;
        panel_rect(px, py, pw, ph, col_a(0x14283E, 0.98), col(0x6FA8CC));
        txt_c("PAUSED", w * 0.5, py + 44.0 * us.max(0.85), 28.0 * us.max(0.85), col(0xF2B544));
        txt_c(&format!("{} · LV {} · ${}", self.player.name, self.player.level, self.player.cash), w * 0.5, py + 70.0 * us.max(0.85), 14.0 * us.max(0.85), col(0xCFE6F5));
        let bw2 = pw - 48.0 * us.max(0.85);
        let bx = px + 24.0 * us.max(0.85);
        let mut yy = py + 92.0 * us.max(0.85);
        let bh3 = 46.0 * us.max(0.85);
        let mut action: Option<u8> = None;
        let labels = [
            "RESUME",
            "CHARACTER & PERKS",
            &format!("SAVE SLOT 1 {}", if self.save_data[1].is_some() { "(READY)" } else { "(EMPTY)" }),
            &format!("SAVE SLOT 2 {}", if self.save_data[2].is_some() { "(READY)" } else { "(EMPTY)" }),
            &format!("SAVE SLOT 3 {}", if self.save_data[3].is_some() { "(READY)" } else { "(EMPTY)" }),
            "SETTINGS",
            if self.show_help { "HIDE HELP" } else { "HELP" },
            "SAVE & QUIT TO TITLE",
        ];
        for (i, lab) in labels.iter().enumerate() {
            if self.btn(bx, yy, bw2, bh3, lab, i == 0, false) {
                action = Some(i as u8);
            }
            yy += bh3 + 10.0 * us.max(0.85);
        }
        if self.show_help {
            let hw = (w * 0.42).clamp(300.0, 540.0);
            let hx = if px + pw + hw + 20.0 < w { px + pw + 16.0 } else { px - hw - 16.0 };
            self.draw_help_panel(hx.max(8.0), py, hw, ph);
        }
        match action {
            Some(0) => self.overlay = Overlay::None,
            Some(1) => self.overlay = Overlay::Perks,
            Some(2) => {
                self.request_save(1);
                self.toast("Saved to slot 1");
            }
            Some(3) => {
                self.request_save(2);
                self.toast("Saved to slot 2");
            }
            Some(4) => {
                self.request_save(3);
                self.toast("Saved to slot 3");
            }
            Some(5) => {
                self.settings_from_pause = true;
                self.screen = Screen::Settings;
            }
            Some(6) => {
                self.show_help = !self.show_help;
            }
            Some(7) => {
                self.request_save(0);
                self.overlay = Overlay::None;
                self.screen = Screen::Title;
            }
            _ => {}
        }
    }

    fn draw_busted(&mut self) {
        let (w, h) = (screen_width(), screen_height());
        let us = (w / 1280.0).min(h / 720.0).clamp(0.55, 1.5).max(0.75);
        draw_rectangle(0.0, 0.0, w, h, Color::new(0.08, 0.02, 0.02, 0.78));
        let busted = self.player.death_busted;
        txt_c(if busted { "BUSTED!" } else { "WASTED!" }, w * 0.5, h * 0.38, 64.0 * us, if busted { col(0x5FA8E8) } else { col(0xE86A6A) });
        let mins = (self.run_time / 60.0) as i32;
        let secs = (self.run_time % 60.0) as i32;
        let sub = if busted {
            "The cops dragged you downtown. Bail + fines hurt."
        } else {
            "St. Chaos Hospital sends its regards (and a bill)."
        };
        txt_c(sub, w * 0.5, h * 0.38 + 44.0 * us, 17.0 * us, col(0xCFE6F5));
        txt_c(&format!("{} · LEVEL {} · ${} · SURVIVED {:02}:{:02}", self.player.name, self.player.level, self.player.cash, mins, secs), w * 0.5, h * 0.38 + 76.0 * us, 15.0 * us, col(0xFFE8A0));
        if self.btn(w * 0.5 - 150.0 * us, h * 0.38 + 110.0 * us, 300.0 * us, 54.0 * us, "BACK TO THE STREETS", true, true) {
            self.respawn_after_busted();
        }
    }

    fn draw(&mut self) {
        match self.screen {
            Screen::Title => self.draw_title(),
            Screen::Creator => self.draw_creator(),
            Screen::Credits => self.draw_credits(),
            Screen::Settings => self.draw_settings(),
            Screen::Playing => {
                self.draw_world();
                self.draw_hud();
                match self.overlay {
                    Overlay::Bag => self.draw_bag(),
                    Overlay::Shop => self.draw_shop(),
                    Overlay::Dialog => self.draw_dialog(),
                    Overlay::Perks => self.draw_perks(),
                    Overlay::Pause => self.draw_pause(),
                    Overlay::Busted => self.draw_busted(),
                    Overlay::None => {}
                }
            }
        }
    }
}

// ------------------------------------------------------------------ entry point
pub async fn run() {
    set_pc_assets_folder("assets");
    let mut g = Game::new();

    // transparent PNG touch buttons (assets/buttons/<category>/...)
    let tex_paths: [&str; 21] = [
        "buttons/joystick/stick_base.png",
        "buttons/joystick/stick_knob.png",
        "buttons/joystick/aim_base.png",
        "buttons/combat/melee.png",
        "buttons/combat/reload.png",
        "buttons/combat/dodge.png",
        "buttons/combat/grenade.png",
        "buttons/combat/swap_weapon.png",
        "buttons/world/interact.png",
        "buttons/world/loot.png",
        "buttons/world/enter_vehicle.png",
        "buttons/world/exit_vehicle.png",
        "buttons/world/pickup_prop.png",
        "buttons/world/craft_mod.png",
        "buttons/world/repair_kit.png",
        "buttons/vehicle/gas.png",
        "buttons/vehicle/brake.png",
        "buttons/vehicle/drift.png",
        "buttons/hud/heal.png",
        "buttons/hud/pause.png",
        "buttons/hud/weapon_slot.png",
    ];
    let mut texs: Vec<Option<Texture2D>> = Vec::new();
    for p in tex_paths {
        match load_texture(p).await {
            Ok(t) => texs.push(Some(t)),
            Err(_) => texs.push(None),
        }
    }
    g.tex = texs;

    let snd_paths: [&str; 14] = [
        "sfx/ui_click.wav",
        "sfx/shoot.wav",
        "sfx/shoot_big.wav",
        "sfx/explosion.wav",
        "sfx/hit.wav",
        "sfx/swing.wav",
        "sfx/hurt.wav",
        "sfx/reload.wav",
        "sfx/pickup.wav",
        "sfx/coin.wav",
        "sfx/cash.wav",
        "sfx/levelup.wav",
        "sfx/throw.wav",
        "music/music_loop.wav",
    ];
    let mut snds: Vec<Option<Sound>> = Vec::new();
    for p in snd_paths {
        match load_sound(p).await {
            Ok(s) => snds.push(Some(s)),
            Err(_) => snds.push(None),
        }
    }
    g.snd = snds;

    // existing saves (for title status + PLAY continue)
    for slot in 0..4i32 {
        if let Ok(bytes) = load_file(&save_filename(slot)).await {
            if let Ok(s) = String::from_utf8(bytes) {
                if s.contains("chaos_save=1") {
                    g.save_data[slot as usize] = Some(s);
                }
            }
        }
    }

    loop {
        if g.should_quit {
            break;
        }
        let dt = get_frame_time().min(0.033).max(0.001);
        g.poll_input();
        g.update(dt);
        g.draw();
        if g.should_quit {
            break;
        }
        if let Some((slot, data)) = g.pending_save.take() {
            let _ = std::fs::write(&save_filename(slot), data.as_bytes());
        }
        if !g.pending_deletes.is_empty() {
            let files: Vec<String> = g.pending_deletes.drain(..).collect();
            for f in files {
                let _ = std::fs::remove_file(&f);
            }
        }
        next_frame().await;
    }
}
