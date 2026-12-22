//! Procedural city: 8 districts, destructible buildings/props, vehicles,
//! exercise stations and the road network. Deterministic from a seed.

#![allow(dead_code)]

use crate::data::Rng;
use macroquad::prelude::*;

pub const WORLD_W: f32 = 3200.0;
pub const WORLD_H: f32 = 2400.0;
pub const ROAD_STEP: f32 = 400.0;
pub const ROAD_W: f32 = 88.0;

// ---------------------------------------------------------------- districts
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum District {
    Downtown,
    Slums,
    Luxury,
    Industrial,
    Park,
    Suburban,
    Port,
    Military,
}

impl District {
    pub fn name(self) -> &'static str {
        match self {
            District::Downtown => "Downtown / Commercial Core",
            District::Slums => "The Slums / The Trenches",
            District::Luxury => "Luxury Heights",
            District::Industrial => "Industrial Wastes & Refineries",
            District::Park => "Central Park & Civic Commons",
            District::Suburban => "Suburban Sprawl & Retail Strips",
            District::Port => "Port of Chaos / Shipping Docks",
            District::Military => "Military Red Zone",
        }
    }
    pub fn ground_color(self) -> Color {
        match self {
            District::Downtown => Color::new(0.42, 0.45, 0.48, 1.0),
            District::Slums => Color::new(0.45, 0.38, 0.30, 1.0),
            District::Luxury => Color::new(0.55, 0.62, 0.48, 1.0),
            District::Industrial => Color::new(0.40, 0.36, 0.33, 1.0),
            District::Park => Color::new(0.36, 0.58, 0.32, 1.0),
            District::Suburban => Color::new(0.50, 0.58, 0.42, 1.0),
            District::Port => Color::new(0.44, 0.44, 0.42, 1.0),
            District::Military => Color::new(0.48, 0.50, 0.40, 1.0),
        }
    }
}

pub fn district_at(x: f32, y: f32) -> District {
    use District::*;
    if x >= 2550.0 && y >= 1850.0 { return Port; }
    if x >= 1350.0 && x < 2300.0 && y < 320.0 { return Military; }
    if x >= 1200.0 && x < 2050.0 && y >= 380.0 && y < 1150.0 { return Park; }
    if x < 1250.0 && y < 800.0 { return Luxury; }
    if x >= 2350.0 && y < 900.0 { return Suburban; }
    if x < 1300.0 && y >= 1500.0 { return Slums; }
    if x >= 2100.0 && y >= 1500.0 { return Industrial; }
    if x >= 1500.0 && x < 2500.0 && y >= 700.0 && y < 1700.0 { return Downtown; }
    if y >= 1500.0 && x < 2100.0 { return Slums; }
    if x >= 2100.0 { return Industrial; }
    Downtown
}

// ---------------------------------------------------------------- buildings
pub const BLD_HOUSE: u8 = 0;
pub const BLD_APARTMENT: u8 = 1;
pub const BLD_SHOP: u8 = 2;
pub const BLD_OFFICE: u8 = 3;
pub const BLD_FACTORY: u8 = 4;
pub const BLD_VILLA: u8 = 5;
pub const BLD_SHACK: u8 = 6;
pub const BLD_WAREHOUSE: u8 = 7;
pub const BLD_SPECIAL: u8 = 8;

pub const SHOP_GENERAL: u8 = 0;
pub const SHOP_GUN: u8 = 1;
pub const SHOP_SPORTS: u8 = 2;
pub const SHOP_HARDWARE: u8 = 3;
pub const SHOP_RESTAURANT: u8 = 4;
pub const SHOP_BOOKS: u8 = 5;
pub const SHOP_CLOTHING: u8 = 6;
pub const SHOP_BLACKMARKET: u8 = 7;
pub const SHOP_HUNTING: u8 = 8;
pub const SHOP_CAFE: u8 = 9;

pub fn shop_type_name(t: u8) -> &'static str {
    match t {
        SHOP_GUN => "Illegal Gun Shop",
        SHOP_SPORTS => "Sports Store",
        SHOP_HARDWARE => "Hardware Store",
        SHOP_RESTAURANT => "Restaurant",
        SHOP_BOOKS => "Bookshop",
        SHOP_CLOTHING => "Clothing Store",
        SHOP_BLACKMARKET => "Black Market",
        SHOP_HUNTING => "Hunting Shop",
        SHOP_CAFE => "Cafe",
        _ => "General Store",
    }
}

