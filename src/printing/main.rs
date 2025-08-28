use argparse::{ArgumentParser, IncrBy, Store, StoreTrue};
use fpdb_rs::shared::seed_printing::print_seeds;

fn print(seed: u32, round_start: u16, round_end: u16){
    println!("{seed} {round_start} {round_end}");
}

fn main() {
    let mut seed: u32 = 0;
    let mut round_start: u16 = 0;
    let mut round_end: u16 = 0;
    let mut v44: bool = false;
    let mut summarise: u32 = 0;

    {
        let mut args = ArgumentParser::new();
        args.refer(&mut seed)
            .add_argument("seed", Store, "the seed");
        args.refer(&mut round_start)
            .add_argument("round start", Store, "the first round to search");
        args.refer(&mut round_end)
            .add_argument("round end", Store, "the last round to search");
        args.refer(&mut v44)
            .add_option(&["--v44"], StoreTrue, "to use version 44 groups");
        args.refer(&mut summarise)
            .add_option(&["-t"], IncrBy(1), "summary level");
        args.parse_args().unwrap();
    }

    print(seed, round_start, round_end);

    print_seeds(seed, round_start, round_end, v44, summarise);
}

