#![allow(dead_code)]

pub const BAD_TYPE: u16 = 136;
pub const FBAD_TYPE: u16 = 140;

pub const BLOON_CASH: [[f64; 2]; 18] = [
    [0.0, 0.0],
    [1.0, 1.0],
    [2.0, 2.0],
    [3.0, 3.0],
    [4.0, 4.0],
    [5.0, 5.0],
    [11.0, 6.0],
    [11.0, 6.0],
    [11.0, 6.0],
    [23.0, 7.0],
    [23.0, 7.0],
    [47.0, 8.0],
    [95.0, 95.0],
    [381.0, 381.0],
    [1525.0, 1525.0],
    [6101.0, 6101.0],
    [381.0, 381.0],
    [13346.0, 13346.0],
];

pub const IBLOON_CASH: [u32; 18] = [
    0,
    1,
    2,
    3,
    4,
    5,
    6,
    6,
    6,
    7,
    7,
    8,
    95,
    381,
    1525,
    6101,
    381,
    13346,
];

pub const BLOON_NAMES: [&str; 18] = [
    "", "Red", "Blue", "Green", "Yellow", "Pink", "Black", "White", "Purple", "Zebra", "Lead",
    "Rainbow", "Ceramic", "Moab", "Bfb", "Zomg", "Ddt", "Bad",
];

pub const BLOON_MODIFIERS: [&str; 8] = [
    "",
    "Regrow",
    "Camo",
    "Camgrow",
    "Fortified",
    "FortifiedRegrow",
    "FortifiedCamo",
    "FortifiedCamgrow",
];

pub fn cash_multiplier(round: u16) -> f64 {
    if round > 120 {
        return 0.02;
    }
    if round <= 50 {
        return 1.0;
    }
    if round <= 60 {
        return 0.5;
    }
    if round <= 85 {
        return 0.2;
    }
    if round <= 100 {
        return 0.1;
    }
    if round <= 120 {
        return 0.05;
    }
    return 0.02;
}

#[allow(unused_parens)]
pub fn health_multiplier(round: u16) -> f64 {
    let f_round = round as f64;
    if (round <= 80) {
        return 1.0;
    }
    if (round <= 100) {
        return (f_round - 30.0) / 50.0;
    }
    if (round <= 124) {
        return (f_round - 72.0) / 20.0;
    }
    if (round <= 150) {
        return (3.0 * f_round - 320.0) / 20.0;
    }
    if (round <= 250) {
        return (7.0 * f_round - 920.0) / 20.0;
    }
    if (round <= 300) {
        return f_round - 208.5;
    }
    if (round <= 400) {
        return (3.0 * f_round - 717.0) / 2.0;
    }
    if (round <= 500) {
        return (5.0 * f_round - 1517.0) / 2.0;
    }
    5.0 * f_round - 2008.5
}

#[allow(unused_parens)]
pub fn speed_multiplier(round: u16) -> f64 {
    let f_round = round as f64;
    if (round <= 80) {
        return 1.0;
    }
    if (round <= 100) {
        return 1.0 + (f_round - 80.0) * 0.02;
    }
    if (round <= 150) {
        return 1.6 + (f_round - 101.0) * 0.02;
    }
    if (round <= 200) {
        return 3.0 + (f_round - 151.0) * 0.02;
    }
    if (round <= 250) {
        return 4.5 + (f_round - 201.0) * 0.02;
    }
    6.0 + (f_round - 252.0) * 0.02
}

pub fn get_cash_r121(bloon_type: u16) -> u32 {
    let bloon_type = (bloon_type >> 3) as usize;
    IBLOON_CASH[bloon_type]
}

pub fn get_cash(bloon_type: u16, round: u16) -> f64 {
    let freeplay = (round > 80) as usize;
    let bloon_type = (bloon_type >> 3) as usize;
    let cash = BLOON_CASH[bloon_type][freeplay];
    let mult = cash_multiplier(round);
    cash * mult
}

#[derive(Copy, Clone)]
struct RbeStats {
    is_moab: bool,
    health: f64,
    super_or_ceramics: f64,
}

