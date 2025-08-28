use fpdb_rs::shared::{bitbuffer::BitVec, compressed_file::{CompressedFile, FileMode}};

fn main() {
    let mut file = CompressedFile::new("database-results/thread-0/cash_0-1000.bin", FileMode::Read);
    let cash_buffer = BitVec::from_vec(file.read_buffer().unwrap());
    let mut index = 0;
    for _ in 0..100 {
        let seed = cash_buffer.read56(index, 32);
        index += 32;
        println!("{seed}");
        let mut round = 141;
        while round < 1000 {
            let cash50 = cash_buffer.read56(index, 24);
            let cash = (cash50 as f64) / 50.0;
            println!("r{round} cash: {cash}");
            index += 24;
            round += 1;
        }
    }
}