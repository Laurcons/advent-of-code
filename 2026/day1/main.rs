use std::{
    env,
    fs::File,
    io::{BufRead, BufReader},
};

fn main() {
    println!("advent of code!");

    let args: Vec<String> = env::args().collect();
    let filename = args[1..].first().expect("usage: cargo run -- [input]");
    let file = File::open(filename).unwrap();
    let lines = BufReader::new(file).lines();

    let mut freq = [0; 1000];
    for line in lines.map_while(Result::ok) {
        let crate_id = line.parse::<usize>().unwrap();
        freq[crate_id] += 1;
    }

    let mut idx_freq: Vec<(usize, &i32)> = freq.iter().enumerate().filter(|x| *x.1 > 0).collect();
    println!("{:?}", idx_freq);
    let len = idx_freq.len();

    idx_freq.select_nth_unstable_by_key(len - 3, |x| x.1);
    let result = idx_freq[len - 1].0 * idx_freq[len - 2].0 * idx_freq[len - 3].0;
    println!(
        "result part 1: {} * {} * {} = {}",
        idx_freq[len - 1].0,
        idx_freq[len - 2].0,
        idx_freq[len - 3].0,
        result
    );

    idx_freq.select_nth_unstable_by_key(2, |x| x.1);
    let result = idx_freq[0].0 * idx_freq[1].0 * idx_freq[2].0;
    println!(
        "result part 2: {} * {} * {} = {}",
        idx_freq[0].0, idx_freq[1].0, idx_freq[2].0, result
    );
}