#[derive(Clone, Debug)]
pub struct Building {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub kind: u8,
    pub shop_type: u8,
    pub name: String,
    pub roof: u32,
    pub wall: u32,
    pub sign: u32,
    pub hp: f32,
    pub max_hp: f32,
    pub destroyed: bool,
    pub rob_cooldown: f32,
    pub seed: u32,
}

impl Building {
    pub fn door_x(&self) -> f32 { self.x + self.w * 0.5 }
    pub fn door_y(&self) -> f32 { self.y + self.h + 14.0 }
    pub fn cx(&self) -> f32 { self.x + self.w * 0.5 }
    pub fn cy(&self) -> f32 { self.y + self.h * 0.5 }
}

#[derive(Clone, Debug)]
pub struct Prop {
    pub x: f32,
    pub y: f32,
    pub kind: u8, // 0 crate 1 trashbin 2 dumpster 3 lamp 4 hydrant 5 barrier 6 cone
                 // 7 chair 8 gas tank 9 tree 10 bench 11 container 12 barrel
                 // 13 statue 14 tire stack 15 sign post 16 extinguisher pickup
    pub hp: f32,
    pub max_hp: f32,
    pub broken: bool,
    pub cooldown: f32,
    pub seed: u32,
}

impl Prop {
    pub fn radius(&self) -> f32 {
        match self.kind {
            2 => 26.0,
            9 => 15.0,
            11 => 34.0,
            13 => 26.0,
            _ => 12.0,
        }
    }
    pub fn solid(&self) -> bool {
        !self.broken && matches!(self.kind, 0 | 1 | 2 | 3 | 9 | 11 | 12 | 13 | 14)
    }
}

#[derive(Clone, Debug)]
pub struct Station {
    pub x: f32,
    pub y: f32,
    pub kind: u8, // 0 punch bag 1 treadmill 2 weights 3 bookshelf 4 bench
    pub name: &'static str,
}

#[derive(Clone, Debug)]
pub struct Vehicle {
    pub x: f32,
    pub y: f32,
    pub angle: f32,
    pub vx: f32,
    pub vy: f32,
    pub kind: u8, // 0 sedan 1 taxi 2 pickup 3 van 4 armored 5 police 6 truck 7 moto 8 sports 9 hatch
    pub color: u32,
    pub hp: f32,
    pub max_hp: f32,
    pub driver_npc: i32, // index into npcs or -1
    pub parked: bool,
    pub throttle: f32,
    pub steering: f32,
    pub smoke_t: f32,
    pub wrecked: bool,
}

pub fn vehicle_name(kind: u8) -> &'static str {
    match kind {
        1 => "Taxi",
        2 => "Pickup Truck",
        3 => "Delivery Van",
        4 => "Armored Van",
        5 => "Police Cruiser",
        6 => "Cargo Truck",
        7 => "Motorcycle",
        8 => "Sports Car",
        9 => "Hatchback",
        _ => "Sedan",
    }
}

pub fn vehicle_dims(kind: u8) -> (f32, f32) {
    match kind {
        2 => (66.0, 30.0),
        3 => (72.0, 32.0),
        4 => (76.0, 34.0),
        5 => (64.0, 30.0),
        6 => (88.0, 34.0),
        7 => (40.0, 14.0),
        8 => (66.0, 28.0),
        _ => (62.0, 29.0),
    }
}

pub fn vehicle_max_hp(kind: u8) -> f32 {
    match kind {
        4 => 900.0,
        6 => 700.0,
        5 => 550.0,
        7 => 220.0,
        8 => 420.0,
        _ => 450.0,
    }
}

// ---------------------------------------------------------------- world
#[derive(Clone)]
pub struct World {
    pub buildings: Vec<Building>,
    pub props: Vec<Prop>,
    pub stations: Vec<Station>,
    pub seed: u64,
}

const SHOP_NAMES: &[&str] = &[
    "Neon Noodles", "PAWMART 24/7", "Kickz & Co.", "Bookworm Nook", "RUST HARDWARE",
    "Taco Mayhem", "VELVET THREADS", "Gun Runner", "Hunting Lodge Supply", "Cloud Nine Cafe",
    "Dollar Zone", "PULSE ELECTRONICS", "Green Bowl Diner", "Iron & Oak Tools",
];

