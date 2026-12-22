//! Static game data: weapons, items, recipes, perks and loot tables.
//! Everything here is plain data (no rendering/io) so it stays easy to
//! balance and extend. Acquisition sources are documented per weapon.

#![allow(dead_code)]

// ---------------------------------------------------------------- RNG
#[derive(Clone, Debug)]
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng { state: seed.max(1) }
    }
    pub fn next_u64(&mut self) -> u64 {
        // xorshift64*
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545F4914F6CDD1D)
    }
    /// float in [a, b]
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        let t = (self.next_u64() % 10_000) as f32 / 10_000.0;
        a + (b - a) * t
    }
    /// integer in [a, b] inclusive
    pub fn int(&mut self, a: i32, b: i32) -> i32 {
        if b <= a {
            return a;
        }
        a + (self.next_u64() % ((b - a + 1) as u64)) as i32
    }
    pub fn chance(&mut self, p: f32) -> bool {
        self.range(0.0, 1.0) < p
    }
    pub fn idx(&mut self, n: usize) -> usize {
        if n == 0 {
            return 0;
        }
        (self.next_u64() % n as u64) as usize
    }
    pub fn pick<'a, T>(&mut self, slice: &'a [T]) -> &'a T {
        &slice[self.idx(slice.len())]
    }
}

// ---------------------------------------------------------------- stats
pub const STAT_STR: usize = 0;
pub const STAT_AGI: usize = 1;
pub const STAT_END: usize = 2;
pub const STAT_INT: usize = 3;
pub const STAT_CHA: usize = 4;
pub const STAT_LCK: usize = 5;
pub const STAT_COMBAT: usize = 6;
pub const STAT_STEALTH: usize = 7;
pub const STAT_DRIVING: usize = 8;
pub const STAT_NAMES: [&str; 9] = [
    "Strength", "Agility", "Endurance", "Intelligence", "Charisma",
    "Luck", "Combat", "Stealth", "Driving",
];

/// Diminishing-returns curve used for derived bonuses (stats are uncapped).
pub fn soft(value: f32) -> f32 {
    value / (1.0 + value.abs() * 0.015)
}

// ---------------------------------------------------------------- rarity
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Rarity {
    Junk,
    Common,
    Uncommon,
    Rare,
    Epic,
    Legendary,
}

impl Rarity {
    pub fn name(self) -> &'static str {
        match self {
            Rarity::Junk => "Junk",
            Rarity::Common => "Common",
            Rarity::Uncommon => "Uncommon",
            Rarity::Rare => "Rare",
            Rarity::Epic => "Epic",
            Rarity::Legendary => "Legendary",
        }
    }
    pub fn color(self) -> u32 {
        match self {
            Rarity::Junk => 0x9A8F7A,
            Rarity::Common => 0xD8DEE6,
            Rarity::Uncommon => 0x6FC96F,
            Rarity::Rare => 0x5FA8E8,
            Rarity::Epic => 0xB07FE8,
            Rarity::Legendary => 0xF2B544,
        }
    }
    /// Drop weight before pity/luck scaling.
    pub fn weight(self) -> f32 {
        match self {
            Rarity::Junk => 40.0,
            Rarity::Common => 30.0,
            Rarity::Uncommon => 16.0,
            Rarity::Rare => 8.0,
            Rarity::Epic => 3.0,
            Rarity::Legendary => 0.8,
        }
    }
}

// ---------------------------------------------------------------- weapons
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WeaponKind {
    Melee,
    Firearm,
    Throwable,
    Explosive,
    Chaos,
    Improvised,
}

pub const AMMO_NONE: u8 = 0;
pub const AMMO_LIGHT: u8 = 1;
pub const AMMO_SHELL: u8 = 2;
pub const AMMO_RIFLE: u8 = 3;
pub const AMMO_HEAVY: u8 = 4;

#[derive(Clone, Debug)]
pub struct WeaponDef {
    pub name: &'static str,
    pub kind: WeaponKind,
    pub rarity: Rarity,
    pub damage: f32,
    pub range: f32,
    pub cooldown: f32,
    pub spread: f32,
    pub proj_speed: f32,
    pub pellets: u32,
    pub mag: u32,
    pub reload_time: f32,
    pub price: i32,
    pub weight: f32,
    pub ammo: u8,
    pub burst: u32,
    pub blast: f32,
    pub color: u32,
    pub source: &'static str,
}

