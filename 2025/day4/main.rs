use std::{
    env,
    fs::File,
    io::{BufRead, BufReader},
};

struct Tile {
    is_paper: bool,
    is_accessible: bool,
}

fn is_accessible(map: &Vec<Vec<Tile>>, x: usize, y: usize) -> bool {
    let mut count = 0;
    let x_deltas = [-1isize, 0, 1];
    let y_deltas = [-1isize, 0, 1];
    for xd in x_deltas {
        for yd in y_deltas {
            if xd == 0 && yd == 0 {
                continue;
            }
            let tile = x
                .checked_add_signed(xd)
                .and_then(|x| map.get(x))
                .and_then(|r| y.checked_add_signed(yd).and_then(|y| r.get(y)));
            if tile.is_some_and(|t| t.is_paper) {
                count += 1;
            }
        }
    }
    count < 4
}

fn print_map(map: &Vec<Vec<Tile>>) {
    for x in 0..map.len() {
        for y in 0..map[x].len() {
            print!(
                "{}",
                if map[x][y].is_paper {
                    if map[x][y].is_accessible { "X" } else { "@" }
                } else {
                    "."
                }
            );
        }
        println!();
    }
}

fn main() {
    println!("advent of code!");

    let args: Vec<String> = env::args().collect();
    let filename = args[1..].first().expect("usage: cargo run -- [input]");
    let file = File::open(filename).unwrap();
    let lines = BufReader::new(file).lines();

    let mut map: Vec<Vec<Tile>> = lines
        .map_while(Result::ok)
        .map(|line| {
            line.bytes()
                .map(|b| match b {
                    b'.' => Tile {
                        is_paper: false,
                        is_accessible: false,
                    },
                    b'@' => Tile {
                        is_paper: true,
                        is_accessible: false,
                    },
                    _ => panic!("line: {line}"),
                })
                .collect()
        })
        .collect();

    let one_pass = false; // part1: true, part2: false

    print_map(&map);
    println!("---");

    let mut total_count = 0;

    loop {
        let mut pass_count = 0;
        for x in 0..map.len() {
            for y in 0..map[0].len() {
                if map[x][y].is_paper && is_accessible(&map, x, y) {
                    pass_count += 1;
                    map[x][y].is_accessible = true;
                }
            }
        }
        print_map(&map);
        println!("---");
        total_count += pass_count;
        if pass_count == 0 || one_pass {
            break;
        }
        // clean up the accessible papers
        for x in 0..map.len() {
            for y in 0..map[0].len() {
                if map[x][y].is_paper && map[x][y].is_accessible {
                    map[x][y].is_paper = false;
                    map[x][y].is_accessible = false;
                }
            }
        }
    }

    print_map(&map);

    println!("count:\n{total_count}");
}
