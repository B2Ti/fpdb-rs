use fpdb_rs::shared::seed_searching::{self, SeedSearchingArgument};

fn main() {
    std::fs::create_dir_all("database-results").unwrap();
    let test_arg1 = SeedSearchingArgument {
        thread_index: 0,
        seed_start: 0,
        fragment_size: 100,
        fragments_per_file: 10,
        num_files: 3,
        round_start: 141,
        round_end: 1000,
        version_44: false,
    };
    let test_arg2 = SeedSearchingArgument {
        thread_index: 1,
        seed_start: 3000,
        fragment_size: 100,
        fragments_per_file: 10,
        num_files: 3,
        round_start: 141,
        round_end: 1000,
        version_44: false,
    };
    seed_searching::search_seeds(test_arg1).unwrap();
    println!("\ndone it1");
    seed_searching::search_seeds(test_arg2).unwrap();
    println!("\ndone it2");
}
