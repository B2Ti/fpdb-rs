use std::ops::AddAssign;

use crate::shared::{
    bits_array::BitsArray,
    bloon_stats::{
        cash_multiplier, format_bloon, get_cash, get_rbe, health_multiplier, speed_multiplier,
    },
    freeplay_groups::{BOUNDLESS_FREEPLAY_GROUPS, BoundlessGroup, NUM_GROUPS},
    shuffle::{ShuffleCache, ShuffleCacheEntry},
};

struct RoundResults {
    pub cash: f64,
    pub num_fbads: u16,
    pub num_bads: u16,
}

impl RoundResults {
    pub fn new() -> Self {
        RoundResults {
            cash: 0.0,
            num_fbads: 0,
            num_bads: 0,
        }
    }
}

fn fmat_float(num: f64) -> String {
    let s = if num.fract() == 0.0 {
        format!("{:.1}", num)
    } else {
        format!("{}", num)
    };
    let mut f = "".to_owned();
    let mut count = -2;
    for c in s.chars().rev() {
        if count == -2 && c == '.' {
            count = -1;
        }
        if count == 3 {
            f.push(',');
            count = 0;
        }
        f.push(c);
        if count != -2 {
            count += 1;
        }
    }
    f.chars().rev().collect()
}

fn fmat_numstr(num_str: String) -> String {
    let mut count = 0;
    if num_str.contains(".") {
        count = -2;
    }
    let mut f = "".to_owned();
    for c in num_str.chars().rev() {
        if count == -2 && c == '.' {
            count = -1;
        }
        if count == 3 {
            f.push(',');
            count = 0;
        }
        f.push(c);
        if count != -2 {
            count += 1;
        }
    }
    f.chars().rev().collect()
}

fn truncate(num: f64, dp: usize) -> String {
    let s = format!("{:.1$}", num, dp);
    if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        s
    }
}

fn format_group(group_num: usize, group: BoundlessGroup, cash: f64) -> String {
    format!(
        "| {:<18} | {:>5} | {:>5} | {:>8} |",
        format_bloon(group.type_),
        group_num,
        group.count,
        fmat_numstr(format!("{:.2}", cash))
    )
}

struct PrintingResults {
    result: RoundResults,
    rbe: f64,
}

impl AddAssign for PrintingResults {
    fn add_assign(&mut self, rhs: Self) {
        self.result.cash += rhs.result.cash;
        self.result.num_fbads += rhs.result.num_fbads;
        self.result.num_bads += rhs.result.num_bads;
        self.rbe += rhs.rbe;
    }
}

impl PrintingResults {
    pub fn new() -> Self {
        PrintingResults {
            result: RoundResults::new(),
            rbe: 0.0,
        }
    }
}

fn print_round(
    seed: u32,
    round: u16,
    groups: &BitsArray,
    cache: &mut ShuffleCache,
    summarise: u32,
) -> PrintingResults {
    let mut round_results: PrintingResults = PrintingResults::new();

    let offset = NUM_GROUPS * usize::from(round);
    let entry: &ShuffleCacheEntry = cache.request::<&BitsArray>(seed + u32::from(round), None);
    let total_budget: f32 = (round as f32 * 4000.0 - 225000.0) * entry.budget_mult;
    let mut budget: f32 = total_budget;

    if summarise <= 2 {
        println!("+{}+", "-".repeat(47));
        println!("| ROUND {:<39} |", round);
        if summarise == 0 {
            println!(
                "+{}+{}+{}+{}+",
                "-".repeat(20),
                "-".repeat(7),
                "-".repeat(7),
                "-".repeat(10)
            );
            println!("| Bloon{}| Group | Count |   Cash   |", " ".repeat(14));
            println!(
                "+{}+{}+{}+{}+",
                "-".repeat(20),
                "-".repeat(7),
                "-".repeat(7),
                "-".repeat(10)
            );
        }
    }
    for group_num in entry.array {
        if 0 == groups.bit_get(offset + usize::from(group_num)) {
            continue;
        }
        let group: BoundlessGroup = BOUNDLESS_FREEPLAY_GROUPS[usize::from(group_num)];
        if group.score > budget {
            continue;
        }
        round_results.rbe += get_rbe(group.type_, round.into()) * group.count as f64;
        let cash = get_cash(group.type_, round) * group.count as f64;
        round_results.result.cash += cash;
        if group.type_ == 140 {
            round_results.result.num_fbads += group.count;
        }
        if group.type_ == 136 {
            round_results.result.num_bads += group.count;
        }
        budget -= group.score;
        if summarise == 0 {
            println!("{}", format_group(group_num.into(), group, cash));
        }
    }
    if summarise <= 2 {
        println!("+{}+", "-".repeat(47));
        if summarise <= 1 {
            println!(
                "| {:<45} |",
                format!(
                    "Score budget {}/{}",
                    fmat_numstr(format!("{:.2}", total_budget - budget)),
                    fmat_numstr(format!("{:.2}", total_budget))
                )
            );
        }
        println!(
            "| {:<45} |",
            format!("Round FBAD(s): {}", round_results.result.num_fbads)
        );
        println!(
            "| {:<45} |",
            format!("Round BAD(s): {}", round_results.result.num_bads)
        );
        println!(
            "| {:<45} |",
            format!(
                "Round Cash: {} (+{})",
                fmat_numstr(format!("{:.2}", round_results.result.cash)),
                round + 100
            )
        );
        if summarise <= 1 {
            println!(
                "| {:<45} |",
                format!(
                    "Round RBE: {}",
                    fmat_numstr(format!("{}", round_results.rbe))
                )
            );
            println!(
                "| {:<45} |",
                format!(
                    "Health Multiplier: {}",
                    truncate(health_multiplier(round), 3)
                )
            );
            println!(
                "| {:<45} |",
                format!("Cash Multiplier: {}", truncate(cash_multiplier(round), 3))
            );
            println!(
                "| {:<45} |",
                format!("Speed Multiplier: {}", truncate(speed_multiplier(round), 3))
            );
        }
    }

    round_results
}

pub fn print_seeds(seed: u32, round_start: u16, round_end: u16, v44: bool, summarise: u32) {
    let mut total_results = PrintingResults::new();
    let groups = BitsArray::from_groups((round_end + 1).into());

    let mut cache = ShuffleCache::new::<&BitsArray>(round_end.into(), v44, None);

    for round in round_start..=round_end {
        total_results += print_round(seed, round, &groups, &mut cache, summarise);
    }

    println!("+{}TOTAL{}+", "-".repeat(21), "-".repeat(21));
    println!(
        "| {:<45} |",
        format!(
            "Total Cash: {} (+{})",
            fmat_float((100.0 * total_results.result.cash).round() / 100.0),
            (round_start..=round_end)
                .map(|x| { x as u64 + 100 })
                .sum::<u64>()
        )
    );
    println!(
        "| {:<45} |",
        format!("Total FBAD(s): {}", total_results.result.num_fbads)
    );
    println!(
        "| {:<45} |",
        format!("Total BAD(s): {}", total_results.result.num_bads)
    );
    println!(
        "| {:<45} |",
        format!("Total RBE: {}", fmat_float(total_results.rbe))
    );
    println!("+{}+", "-".repeat(47));
}
