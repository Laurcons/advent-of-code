use std::{
    env,
    fs::File,
    io::{BufRead, BufReader},
};

fn find_digit_rec(
    n: &[u8],
    n_len: usize,
    solution: &mut Vec<u8>,
    solution_len: usize,
    solution_k: usize,
) {
    let mut max: u8 = b'0';
    let mut max_pos = 0;
    for k in 0..n_len + solution_k + 1 - solution_len {
        if n[k] > max {
            max = n[k];
            max_pos = k;
        }
    }
    solution[solution_k] = max;
    if solution_k >= solution_len - 1 {
        return;
    }
    find_digit_rec(
        &n[max_pos + 1..],
        n_len - max_pos - 1,
        solution,
        solution_len,
        solution_k + 1,
    );
}

fn main() {
    println!("advent of code!");

    let args: Vec<String> = env::args().collect();
    let filename = args[1..].first().expect("usage: cargo run -- [input]");
    let file = File::open(filename).unwrap();
    let lines = BufReader::new(file).lines();

    let mut sum = 0;
    let subset_len = 12; // part1 has 2, part2 has 12

    for line in lines.map_while(Result::ok).map(|s| s.into_bytes()) {
        let mut solution = vec![b'0'; subset_len];
        find_digit_rec(&line, line.len(), &mut solution, subset_len, 0);
        let solution = String::from_utf8(solution).unwrap();
        let line = String::from_utf8(line).unwrap();
        println!("from {line} to {solution}");
        sum += solution.parse::<i64>().unwrap();
    }

    println!("sum={sum}");
}