const fn w(
    name: &'static str, kind: WeaponKind, rarity: Rarity, damage: f32, range: f32,
    cooldown: f32, spread: f32, proj_speed: f32, pellets: u32, mag: u32,
    reload_time: f32, price: i32, weight: f32, ammo: u8, burst: u32, blast: f32,
    color: u32, source: &'static str,
) -> WeaponDef {
    WeaponDef {
        name, kind, rarity, damage, range, cooldown, spread, proj_speed,
        pellets, mag, reload_time, price, weight, ammo, burst, blast, color, source,
    }
}

use WeaponKind::*;
use Rarity::*;

pub const WEAPONS: &[WeaponDef] = &[
    // -- fists & improvised melee
    w("Fists", Melee, Common, 6.0, 34.0, 0.32, 0.0, 0.0, 1, 0, 0.0, 0, 0.0, AMMO_NONE, 1, 0.0, 0xE8B088, "Starting weapon"),
    w("Brass Knuckles", Melee, Common, 12.0, 34.0, 0.30, 0.0, 0.0, 1, 0, 0.0, 120, 0.4, AMMO_NONE, 1, 0.0, 0xC8A84B, "Black market / street thugs"),
    w("Spiked Knuckles", Melee, Uncommon, 19.0, 34.0, 0.30, 0.0, 0.0, 1, 0, 0.0, 320, 0.5, AMMO_NONE, 1, 0.0, 0xB8C0CC, "Craft: knuckles + scrap"),
    w("Wooden Bat", Melee, Common, 16.0, 48.0, 0.45, 0.0, 0.0, 1, 0, 0.0, 90, 1.2, AMMO_NONE, 1, 0.0, 0xC89858, "Sports shop / burglary"),
    w("Nailed Bat", Melee, Uncommon, 26.0, 48.0, 0.48, 0.0, 0.0, 1, 0, 0.0, 260, 1.2, AMMO_NONE, 1, 0.0, 0xC89858, "Craft: bat + nails"),
    w("Cricket Bat", Melee, Common, 18.0, 46.0, 0.42, 0.0, 0.0, 1, 0, 0.0, 110, 1.0, AMMO_NONE, 1, 0.0, 0xD8B878, "Sports shop"),
    w("Steel Pipe", Melee, Common, 15.0, 46.0, 0.40, 0.0, 0.0, 1, 0, 0.0, 80, 1.4, AMMO_NONE, 1, 0.0, 0x9AA6B4, "Hardware shop / trash bins"),
    w("Steel Wrench", Melee, Common, 14.0, 42.0, 0.38, 0.0, 0.0, 1, 0, 0.0, 95, 0.9, AMMO_NONE, 1, 0.0, 0xA8B4C2, "Hardware shop / garages"),
    w("Crowbar", Melee, Common, 17.0, 44.0, 0.40, 0.0, 0.0, 1, 0, 0.0, 100, 1.1, AMMO_NONE, 1, 0.0, 0xC2563C, "Hardware shop / ATM robbers"),
    w("Sledgehammer", Melee, Uncommon, 30.0, 46.0, 0.62, 0.0, 0.0, 1, 0, 0.0, 240, 2.6, AMMO_NONE, 1, 0.0, 0x8A94A4, "Hardware shop / workers"),
    w("Pocket Knife", Melee, Common, 11.0, 32.0, 0.26, 0.0, 0.0, 1, 0, 0.0, 70, 0.2, AMMO_NONE, 1, 0.0, 0xD5DCE6, "Convenience store / trash bins"),
    w("Kitchen Knife", Melee, Common, 13.0, 34.0, 0.28, 0.0, 0.0, 1, 0, 0.0, 80, 0.3, AMMO_NONE, 1, 0.0, 0xC9D4E2, "Restaurants / kitchens"),
    w("Machete", Melee, Uncommon, 24.0, 44.0, 0.40, 0.0, 0.0, 1, 0, 0.0, 280, 0.9, AMMO_NONE, 1, 0.0, 0xB9C6D4, "Hidden in slum alleys"),
    w("Katana", Melee, Epic, 38.0, 52.0, 0.42, 0.0, 0.0, 1, 0, 0.0, 1400, 1.0, AMMO_NONE, 1, 0.0, 0xE8EEF6, "Collector shop / gang bosses"),
    w("Longsword", Melee, Rare, 34.0, 54.0, 0.52, 0.0, 0.0, 1, 0, 0.0, 900, 1.3, AMMO_NONE, 1, 0.0, 0xC5D2E2, "Collector shop / black market"),
    w("Dual Knives", Melee, Rare, 15.0, 36.0, 0.20, 0.0, 0.0, 2, 0, 0.0, 650, 0.5, AMMO_NONE, 2, 0.0, 0xD5DCE6, "Black market"),
    w("Stun Baton", Melee, Uncommon, 18.0, 44.0, 0.36, 0.0, 0.0, 1, 0, 0.0, 420, 0.8, AMMO_NONE, 1, 0.0, 0x3C4654, "Taken from riot police"),
    w("Fire Axe", Melee, Uncommon, 27.0, 46.0, 0.55, 0.0, 0.0, 1, 0, 0.0, 300, 1.8, AMMO_NONE, 1, 0.0, 0xC2563C, "Fire stations (break in)"),
    w("Wood Axe", Melee, Common, 22.0, 44.0, 0.50, 0.0, 0.0, 1, 0, 0.0, 150, 1.6, AMMO_NONE, 1, 0.0, 0xA87C50, "Lumber warehouses"),
    w("Broom", Improvised, Junk, 7.0, 42.0, 0.38, 0.0, 0.0, 1, 0, 0.0, 25, 0.8, AMMO_NONE, 1, 0.0, 0xC8A84B, "Picked up from the street"),
    w("Folding Chair", Improvised, Junk, 12.0, 40.0, 0.44, 0.0, 0.0, 1, 0, 0.0, 30, 1.5, AMMO_NONE, 1, 0.0, 0x7A8898, "Picked up from cafes/rubble"),
    w("Traffic Sign", Improvised, Common, 15.0, 44.0, 0.46, 0.0, 0.0, 1, 0, 0.0, 20, 1.6, AMMO_NONE, 1, 0.0, 0xC2483C, "Torn from streets"),
    w("Traffic Cone", Improvised, Junk, 6.0, 34.0, 0.34, 0.0, 0.0, 1, 0, 0.0, 5, 0.4, AMMO_NONE, 1, 0.0, 0xE87830, "Picked up from streets"),
    w("Fire Extinguisher", Improvised, Uncommon, 11.0, 40.0, 0.50, 0.0, 0.0, 1, 0, 0.0, 120, 1.8, AMMO_NONE, 1, 0.0, 0xC23C3C, "Buildings / wrecked interiors"),
    // -- firearms
    w("9mm Pistol", Firearm, Common, 14.0, 520.0, 0.34, 0.035, 900.0, 1, 12, 1.1, 450, 0.9, AMMO_LIGHT, 1, 0.0, 0x4A5564, "Illegal gun shop / patrol police"),
    w("Revolver", Firearm, Uncommon, 24.0, 480.0, 0.52, 0.03, 880.0, 1, 6, 1.6, 620, 1.0, AMMO_LIGHT, 1, 0.0, 0x6E5A44, "Illegal gun shop / safes"),
    w("Silenced Pistol", Firearm, Rare, 13.0, 500.0, 0.30, 0.02, 860.0, 1, 15, 1.3, 980, 1.0, AMMO_LIGHT, 1, 0.0, 0x39434F, "Black market / stealth drops"),
    w("Dual Pistols", Firearm, Rare, 13.0, 500.0, 0.30, 0.06, 900.0, 2, 24, 1.8, 1600, 1.8, AMMO_LIGHT, 2, 0.0, 0x4A5564, "Black market / gang leaders"),
    w("Desert Eagle", Firearm, Epic, 34.0, 560.0, 0.55, 0.025, 980.0, 1, 7, 1.7, 1900, 1.4, AMMO_LIGHT, 1, 0.0, 0x8C97A8, "Gang leader drops"),
    w("Double-Barrel Shotgun", Firearm, Uncommon, 16.0, 380.0, 0.85, 0.09, 820.0, 6, 2, 2.0, 700, 2.6, AMMO_SHELL, 1, 0.0, 0x6E5A44, "Hunting shop"),
    w("Pump Shotgun", Firearm, Uncommon, 13.0, 420.0, 0.62, 0.07, 840.0, 7, 6, 2.2, 850, 2.8, AMMO_SHELL, 1, 0.0, 0x5A4A3A, "Hunting shop / armored cars"),
    w("Auto Shotgun", Firearm, Rare, 11.0, 400.0, 0.38, 0.08, 840.0, 6, 10, 2.4, 1500, 2.8, AMMO_SHELL, 1, 0.0, 0x39434F, "Raid gun caches"),
    w("SMG", Firearm, Rare, 10.0, 480.0, 0.11, 0.07, 900.0, 1, 32, 1.8, 1700, 2.2, AMMO_LIGHT, 1, 0.0, 0x2E3640, "Escort guards / rare loot boxes"),
    w("Folding SMG", Firearm, Uncommon, 9.0, 440.0, 0.12, 0.08, 880.0, 1, 24, 1.5, 1100, 1.6, AMMO_LIGHT, 1, 0.0, 0x39434F, "Black market"),
    w("Assault Rifle", Firearm, Epic, 17.0, 640.0, 0.16, 0.045, 1020.0, 1, 30, 2.0, 2600, 3.4, AMMO_RIFLE, 1, 0.0, 0x2E3640, "Armored vehicles / high wanted"),
    w("Carbine", Firearm, Rare, 15.0, 600.0, 0.24, 0.03, 1000.0, 1, 20, 1.8, 2100, 3.0, AMMO_RIFLE, 1, 0.0, 0x39434F, "Armored vehicles / SWAT"),
    w("LMG", Firearm, Legendary, 16.0, 620.0, 0.13, 0.08, 1000.0, 1, 75, 3.4, 4200, 5.2, AMMO_RIFLE, 1, 0.0, 0x232B34, "Military base / boss drops"),
    w("Sniper Rifle", Firearm, Epic, 85.0, 980.0, 1.15, 0.004, 1400.0, 1, 5, 2.6, 3400, 3.8, AMMO_RIFLE, 1, 0.0, 0x2E3640, "Secret missions / rooftop caches"),
    w("Flare Gun", Firearm, Uncommon, 18.0, 520.0, 0.7, 0.03, 700.0, 1, 4, 1.5, 520, 0.7, AMMO_HEAVY, 1, 14.0, 0xC2483C, "Marine shops / port crates"),
    // -- throwables & explosives
    w("Rock", Throwable, Junk, 8.0, 340.0, 0.45, 0.02, 560.0, 1, 0, 0.0, 0, 0.2, AMMO_NONE, 1, 0.0, 0x8A94A4, "Ground / rubble / trash bins"),
    w("Glass Bottle", Throwable, Junk, 9.0, 340.0, 0.45, 0.02, 560.0, 1, 0, 0.0, 10, 0.3, AMMO_NONE, 1, 0.0, 0x5FA876, "Trash bins / bars"),
    w("Molotov Cocktail", Throwable, Uncommon, 12.0, 360.0, 0.55, 0.02, 520.0, 1, 0, 0.0, 140, 0.4, AMMO_NONE, 1, 46.0, 0xE87E30, "Craft: bottle + fuel"),
    w("Frag Grenade", Explosive, Rare, 55.0, 380.0, 0.6, 0.02, 540.0, 1, 0, 0.0, 650, 0.4, AMMO_NONE, 1, 95.0, 0x5F7350, "Black market / SWAT"),
    w("Flashbang", Explosive, Uncommon, 4.0, 360.0, 0.55, 0.02, 540.0, 1, 0, 0.0, 380, 0.3, AMMO_NONE, 1, 60.0, 0xD8DEE6, "SWAT / police stations"),
    w("Smoke Bomb", Throwable, Common, 0.0, 340.0, 0.5, 0.02, 520.0, 1, 0, 0.0, 180, 0.3, AMMO_NONE, 1, 0.0, 0x9AA6B4, "General stores"),
    w("EMP Grenade", Explosive, Rare, 10.0, 370.0, 0.6, 0.02, 540.0, 1, 0, 0.0, 820, 0.4, AMMO_NONE, 1, 80.0, 0x5FA8E8, "Black market / military"),
    w("Remote C4", Explosive, Epic, 70.0, 400.0, 0.7, 0.02, 480.0, 1, 0, 0.0, 1500, 0.5, AMMO_NONE, 1, 120.0, 0xC2563C, "Military base / airdrops"),
    w("Pipe Bomb", Explosive, Uncommon, 45.0, 350.0, 0.6, 0.02, 0.0, 1, 0, 0.0, 300, 0.5, AMMO_NONE, 1, 85.0, 0x8A94A4, "Craft: pipe + fuel + scrap"),
    // -- chaos / endgame
    w("Flamethrower", Chaos, Epic, 9.0, 260.0, 0.07, 0.10, 420.0, 1, 100, 2.8, 3800, 4.5, AMMO_HEAVY, 1, 0.0, 0xC2563C, "Construction warehouses"),
    w("Angle Grinder", Chaos, Rare, 26.0, 44.0, 0.30, 0.0, 0.0, 1, 0, 0.0, 700, 1.4, AMMO_NONE, 1, 0.0, 0xE8A23C, "Construction sites / workshops"),
    w("Nail Gun", Chaos, Uncommon, 11.0, 460.0, 0.22, 0.05, 880.0, 1, 18, 1.4, 900, 1.5, AMMO_LIGHT, 1, 0.0, 0xE8A23C, "Hardware shops / workshops"),
    w("RPG Launcher", Chaos, Legendary, 120.0, 760.0, 1.3, 0.01, 620.0, 1, 1, 3.0, 6500, 6.0, AMMO_HEAVY, 1, 150.0, 0x5F7350, "Boss drops / chaos events"),
    w("Junk Cannon", Chaos, Epic, 30.0, 540.0, 0.8, 0.14, 760.0, 5, 8, 2.4, 2400, 4.2, AMMO_HEAVY, 1, 20.0, 0x8C97A8, "Craft: wreck parts + scrap"),
];