impl World {
    pub fn generate(seed: u64) -> World {
        let mut rng = Rng::new(seed);
        let mut world = World {
            buildings: Vec::new(),
            props: Vec::new(),
            stations: Vec::new(),
            seed,
        };

        // blocks between roads
        let mut by = ROAD_W * 0.5;
        while by < WORLD_H - 100.0 {
            let mut bx = ROAD_W * 0.5;
            while bx < WORLD_W - 100.0 {
                let bw = ROAD_STEP - ROAD_W;
                let cx = bx + bw * 0.5;
                let cy = by + bw * 0.5;
                let d = district_at(cx, cy);
                match d {
                    District::Park => {
                        // trees, benches, paths; exercise corner
                        for _ in 0..7 {
                            world.props.push(Prop {
                                x: bx + rng.range(30.0, bw - 30.0),
                                y: by + rng.range(30.0, bw - 30.0),
                                kind: 9, hp: 60.0, max_hp: 60.0, broken: false,
                                cooldown: 0.0, seed: rng.next_u64() as u32,
                            });
                        }
                        for _ in 0..3 {
                            world.props.push(Prop {
                                x: bx + rng.range(40.0, bw - 40.0),
                                y: by + rng.range(40.0, bw - 40.0),
                                kind: 10, hp: 50.0, max_hp: 50.0, broken: false,
                                cooldown: 0.0, seed: rng.next_u64() as u32,
                            });
                        }
                    }
                    District::Port => {
                        // container rows + warehouse handled below
                        for i in 0..4 {
                            for j in 0..2 {
                                world.props.push(Prop {
                                    x: bx + 50.0 + i as f32 * 78.0,
                                    y: by + 60.0 + j as f32 * 110.0,
                                    kind: 11, hp: 260.0, max_hp: 260.0, broken: false,
                                    cooldown: 0.0,
                                    seed: rng.int(0, 100000) as u32,
                                });
                            }
                        }
                        if rng.chance(0.6) {
                            world.push_building(&mut rng, bx + 30.0, by + 190.0, 190.0, 90.0, BLD_WAREHOUSE, SHOP_GENERAL, d);
                        }
                    }
                    District::Military => {
                        if rng.chance(0.75) {
                            world.push_building(&mut rng, bx + 24.0, by + 30.0, 150.0, 100.0, BLD_WAREHOUSE, SHOP_GENERAL, d);
                        }
                        for _ in 0..3 {
                            world.props.push(Prop {
                                x: bx + rng.range(20.0, bw - 20.0),
                                y: by + rng.range(10.0, 40.0),
                                kind: 5, hp: 120.0, max_hp: 120.0, broken: false,
                                cooldown: 0.0, seed: rng.next_u64() as u32,
                            });
                        }
                    }
                    _ => {
                        // 2x2 lots
                        let lot = bw * 0.5;
                        for gy in 0..2 {
                            for gx in 0..2 {
                                if !rng.chance(0.86) {
                                    continue;
                                }
                                let lx = bx + gx as f32 * lot;
                                let ly = by + gy as f32 * lot;
                                let inset = match d {
                                    District::Luxury => 26.0,
                                    District::Slums => 14.0,
                                    _ => 12.0,
                                };
                                let w = lot - inset * 2.0 - rng.range(0.0, 26.0);
                                let h = lot - inset * 2.0 - rng.range(0.0, 26.0);
                                let (kind, shop) = pick_building_kind(&mut rng, d);
                                let bx_off = rng.range(0.0, 8.0);
                                world.push_building(&mut rng, lx + inset + bx_off, ly + inset, w.max(70.0), h.max(64.0), kind, shop, d);
                            }
                        }
                    }
                }
                bx += ROAD_STEP;
            }
            by += ROAD_STEP;
        }

        // street furniture scattered along sidewalks
        for _ in 0..420 {
            let vertical = rng.chance(0.5);
            let (x, y) = if vertical {
                let rx = (rng.int(0, 7) as f32) * ROAD_STEP + rng.pick(&[-ROAD_W * 0.5 - 14.0, ROAD_W * 0.5 + 14.0]);
                (rx + rng.range(-8.0, 8.0), rng.range(30.0, WORLD_H - 30.0))
            } else {
                let ry = (rng.int(0, 5) as f32) * ROAD_STEP + rng.pick(&[-ROAD_W * 0.5 - 14.0, ROAD_W * 0.5 + 14.0]);
                (rng.range(30.0, WORLD_W - 30.0), ry + rng.range(-8.0, 8.0))
            };
            if x < 50.0 || y < 50.0 || x > WORLD_W - 50.0 || y > WORLD_H - 50.0 {
                continue;
            }
            let roll = rng.range(0.0, 1.0);
            let kind = if roll < 0.30 { 1 } else if roll < 0.42 { 3 }
                else if roll < 0.52 { 2 } else if roll < 0.62 { 0 }
                else if roll < 0.70 { 4 } else if roll < 0.78 { 6 }
                else if roll < 0.85 { 5 } else if roll < 0.92 { 12 } else { 14 };
            let hp = match kind { 2 => 180.0, 3 => 90.0, 8 => 40.0, _ => 70.0 };
            world.props.push(Prop {
                x, y, kind, hp, max_hp: hp, broken: false, cooldown: 0.0,
                seed: rng.next_u64() as u32,
            });
        }
        // explosive gas tanks clustered in industrial areas & petrol corners
        for _ in 0..26 {
            let d = District::Industrial;
            let _ = d;
            let x = rng.range(2150.0, WORLD_W - 120.0);
            let y = rng.range(1550.0, WORLD_H - 120.0);
            world.props.push(Prop {
                x, y, kind: 8, hp: 35.0, max_hp: 35.0, broken: false,
                cooldown: 0.0, seed: rng.next_u64() as u32,
            });
        }
        // downtown statue (destructible landmark)
        world.props.push(Prop {
            x: 1840.0, y: 1310.0, kind: 13, hp: 500.0, max_hp: 500.0,
            broken: false, cooldown: 0.0, seed: 777,
        });

        // exercise stations in the park + a few street corners
        world.stations.push(Station { x: 1420.0, y: 980.0, kind: 0, name: "Punch Bag" });
        world.stations.push(Station { x: 1500.0, y: 980.0, kind: 1, name: "Treadmill" });
        world.stations.push(Station { x: 1580.0, y: 980.0, kind: 2, name: "Free Weights" });
        world.stations.push(Station { x: 1660.0, y: 980.0, kind: 4, name: "Park Bench" });
        world.stations.push(Station { x: 400.0, y: 1900.0, kind: 0, name: "Punch Bag" });
        world.stations.push(Station { x: 480.0, y: 1900.0, kind: 2, name: "Free Weights" });

        // special locations (clear overlapping generated buildings first)
        world.add_special(&mut rng, 1180.0, 880.0, 200.0, 130.0, "IRON PARADISE GYM", BLD_SPECIAL, SHOP_GENERAL);
        world.add_special(&mut rng, 2140.0, 1010.0, 180.0, 120.0, "CENTRAL LIBRARY", BLD_SPECIAL, SHOP_BOOKS);
        world.add_special(&mut rng, 1760.0, 1060.0, 210.0, 140.0, "METRO POLICE HQ", BLD_SPECIAL, SHOP_GENERAL);
        world.add_special(&mut rng, 1560.0, 720.0, 170.0, 120.0, "ST. CHAOS HOSPITAL", BLD_SPECIAL, SHOP_GENERAL);

        world
    }

