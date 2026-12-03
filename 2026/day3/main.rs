use std::{
    env,
    fs::File,
    io::{BufRead, BufReader},
};

struct Tile {
    is_tree: bool,
}

type Map = Vec<Vec<Tile>>;

impl From<char> for Tile {
    fn from(value: char) -> Self {
        match value {
            '#' => Tile { is_tree: true },
            '.' => Tile { is_tree: false },
            _ => panic!("unknown tile"),
        }
    }
}

fn part1(map: &Map) -> usize {
    // 1 parse l>r t>d until you have a tree.
    // 2 when you found a tree, go to the right until you find another tree.
    // 3 when you find another tree, check to see if it forms a square. if so, count it
    // 4 if the row is not finished, return to 2
    // 5 advance to the next row
    let mut count = 0;
    for row_idx in 0..map.len() {
        let row = map.get(row_idx).unwrap();
        for col_idx in 0..row.len() {
            let cell = row.get(col_idx).unwrap();
            if cell.is_tree {
                // look for the next tree
                for col2_idx in (col_idx + 1)..row.len() {
                    let cell2 = row.get(col2_idx).unwrap();
                    if cell2.is_tree {
                        // second tree found
                        // hunt the square: get its length
                        let sq_len = col2_idx - col_idx;
                        // look downwards from both trees
                        let tree34_row_idx = row_idx + sq_len;
                        if tree34_row_idx >= map.len() {
                            continue;
                        }
                        // check if they're trees
                        let cell3 = &map[tree34_row_idx][col_idx];
                        let cell4 = &map[tree34_row_idx][col2_idx];
                        if cell3.is_tree && cell4.is_tree {
                            // we have a square! count it
                            count += 1;
                        }
                    }
                }
            }
        }
    }
    count
}