pub fn weapon_by_name(name: &str) -> usize {
    WEAPONS.iter().position(|w| w.name == name).unwrap_or(0)
}

#[derive(Clone, Debug)]
pub struct WeaponInst {
    pub def: usize,
    pub durability: f32, // 0..1 (melee wear / gun condition)
    pub mag: i32,        // loaded rounds (firearms)
    pub count: i32,      // throwable charges
    pub mods: u32,       // 1 extended mag, 2 silencer, 4 sight
}

impl WeaponInst {
    pub fn new(def: usize) -> Self {
        let d = &WEAPONS[def];
        WeaponInst {
            def,
            durability: 1.0,
            mag: d.mag as i32,
            count: 1,
            mods: 0,
        }
    }
    pub fn damage(&self) -> f32 {
        WEAPONS[self.def].damage * (0.55 + 0.45 * self.durability.max(0.0))
    }
    pub fn effective_mag(&self) -> i32 {
        let m = WEAPONS[self.def].mag as i32;
        if self.mods & 1 != 0 { m + m / 2 } else { m }
    }
}

// ---------------------------------------------------------------- items
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ItemKind {
    Food,
    Drink,
    Med,
    Material,
    Ammo,
    Book,
    Valuable,
    Tool,
}

#[derive(Clone, Debug)]
pub struct ItemDef {
    pub id: &'static str,
    pub name: &'static str,
    pub kind: ItemKind,
    pub weight: f32,
    pub price: i32,
    pub heal: f32,
    pub stat: i16, // -1 none, else STAT_* index for temporary buff / permanent tiny gain
    pub stat_amt: f32,
    pub buff_secs: f32,
}