    fn push_building(&mut self, rng: &mut Rng, x: f32, y: f32, w: f32, h: f32, kind: u8, shop: u8, d: District) {
        let (roof, wall, sign) = building_colors(rng, kind, d);
        let hp = building_hp(kind, w, h);
        let name = if kind == BLD_SHOP {
            SHOP_NAMES[rng.idx(SHOP_NAMES.len())].to_string()
        } else {
            match kind {
                BLD_OFFICE => "OFFICE TOWER".to_string(),
                BLD_FACTORY => "FACTORY".to_string(),
                BLD_WAREHOUSE => "WAREHOUSE".to_string(),
                BLD_VILLA => "MANSION".to_string(),
                BLD_SHACK => "SHACK".to_string(),
                BLD_APARTMENT => "APARTMENTS".to_string(),
                _ => "RESIDENCE".to_string(),
            }
        };
        self.buildings.push(Building {
            x, y, w, h, kind, shop_type: shop, name, roof, wall, sign,
            hp, max_hp: hp, destroyed: false, rob_cooldown: 0.0,
            seed: rng.next_u64() as u32,
        });
    }

    fn add_special(&mut self, rng: &mut Rng, x: f32, y: f32, w: f32, h: f32, name: &str, kind: u8, shop: u8) {
        self.buildings.retain(|b| {
            let overlap = b.x < x + w && b.x + b.w > x && b.y < y + h && b.y + b.h > y;
            !overlap
        });
        let (roof, wall, sign) = building_colors(rng, BLD_OFFICE, District::Downtown);
        let hp = 1400.0;
        self.buildings.push(Building {
            x, y, w, h, kind, shop_type: shop,
            name: name.to_string(), roof, wall, sign,
            hp, max_hp: hp, destroyed: false, rob_cooldown: 0.0,
            seed: rng.next_u64() as u32,
        });
        // bookshelf station at the library door
        if name.contains("LIBRARY") {
            self.stations.push(Station { x: x + w * 0.5 - 30.0, y: y + h + 30.0, kind: 3, name: "Bookshelf" });
        }
        if name.contains("GYM") {
            self.stations.push(Station { x: x + w * 0.5, y: y + h + 34.0, kind: 0, name: "Punch Bag" });
            self.stations.push(Station { x: x + w * 0.5 + 70.0, y: y + h + 34.0, kind: 2, name: "Free Weights" });
        }
    }