fn part2(map: &Map) -> usize {
    // basically same algorithm, but we also parse the second tree downwards.
    // 1 parse l>r t>d until you have a tree.
    // 2 when you found a tree, go to the right AND DOWNWARDS until you find another tree.
    // 3 when you find another tree, check to see if it forms a square. if so, count it
    // 4 if the row is not finished, return to 2
    // 5 advance to the next row
    let mut count = 0;
    for row_idx in 0..map.len() {
        let row = map.get(row_idx).unwrap();
        for col_idx in 0..row.len() {
            let cell = row.get(col_idx).unwrap();
            if cell.is_tree {
                // look for the next tree
                for row2_idx in row_idx..map.len() {
                    let row2 = &map[row2_idx];
                    for col2_idx in (col_idx + 1)..row.len() {
                        let cell2 = row2.get(col2_idx).unwrap();
                        if cell2.is_tree {
                            // second tree found
                            // hunt the square: get its OFFSET
                            let offset_h = col2_idx - col_idx;
                            let offset_v = row2_idx - row_idx;
                            // try to find the two other vertices
                            let row3_idx = row2_idx + offset_h;
                            let col3_idx = col2_idx.checked_sub(offset_v).unwrap_or(usize::MAX);
                            let row4_idx = row3_idx.checked_sub(offset_v).unwrap_or(usize::MAX);
                            let col4_idx = col3_idx.checked_sub(offset_h).unwrap_or(usize::MAX);
                            // check bounds
                            if row3_idx >= map.len()
                                || row4_idx >= map.len()
                                || col3_idx >= row.len()
                                || col4_idx >= row.len()
                            {
                                continue;
                            }
                            // if in bounds, check trees
                            let cell3 = &map[row3_idx][col3_idx];
                            let cell4 = &map[row4_idx][col4_idx];
                            if cell3.is_tree && cell4.is_tree {
                                count += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    count
}

fn main() {
    println!("advent of code!");

    let args: Vec<String> = env::args().collect();
    let filename = args[1..].first().expect("usage: cargo run -- [input]");

    let file = File::open(filename).unwrap();
    let lines = BufReader::new(file).lines();

    let map: Map = lines
        .map_while(Result::ok)
        .map(|line| line.chars().map(Tile::from).collect())
        .collect();
    let result1 = part1(&map);
    let result2 = part2(&map);
    println!("result part 1: {result1}");
    println!("result part 2: {result2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(rows: &[&str]) -> Map {
        rows.iter()
            .map(|s| s.chars().map(Tile::from).collect())
            .collect()
    }

    fn solve(rows: &[&str]) -> usize {
        part1(&parse(rows))
    }

    fn solve2(rows: &[&str]) -> usize {
        part2(&parse(rows))
    }

    #[test]
    fn example1() {
        let result = solve(&[
            "#...#", //
            ".....", //
            ".....", //
            ".....", //
            "#...#", //
        ]);
        assert_eq!(result, 1);
    }

    #[test]
    fn example2() {
        let result = solve(&[
            ".#..#", //
            ".....", //
            ".....", //
            ".#..#", //
            ".....", //
        ]);
        assert_eq!(result, 1);
    }

    #[test]
    fn example3() {
        let result = solve(&[
            ".....", //
            ".....", //
            ".##..", //
            ".##..", //
            ".....", //
        ]);
        assert_eq!(result, 1);
    }

    #[test]
    fn example4() {
        let result = solve(&[
            "#.###", //
            ".##.#", //
            "##.##", //
            ".#.#.", //
            ".##.#", //
        ]);
        assert_eq!(result, 1);
    }

    #[test]
    fn example5() {
        let result = solve(&[
            "#..#", //
            ".##.", //
            ".##.", //
            "#..#", //
        ]);
        assert_eq!(result, 2);
    }

    #[test]
    fn example6() {
        let result = solve(&[
            "#...#", //
            ".....", //
            "..#.#", //
            ".....", //
            "#.#.#", //
        ]);
        assert_eq!(result, 2);
    }

    #[test]
    fn example7() {
        let result = solve(&[
            "#...#..", //
            ".......", //
            "..#...#", //
            ".......", //
            "#...#..", //
            ".......", //
            "..#...#", //
        ]);
        assert_eq!(result, 2);
    }

    #[test]
    fn example8() {
        let result = solve(&[
            ".##..", //
            ".##.#", //
            ".....", //
            "#.##.", //
            "..##.", //
        ]);
        assert_eq!(result, 2);
    }

    #[test]
    fn example9() {
        let result = solve(&[
            "#.#.#", //
            ".....", //
            "#.#.#", //
            ".....", //
            "#.#.#", //
        ]);
        assert_eq!(result, 5);
    }

    #[test]
    fn example10() {
        let result = solve(&[
            "#####", //
            "#####", //
            "#####", //
            "#####", //
            "#####", //
        ]);
        assert_eq!(result, 30);
    }

    #[test]
    fn part2_example1() {
        let result = solve2(&[
            "#...#", //
            ".....", //
            ".....", //
            ".....", //
            "#...#", //
        ]);
        assert_eq!(result, 1);
    }

    #[test]
    fn part2_example2() {
        let result = solve2(&[
            ".#...", //
            "....#", //
            ".....", //
            "#....", //
            "...#.", //
        ]);
        assert_eq!(result, 1);
    }

    #[test]
    fn part2_example3() {
        let result = solve2(&[
            "..#..", //
            ".....", //
            "#...#", //
            ".....", //
            "..#..", //
        ]);
        assert_eq!(result, 1);
    }

    #[test]
    fn part2_example4() {
        let result = solve2(&[
            "....#..", //
            ".......", //
            "#......", //
            ".......", //
            "......#", //
            ".......", //
            "..#....", //
        ]);
        assert_eq!(result, 1);
    }

    #[test]
    fn part2_example5() {
        let result = solve2(&[
            "#..#..#", //
            ".......", //
            ".......", //
            "#..#..#", //
            ".......", //
            ".......", //
            "#..#..#", //
        ]);
        assert_eq!(result, 6);
    }

    #[test]
    fn part2_example6() {
        let result = solve2(&[
            "..#....", //
            "....#..", //
            ".#....#", //
            "...#...", //
            "#....#.", //
            "..#....", //
            "....#..", //
        ]);
        assert_eq!(result, 6);
    }

    #[test]
    fn part2_example7() {
        let result = solve2(&[
            "#.###", //
            ".##.#", //
            "##.##", //
            ".#.#.", //
            ".##.#", //
        ]);
        assert_eq!(result, 5);
    }

    #[test]
    fn part2_example8() {
        let result = solve2(&[
            "#######", //
            "#######", //
            "#######", //
            "#######", //
            "#######", //
            "#######", //
            "#######", //
        ]);
        assert_eq!(result, 196);
    }
}