const fn it(
    id: &'static str, name: &'static str, kind: ItemKind, weight: f32, price: i32,
    heal: f32, stat: i16, stat_amt: f32, buff_secs: f32,
) -> ItemDef {
    ItemDef { id, name, kind, weight, price, heal, stat, stat_amt, buff_secs }
}

use ItemKind::*;

pub const ITEMS: &[ItemDef] = &[
    it("burger", "Burger", Food, 0.3, 18, 22.0, STAT_END as i16, 1.0, 90.0),
    it("fries", "Fries", Food, 0.2, 10, 10.0, -1, 0.0, 0.0),
    it("soda", "Soda", Drink, 0.3, 8, 5.0, STAT_AGI as i16, 1.0, 45.0),
    it("energy_drink", "Energy Drink", Drink, 0.3, 22, 4.0, STAT_AGI as i16, 2.0, 60.0),
    it("coffee", "Coffee", Drink, 0.3, 12, 3.0, STAT_INT as i16, 1.5, 90.0),
    it("beer", "Beer", Drink, 0.4, 9, 2.0, STAT_CHA as i16, 2.0, 60.0),
    it("sushi", "Sushi Set", Food, 0.4, 34, 16.0, STAT_INT as i16, 1.0, 120.0),
    it("rotten_burger", "Rotten Burger", Food, 0.3, 2, -8.0, STAT_LCK as i16, 1.0, 30.0),
    it("painkillers", "Painkillers", Med, 0.1, 26, 10.0, STAT_END as i16, 1.0, 60.0),
    it("bandage", "Bandage", Med, 0.1, 14, 18.0, -1, 0.0, 0.0),
    it("medkit", "Medkit", Med, 0.5, 75, 55.0, -1, 0.0, 0.0),
    it("combat_book", "Street Fighting vol. II", Book, 0.6, 55, 0.0, STAT_COMBAT as i16, 0.25, 0.0),
    it("smart_book", "Quantum For Dummies", Book, 0.6, 55, 0.0, STAT_INT as i16, 0.25, 0.0),
    it("bible_of_chaos", "The Art of Chaos", Book, 0.7, 220, 0.0, STAT_LCK as i16, 0.4, 0.0),
    it("scrap", "Scrap Metal", Material, 0.8, 12, 0.0, -1, 0.0, 0.0),
    it("cloth", "Cloth", Material, 0.3, 9, 0.0, -1, 0.0, 0.0),
    it("nails", "Nails", Material, 0.3, 11, 0.0, -1, 0.0, 0.0),
    it("bottle_empty", "Empty Bottle", Material, 0.3, 5, 0.0, -1, 0.0, 0.0),
    it("fuel_can", "Fuel Can", Material, 1.2, 30, 0.0, -1, 0.0, 0.0),
    it("alcohol", "Alcohol Bottle", Material, 0.4, 16, 0.0, -1, 0.0, 0.0),
    it("car_part", "Car Part", Material, 1.5, 45, 0.0, -1, 0.0, 0.0),
    it("lockpick", "Lockpick", Tool, 0.05, 40, 0.0, -1, 0.0, 0.0),
    it("repair_kit", "Repair Kit", Tool, 0.8, 65, 0.0, -1, 0.0, 0.0),
    it("ammo_light", "Light Ammo", Ammo, 0.02, 2, 0.0, -1, 0.0, 0.0),
    it("ammo_shell", "Shotgun Shells", Ammo, 0.05, 4, 0.0, -1, 0.0, 0.0),
    it("ammo_rifle", "Rifle Ammo", Ammo, 0.03, 3, 0.0, -1, 0.0, 0.0),
    it("ammo_heavy", "Heavy Rockets/Fuel", Ammo, 0.6, 40, 0.0, -1, 0.0, 0.0),
    it("gold_chain", "Gold Chain", Valuable, 0.1, 180, 0.0, -1, 0.0, 0.0),
    it("laptop", "Laptop", Valuable, 1.1, 260, 0.0, -1, 0.0, 0.0),
    it("safe_cash", "Stack of Bills", Valuable, 0.2, 320, 0.0, -1, 0.0, 0.0),
];