    pub fn building_at(&self, x: f32, y: f32) -> Option<usize> {
        self.buildings.iter().position(|b| {
            !b.destroyed && x >= b.x && x <= b.x + b.w && y >= b.y && y <= b.y + b.h
        })
    }
}

fn pick_building_kind(rng: &mut Rng, d: District) -> (u8, u8) {
    use District::*;
    let r = rng.range(0.0, 1.0);
    match d {
        Downtown => {
            if r < 0.30 { (BLD_OFFICE, SHOP_GENERAL) }
            else if r < 0.62 { (BLD_SHOP, pick_shop(rng, d)) }
            else if r < 0.85 { (BLD_APARTMENT, SHOP_GENERAL) }
            else { (BLD_HOUSE, SHOP_GENERAL) }
        }
        Slums => {
            if r < 0.45 { (BLD_SHACK, SHOP_GENERAL) }
            else if r < 0.68 { (BLD_HOUSE, SHOP_GENERAL) }
            else if r < 0.85 { (BLD_SHOP, pick_shop(rng, d)) }
            else { (BLD_WAREHOUSE, SHOP_GENERAL) }
        }
        Luxury => {
            if r < 0.55 { (BLD_VILLA, SHOP_GENERAL) }
            else if r < 0.72 { (BLD_HOUSE, SHOP_GENERAL) }
            else if r < 0.88 { (BLD_SHOP, pick_shop(rng, d)) }
            else { (BLD_APARTMENT, SHOP_GENERAL) }
        }
        Industrial => {
            if r < 0.42 { (BLD_FACTORY, SHOP_GENERAL) }
            else if r < 0.68 { (BLD_WAREHOUSE, SHOP_GENERAL) }
            else if r < 0.82 { (BLD_SHOP, SHOP_HARDWARE) }
            else { (BLD_SHACK, SHOP_GENERAL) }
        }
        Suburban => {
            if r < 0.58 { (BLD_HOUSE, SHOP_GENERAL) }
            else if r < 0.78 { (BLD_SHOP, pick_shop(rng, d)) }
            else { (BLD_APARTMENT, SHOP_GENERAL) }
        }
        _ => (BLD_HOUSE, SHOP_GENERAL),
    }
}

fn pick_shop(rng: &mut Rng, d: District) -> u8 {
    use District::*;
    let pool: &[u8] = match d {
        Downtown => &[SHOP_GENERAL, SHOP_CLOTHING, SHOP_CAFE, SHOP_BOOKS, SHOP_SPORTS, SHOP_BLACKMARKET, SHOP_RESTAURANT],
        Slums => &[SHOP_GENERAL, SHOP_RESTAURANT, SHOP_HARDWARE, SHOP_GUN],
        Luxury => &[SHOP_CLOTHING, SHOP_CAFE, SHOP_GENERAL, SHOP_RESTAURANT],
        Industrial => &[SHOP_HARDWARE, SHOP_GENERAL, SHOP_SPORTS],
        Suburban => &[SHOP_GENERAL, SHOP_CAFE, SHOP_SPORTS, SHOP_HUNTING, SHOP_CLOTHING],
        _ => &[SHOP_GENERAL],
    };
    pool[rng.idx(pool.len())]
}

fn building_hp(kind: u8, w: f32, h: f32) -> f32 {
    let area = (w * h) / 10000.0;
    let base = match kind {
        BLD_SHACK => 160.0,
        BLD_HOUSE => 320.0,
        BLD_VILLA => 520.0,
        BLD_APARTMENT => 700.0,
        BLD_OFFICE => 1100.0,
        BLD_FACTORY => 900.0,
        BLD_WAREHOUSE => 800.0,
        BLD_SPECIAL => 1600.0,
        _ => 420.0,
    };
    base + area * 12.0
}

