use std::{
    collections::VecDeque,
    env,
    fs::File,
    io::{BufRead, BufReader},
};

fn is_solution(barcode: &Vec<char>, current: &Vec<char>) -> bool {
    let currlen = current.len();
    for idx in 0..barcode.len() {
        let curr = current[idx % currlen];
        let barc = barcode[idx];
        if barc != '?' && curr != barc {
            // println!("checked {current:?} against {:?}: false", barcode);
            return false;
        }
    }
    // println!("checked {current:?} against {:?}: true", barcode);
    true
}

fn solve_barcode_part1(barcode: &str) -> usize {
    let barcode: Vec<char> = barcode.chars().collect();
    let mut queue: VecDeque<Vec<char>> = VecDeque::new();
    queue.push_back(vec![]);
    let mut i = 0;
    loop {
        let q = queue.pop_front();
        if q.is_none() {
            break;
        }
        let q = q.unwrap();
        let mut curr = q.clone();
        for lett in "roygbv".chars() {
            curr.push(lett);
            if is_solution(&barcode, &curr) {
                return curr.len();
            }
            if curr.len() == barcode.len() {
                return curr.len();
            }
            queue.push_back(curr.clone());
            curr.pop();
        }
        i += 1;
        if i == 100000 {
            println!("queue: {}", queue.len());
            i = 0;
        }
    }
    0
}

fn solve_barcode_part2(barcode: &str) -> usize {
    let barcode: Vec<char> = barcode.chars().collect();
    // for each possible length, find the first in which...
    (1..=barcode.len())
        .find(|supp_len| {
            // all lanes...
            (0..*supp_len).all(|lane| {
                let mut found_letter: Option<char> = None;
                // have the same letter (or '?') along their length
                (lane..barcode.len()).step_by(*supp_len).all(|i| {
                    let lett = barcode[i];
                    if lett != '?' {
                        if let Some(found_letter) = found_letter {
                            if found_letter != lett {
                                return false;
                            }
                        } else {
                            found_letter = Some(lett);
                        }
                    }
                    true
                })
            })
        })
        .unwrap_or(0)
}

fn main() {
    println!("advent of code!");

    let args: Vec<String> = env::args().collect();
    let filename = args[1..].first().expect("usage: cargo run -- [input]");
    let file = File::open(filename).unwrap();
    let lines = BufReader::new(file).lines();

    let part = 2;
    if part == 1 {
        let mut total = 0;
        for line in lines.map_while(Result::ok) {
            let count = solve_barcode_part1(&line);
            total += count;
            println!("{line} -> {count}");
        }
        println!("final answer {total}");
    } else if part == 2 {
        let line = lines.map_while(Result::ok).collect::<String>();
        println!("{line}");
        let count = solve_barcode_part2(&line);
        println!("count: {count}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example1() {
        assert_eq!(solve_barcode_part1("rgbrgbrgbr"), 3);
    }

    #[test]
    fn example2() {
        assert_eq!(solve_barcode_part1("?rv"), 2);
    }

    #[test]
    fn example3() {
        assert_eq!(solve_barcode_part1("o??v???y"), 5);
    }

    #[test]
    fn example4() {
        assert_eq!(solve_barcode_part1("??bg?v??"), 4);
    }

    #[test]
    fn example5() {
        assert_eq!(solve_barcode_part1("??b?????"), 1);
    }

    #[test]
    fn example6() {
        assert_eq!(solve_barcode_part1("???"), 1);
    }

    #[test]
    fn example_total() {
        let barcodes = [
            "rgbrgbrgbr",
            "?rv",
            "o??v???y",
            "??bg?v??",
            "??b?????",
            "???",
        ];
        let total: usize = barcodes.into_iter().map(solve_barcode_part1).sum();
        assert_eq!(total, 16);
    }

    #[test]
    fn part2_example1() {
        assert_eq!(solve_barcode_part2("rgbrgbrgbr"), 3);
    }

    #[test]
    fn part2_example2() {
        assert_eq!(solve_barcode_part2("?rv"), 2);
    }

    #[test]
    fn part2_example3() {
        assert_eq!(solve_barcode_part2("o??v???y"), 5);
    }

    #[test]
    fn part2_example4() {
        assert_eq!(solve_barcode_part2("??bg?v??"), 4);
    }

    #[test]
    fn part2_example5() {
        assert_eq!(solve_barcode_part2("??b?????"), 1);
    }

    #[test]
    fn part2_example6() {
        assert_eq!(solve_barcode_part2("???"), 1);
    }

    #[test]
    fn part2_example7() {
        assert_eq!(
            solve_barcode_part2(
                "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"
            ),
            16
        );
    }
}