pub fn item_by_id(id: &str) -> usize {
    ITEMS.iter().position(|i| i.id == id).unwrap_or(0)
}

pub fn ammo_item(ammo: u8) -> &'static str {
    match ammo {
        AMMO_LIGHT => "ammo_light",
        AMMO_SHELL => "ammo_shell",
        AMMO_RIFLE => "ammo_rifle",
        AMMO_HEAVY => "ammo_heavy",
        _ => "",
    }
}

// ---------------------------------------------------------------- crafting
pub struct Recipe {
    pub name: &'static str,
    pub result_weapon: i16, // index into WEAPONS or -1
    pub result_item: i16,   // index into ITEMS or -1
    pub mats: [(&'static str, i32); 3],
    pub min_int: f32,
    pub desc: &'static str,
}

pub const RECIPES: &[Recipe] = &[
    Recipe { name: "Nailed Bat", result_weapon: 4, result_item: -1, mats: [("", 0), ("", 0), ("", 0)], min_int: 0.0, desc: "Wooden Bat + Nails (handled in BAG)" },
    Recipe { name: "Molotov Cocktail", result_weapon: 41, result_item: -1, mats: [("bottle_empty", 1), ("fuel_can", 1), ("cloth", 1)], min_int: 2.0, desc: "Bottle + Fuel + Cloth" },
    Recipe { name: "Spiked Knuckles", result_weapon: 2, result_item: -1, mats: [("scrap", 2), ("nails", 1), ("", 0)], min_int: 3.0, desc: "Brass Knuckles + Scrap + Nails (needs knuckles)" },
    Recipe { name: "Pipe Bomb", result_weapon: 47, result_item: -1, mats: [("scrap", 1), ("fuel_can", 1), ("cloth", 1)], min_int: 4.0, desc: "Scrap + Fuel + Cloth" },
    Recipe { name: "Bandage", result_weapon: -1, result_item: 9, mats: [("cloth", 2), ("", 0), ("", 0)], min_int: 0.0, desc: "2x Cloth" },
    Recipe { name: "Repair Kit", result_weapon: -1, result_item: 22, mats: [("scrap", 1), ("cloth", 1), ("", 0)], min_int: 2.0, desc: "Scrap + Cloth" },
    Recipe { name: "Junk Cannon", result_weapon: 52, result_item: -1, mats: [("scrap", 5), ("car_part", 2), ("fuel_can", 1)], min_int: 8.0, desc: "5x Scrap + 2x Car Part + Fuel" },
];

// ---------------------------------------------------------------- perks
pub struct Perk {
    pub id: &'static str,
    pub name: &'static str,
    pub desc: &'static str,
}

pub const PERKS: &[Perk] = &[
    Perk { id: "tough", name: "Tough Skin", desc: "+25 max HP, less damage taken" },
    Perk { id: "brawler", name: "Street Brawler", desc: "+20% melee damage, faster combos" },
    Perk { id: "gunslinger", name: "Gunslinger", desc: "+15% gun damage, less spread" },
    Perk { id: "runner", name: "Sprinting Legs", desc: "+12% run speed, cheaper dodges" },
    Perk { id: "lucky", name: "Lucky Charm", desc: "+Luck effects, better loot rarity" },
    Perk { id: "talker", name: "Smooth Talker", desc: "Shops give far better prices" },
    Perk { id: "shadow", name: "Shadow Step", desc: "Harder to detect, better stealth" },
    Perk { id: "mechanic", name: "Mechanic", desc: "Cars take less damage, repair faster" },
    Perk { id: "bookworm", name: "Bookworm", desc: "Reading grants double gains" },
    Perk { id: "iron_stomach", name: "Iron Stomach", desc: "Bad food hurts less, buffs last longer" },
    Perk { id: "combo", name: "Combo King", desc: "Combo window longer, combo damage bonus" },
    Perk { id: "scavenger", name: "Scavenger", desc: "Trash bins yield more and rarer loot" },
];

// ---------------------------------------------------------------- loot
#[derive(Clone, Debug)]
pub enum LootKind {
    Item(&'static str, i32),
    Weapon(usize),
    Cash(i32),
    Nothing,
}

/// Weighted rarity roll with a pity counter (grows luck over dry streaks).
pub fn roll_rarity(rng: &mut Rng, luck: f32, pity: &mut f32) -> Rarity {
    let luck_bonus = soft(luck).max(0.0) * 0.35 + (*pity).min(30.0) * 0.12;
    if rng.chance(0.006 + luck_bonus * 0.004) {
        *pity = 0.0;
        return Rarity::Legendary;
    }
    let r = rng.range(0.0, 100.0);
    let shifted = r - luck_bonus;
    *pity += 1.0;
    if shifted < 1.5 { Rarity::Epic }
    else if shifted < 7.0 { Rarity::Rare }
    else if shifted < 22.0 { Rarity::Uncommon }
    else if shifted < 55.0 { Rarity::Common }
    else { Rarity::Junk }
}

fn weapon_of_rarity(rng: &mut Rng, rarity: Rarity, kinds: &[WeaponKind]) -> Option<usize> {
    let pool: Vec<usize> = WEAPONS.iter().enumerate()
        .filter(|(_, w)| w.rarity == rarity && kinds.contains(&w.kind))
        .map(|(i, _)| i)
        .collect();
    if pool.is_empty() { None } else { Some(pool[rng.idx(pool.len())]) }
}

/// Trash bin / dumpster loot: mostly junk & materials, sometimes a
/// common/improvised weapon (see design: bins in industrial alleys).
pub fn trash_loot(rng: &mut Rng, luck: f32, pity: &mut f32, scavenger: bool) -> LootKind {
    let r = rng.range(0.0, 1.0);
    if r < 0.22 {
        return LootKind::Item(*rng.pick(&["scrap", "cloth", "bottle_empty", "nails"]), rng.int(1, 2));
    }
    if r < 0.38 {
        return LootKind::Cash(rng.int(3, 25));
    }
    if r < 0.52 {
        return LootKind::Item(*rng.pick(&["rotten_burger", "fries", "soda", "painkillers"]), 1);
    }
    if r < 0.62 {
        return LootKind::Item("fuel_can", 1);
    }
    if r < 0.78 || scavenger && r < 0.86 {
        let rarity = roll_rarity(rng, luck, pity);
        let allow_melee: &[WeaponKind] = &[WeaponKind::Melee, WeaponKind::Improvised];
        let allow_all: &[WeaponKind] = &[WeaponKind::Melee, WeaponKind::Improvised, WeaponKind::Firearm];
        let allow = if rarity == Rarity::Junk || rarity == Rarity::Common { allow_melee } else { allow_all };
        if let Some(w) = weapon_of_rarity(rng, rarity, allow) {
            return LootKind::Weapon(w);
        }
        return LootKind::Item("scrap", 2);
    }
    LootKind::Nothing
}

/// Burglary / safe loot: cash, valuables, ammo, sometimes a rare weapon.
pub fn house_loot(rng: &mut Rng, luck: f32, pity: &mut f32) -> LootKind {
    let r = rng.range(0.0, 1.0);
    if r < 0.35 { return LootKind::Cash(rng.int(30, 220)); }
    if r < 0.55 { return LootKind::Item(*rng.pick(&["gold_chain", "laptop", "safe_cash"]), 1); }
    if r < 0.72 { return LootKind::Item(*rng.pick(&["ammo_light", "ammo_shell", "ammo_rifle"]), rng.int(6, 24)); }
    if r < 0.85 {
        let rarity = roll_rarity(rng, luck, pity);
        if let Some(w) = weapon_of_rarity(rng, rarity, &[WeaponKind::Melee, WeaponKind::Firearm, WeaponKind::Improvised]) {
            return LootKind::Weapon(w);
        }
    }
    LootKind::Item(*rng.pick(&["burger", "medkit", "bandage"]), 1)
}

/// Role-based NPC death drops. role: 0 civilian, 1 gangster, 2 police,
/// 3 shopkeeper, 4 rich, 5 worker, 6 medic, 7 special/event.
pub fn npc_drop(rng: &mut Rng, role: u8, luck: f32, pity: &mut f32) -> Option<LootKind> {
    let r = rng.range(0.0, 1.0);
    match role {
        1 => { // gangster
            if r < 0.45 { return Some(LootKind::Cash(rng.int(15, 90))); }
            if r < 0.75 {
                let rarity = roll_rarity(rng, luck, pity);
                if let Some(w) = weapon_of_rarity(rng, rarity, &[WeaponKind::Melee, WeaponKind::Firearm, WeaponKind::Throwable]) {
                    return Some(LootKind::Weapon(w));
                }
            }
            Some(LootKind::Item("ammo_light", rng.int(4, 16)))
        }
        2 => { // police
            if r < 0.5 {
                let rarity = roll_rarity(rng, luck, pity);
                if let Some(w) = weapon_of_rarity(rng, rarity, &[WeaponKind::Firearm, WeaponKind::Melee]) {
                    return Some(LootKind::Weapon(w));
                }
            }
            Some(LootKind::Item(*rng.pick(&["ammo_light", "bandage", "medkit"]), 1))
        }
        4 => Some(LootKind::Cash(rng.int(60, 300))), // rich civilian
        _ => {
            if r < 0.4 { Some(LootKind::Cash(rng.int(1, 20))) }
            else if r < 0.55 { Some(LootKind::Item(*rng.pick(&["burger", "soda", "painkillers", "cloth"]), 1)) }
            else { None }
        }
    }
}

// ---------------------------------------------------------------- dialogue
pub const CHAT_LINES: &[&str] = &[
    "Nice day for chaos, huh?",
    "Watch yourself around the docks at night.",
    "I heard the gangs are fighting over the south side again.",
    "You look like trouble. Good trouble, maybe.",
    "The gym in the park raised my stamina. Try the punch bag!",
    "Rumor says airdrops fall near downtown sometimes...",
    "If you need cash, the armored vans carry plenty. Just saying.",
    "Don't pick a fight with the blue gang in their turf.",
    "That mayor statue downtown? Perfect for a rampage.",
    "Books from the bookshop actually helped my kicks.",
    "Cops ignore you if nobody sees the crime. Remember that.",
    "The port containers hide all sorts of scrap.",
];

pub const CHAT_REACT_DIRTY: &[&str] = &[
    "Whoa... you smell like a dumpster fire.",
    "Are you bleeding? People are staring.",
    "You should wash up before talking to folks.",
];

pub const CHAT_REACT_MASKED: &[&str] = &[
    "I don't recognize you. Name's none of my business.",
    "Cool mask. Robbing someone soon?",
];

pub const CHAT_REACT_GANG: &[&str] = &[
    "That's gang colors I'm wearing... I mean, you're wearing.",
    "Nice colors. The blue crew won't like that here.",
];

pub const CHAT_REACT_RICH: &[&str] = &[
    "Love the outfit. Luxury Heights could use your vibe.",
    "Fancy! Is that... real armor?",
];

pub const EVENT_NAMES: &[&str] = &[
    "TURF WAR", "ARMORED VAN", "ARMED LUNATIC", "STREET RACE",
    "FOOD TRUCK CRASH", "MYSTERY AIRDROP", "BUILDING FIRE", "BOUNTY HUNTERS",
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn weapons_table_is_wide() {
        assert!(WEAPONS.len() >= 45);
        assert!(ITEMS.len() >= 25);
        assert!(RECIPES.len() >= 6);
        assert!(PERKS.len() >= 10);
    }
    #[test]
    fn rng_is_deterministic() {
        let mut a = Rng::new(42);
        let mut b = Rng::new(42);
        assert_eq!(a.next_u64(), b.next_u64());
    }
}
