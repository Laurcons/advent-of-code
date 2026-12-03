use std::{
    collections::HashMap,
    env,
    fs::File,
    io::{BufRead, BufReader},
    thread::current,
};

fn main() {
    println!("advent of code!");

    let args: Vec<String> = env::args().collect();
    let filename = args[1..].first().expect("usage: cargo run -- [input]");

    let puzzle_input = if filename == "input" {
        let file = File::open(filename).unwrap();
        let mut lines = BufReader::new(file).lines();
        lines.next().unwrap().unwrap()
    } else {
        filename.to_owned()
    };

    let part = 2;

    let puzzle_input = if part == 2 {
        let mut next_preferred = HashMap::new();
        next_preferred.insert(b'r', b"rvbgyo");
        next_preferred.insert(b'o', b"orvbgy");
        next_preferred.insert(b'y', b"yorvbg");
        next_preferred.insert(b'g', b"gyorvb");
        next_preferred.insert(b'b', b"bgyorv");
        next_preferred.insert(b'v', b"vbgyor");
        // count ocurrences of each letter via this new hashmap thing i found <3
        let mut freq = HashMap::new();
        for chr in puzzle_input.as_bytes() {
            freq.entry(*chr).and_modify(|c| *c += 1).or_insert(1);
        }
        let mut remaining = puzzle_input.len();
        let mut current_color = b'r';
        let mut final_program = vec![];

        while remaining > 0 {
            remaining -= 1;
            // find next best color
            let priorities = next_preferred.get(&current_color).unwrap().as_ref();
            println!("remaining: {}", remaining);
            println!("current_color: {}", current_color.escape_ascii());
            let pick = 'pick: {
                for candidate in priorities {
                    println!("candidate: {}", candidate.escape_ascii());
                    let occ = freq.get_mut(candidate);
                    if let Some(occ) = occ {
                        if *occ > 0 {
                            *occ -= 1;
                            break 'pick candidate;
                        }
                    }
                }
                panic!();
            };
            final_program.push(*pick);
            current_color = *pick;
        }
        println!("final program: {}", final_program.escape_ascii());
        String::from_utf8(final_program).unwrap()
    } else {
        puzzle_input
    };

    // both parts hit the same distance calculation code :)

    let order = b"roygbv";
    let mut current_pos = 0usize;
    let mut traveled = 0;

    for target in puzzle_input.as_bytes() {
        // go ahead one position
        current_pos += 1;
        traveled += 1;
        if current_pos >= 6 {
            current_pos = 0;
        }
        while order[current_pos] != *target {
            // go ahead
            current_pos += 1;
            traveled += 1;
            if current_pos >= 6 {
                current_pos = 0;
            }
        }
    }

    println!("traveled: {traveled}");
}