const RBE_STATS: [RbeStats; 20] = [
    RbeStats {
        is_moab: false,
        health: 0.0,
        super_or_ceramics: 0.0,
    }, //0 - nothing
    RbeStats {
        is_moab: false,
        health: 1.0,
        super_or_ceramics: 1.0,
    }, //1 - red
    RbeStats {
        is_moab: false,
        health: 2.0,
        super_or_ceramics: 2.0,
    }, //2 - blue
    RbeStats {
        is_moab: false,
        health: 3.0,
        super_or_ceramics: 3.0,
    }, //3 - green
    RbeStats {
        is_moab: false,
        health: 4.0,
        super_or_ceramics: 4.0,
    }, //4 - yellow
    RbeStats {
        is_moab: false,
        health: 5.0,
        super_or_ceramics: 5.0,
    }, //5 - pink
    RbeStats {
        is_moab: false,
        health: 11.0,
        super_or_ceramics: 6.0,
    }, //6 - black
    RbeStats {
        is_moab: false,
        health: 11.0,
        super_or_ceramics: 6.0,
    }, //7 - white
    RbeStats {
        is_moab: false,
        health: 11.0,
        super_or_ceramics: 6.0,
    }, //8 - purple
    RbeStats {
        is_moab: false,
        health: 23.0,
        super_or_ceramics: 7.0,
    }, //9 - zebra
    RbeStats {
        is_moab: false,
        health: 23.0,
        super_or_ceramics: 7.0,
    }, //10 - lead
    RbeStats {
        is_moab: false,
        health: 47.0,
        super_or_ceramics: 8.0,
    }, //11 - rainbow
    RbeStats {
        is_moab: false,
        health: 104.0,
        super_or_ceramics: 68.0,
    }, //12 - ceramic
    RbeStats {
        is_moab: true,
        health: 200.0,
        super_or_ceramics: 4.0,
    }, //13 - moab
    RbeStats {
        is_moab: true,
        health: 1500.0,
        super_or_ceramics: 16.0,
    }, //14 - bfb
    RbeStats {
        is_moab: true,
        health: 10000.0,
        super_or_ceramics: 64.0,
    }, //15 - zomg
    RbeStats {
        is_moab: true,
        health: 400.0,
        super_or_ceramics: 4.0,
    }, //16 - ddt
    RbeStats {
        is_moab: true,
        health: 41200.0,
        super_or_ceramics: 140.0,
    }, //17 - bad
    RbeStats {
        is_moab: false,
        health: 114.0,
        super_or_ceramics: 128.0,
    }, //18 fortceram
    RbeStats {
        is_moab: false,
        health: 26.0,
        super_or_ceramics: 10.0,
    }, //19 fortlead
];

pub fn get_rbe(bloon_type: u16, round: u16) -> f64 {
    let freeplay = round > 80;
    let stats: RbeStats = RBE_STATS[usize::from(bloon_type >> 3)];
    let fortified = bloon_type & 0b100 != 0;
    let fort_mult = if fortified { 2.0 } else { 1.0 };
    if stats.is_moab {
        let mult: f64 = health_multiplier(round) * fort_mult;
        //println!("mult: {}, fort: {}", mult, fortified);
        let ceramic = if fortified {
            RBE_STATS[0b10010]
        } else {
            RBE_STATS[0b01100]
        };
        let ceramic_health = if freeplay {
            ceramic.super_or_ceramics
        } else {
            ceramic.health
        };
        return stats.health * mult + stats.super_or_ceramics * ceramic_health;
    }
    if fortified {
        if bloon_type >> 3 == 0b1100 {
            let fort_stats = RBE_STATS[0b10010];
            return if freeplay {
                fort_stats.super_or_ceramics
            } else {
                fort_stats.health
            };
        }
        if bloon_type >> 3 == 0b1010 {
            let fort_stats = RBE_STATS[0b10011];
            return if freeplay {
                fort_stats.super_or_ceramics
            } else {
                fort_stats.health
            };
        }
        //this bloon does not have a known fortified type, fall through to default
    }
    if freeplay {
        stats.super_or_ceramics
    } else {
        stats.health
    }
}

pub fn format_bloon(bloon_type: u16) -> String {
    format!(
        "{}{}",
        BLOON_MODIFIERS[(bloon_type & 0x7) as usize],
        BLOON_NAMES[(bloon_type >> 3) as usize]
    )
}