fn building_colors(rng: &mut Rng, kind: u8, d: District) -> (u32, u32, u32) {
    use District::*;
    let roof_pool: &[u32] = match d {
        Slums => &[0x8A5A3C, 0x6E4A34, 0x7A6A54],
        Luxury => &[0xB08A6A, 0x9A7A5E, 0xC8B090],
        Industrial => &[0x5A5E64, 0x4A4E54, 0x6E6258],
        Downtown => &[0x3E4A5E, 0x4A5A72, 0x2E3A4E, 0x5E4A5E],
        _ => &[0x8A5A44, 0x6E5A4E, 0x7A6A5E, 0x5E6E72],
    };
    let wall_pool: &[u32] = match kind {
        BLD_SHACK => &[0x9A7A58, 0x8A6A4E],
        BLD_VILLA => &[0xE8DCC2, 0xDCC9A8],
        BLD_OFFICE => &[0x8AA4BC, 0x7A96AE, 0x9AB2C8],
        BLD_FACTORY => &[0x8E8578, 0x7A7264],
        _ => &[0xC8BCA6, 0xB8AC96, 0xD2C4AE, 0xA89A84],
    };
    let sign_pool: &[u32] = &[0xF2B544, 0x5FA8E8, 0xE86FA0, 0x6FC96F, 0xE8E2C8, 0xB07FE8];
    (
        roof_pool[rng.idx(roof_pool.len())],
        wall_pool[rng.idx(wall_pool.len())],
        sign_pool[rng.idx(sign_pool.len())],
    )
}

/// Push a circle entity out of solid buildings/props (axis-separated slide).
pub fn collide_circle(world: &World, x: &mut f32, y: &mut f32, r: f32) {
    for b in &world.buildings {
        if b.destroyed {
            continue;
        }
        let nx = x.max(b.x).min(b.x + b.w);
        let ny = y.max(b.y).min(b.y + b.h);
        let ddx = *x - nx;
        let ddy = *y - ny;
        let d2 = ddx * ddx + ddy * ddy;
        if d2 < r * r {
            if d2 > 0.001 {
                let d = d2.sqrt();
                *x = nx + ddx / d * r;
                *y = ny + ddy / d * r;
            } else {
                // inside: push out along smallest penetration
                let left = (*x - b.x).abs();
                let right = (b.x + b.w - *x).abs();
                let top = (*y - b.y).abs();
                let bot = (b.y + b.h - *y).abs();
                let m = left.min(right).min(top).min(bot);
                if m == left { *x = b.x - r; }
                else if m == right { *x = b.x + b.w + r; }
                else if m == top { *y = b.y - r; }
                else { *y = b.y + b.h + r; }
            }
        }
    }
    for p in &world.props {
        if !p.solid() {
            continue;
        }
        let dx = *x - p.x;
        let dy = *y - p.y;
        let rr = r + p.radius() * 0.7;
        let d2 = dx * dx + dy * dy;
        if d2 < rr * rr && d2 > 0.001 {
            let d = d2.sqrt();
            *x = p.x + dx / d * rr;
            *y = p.y + dy / d * rr;
        }
    }
    *x = x.clamp(r + 6.0, WORLD_W - r - 6.0);
    *y = y.clamp(r + 6.0, WORLD_H - r - 6.0);
}

pub fn is_on_road(x: f32, y: f32) -> bool {
    let fx = (x % ROAD_STEP + ROAD_STEP) % ROAD_STEP;
    let fy = (y % ROAD_STEP + ROAD_STEP) % ROAD_STEP;
    // roads run along block boundaries centred on multiples of ROAD_STEP
    let dxr = (fx - 0.0).abs().min(ROAD_STEP - fx);
    let dyr = (fy - 0.0).abs().min(ROAD_STEP - fy);
    dxr < ROAD_W * 0.5 || dyr < ROAD_W * 0.5
}

/// Nearest road centre lines for traffic AI: returns list of (x-lines, y-lines).
pub fn road_xs() -> Vec<f32> {
    (0..=8).map(|i| i as f32 * ROAD_STEP).collect()
}
pub fn road_ys() -> Vec<f32> {
    (0..=6).map(|i| i as f32 * ROAD_STEP).collect()
}
