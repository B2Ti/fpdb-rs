use fpdb_rs::shared::seed_searching;


fn main() {
    std::fs::create_dir_all("database-results").unwrap();
    let num_threads: usize = 10;
    let mut threads: Vec<std::thread::JoinHandle<()>> = Vec::new();
    for i in 0..num_threads {
        let num_threads = num_threads;
        threads.push(std::thread::spawn(move || {
            let arg = seed_searching::SeedSearchingArgument::new(num_threads as u32, i as u32, false);
            seed_searching::search_seeds(arg).unwrap();
        }));
    }
    for _ in 0..num_threads {
        let thread = threads.pop().unwrap();
        thread.join().unwrap();
    }
    // let arg = seed_searching::SeedSearchingArgument::new(threads, 0, false);
    // seed_searching::search_seeds(arg).unwrap();
}
