use std::{
    collections::{HashMap, HashSet, VecDeque},
    env,
    fs::File,
    io::{BufRead, BufReader},
};

use grid::Grid;
use nom::{
    Parser,
    character::complete::{char, line_ending, u32},
    combinator::all_consuming,
    multi::separated_list1,
    sequence::separated_pair,
};

// this solution is BAD it SUCKS and it fucked MY LIFE

type Tile = u32;
type AdjList = HashMap<Tile, HashSet<Tile>>;

fn find_diagonal(adj_list: &AdjList, start: u32) -> (HashSet<u32>, HashSet<u32>) {
    let mut next: VecDeque<u32> = VecDeque::new();
    let mut visited: HashSet<u32> = HashSet::new();
    next.push_back(start);
    visited.insert(start);
    let mut corners: HashSet<u32> = HashSet::new();
    let mut last_round = 1;
    while let Some(curr) = next.pop_front() {
        let neighs: HashSet<u32> = adj_list.get(&curr).unwrap().iter().copied().collect();
        for neigh in neighs.iter().copied() {
            if visited.contains(&neigh) {
                continue;
            }
            next.push_back(neigh);
            visited.insert(neigh);
            if adj_list.get(&neigh).unwrap().len() == 2 && neigh != start {
                corners.insert(neigh);
            }
        }
        last_round -= 1;
        if last_round == 0 {
            if corners.len() > 0 {
                return (corners, HashSet::from_iter(next));
            } else {
                last_round = next.len();
            }
        }
        // println!("processed {curr}.");
        // println!("  next: {next:?}");
        // println!("  corners: {corners:?}");
        // println!("  last_round: {last_round:?}");
    }
    panic!("find_diagonal did not find diagonals");
}

fn solve_part1(adj_list: &AdjList) -> u32 {
    let one_corner = adj_list.iter().find(|row| row.1.len() == 2).unwrap();
    let (corners, diag1) = find_diagonal(adj_list, *one_corner.0);
    let (_, diag2) = find_diagonal(adj_list, corners.iter().copied().next().unwrap());
    let intersection: Vec<u32> = diag1.intersection(&diag2).copied().collect();
    assert_eq!(
        intersection.len(),
        1,
        "intersection yielded multiple values"
    );
    intersection[0]
}

fn solve_part2(adj_list: &AdjList) -> (i32, i32) {
    let one_corner = adj_list.iter().find(|row| row.1.len() == 2).unwrap();
    let (corners, _) = find_diagonal(adj_list, *one_corner.0);
    let corners: Vec<u32> = corners.into_iter().collect();
    // pinpoint one row: corner to corner (one_corner to corners[0])
    let mut row: Vec<u32> = vec![];
    // println!("corners {corners:?}");
    // println!("one_corner {:?}", *one_corner.0);
    let mut curr = *one_corner.0;
    // println!("curr {curr:?}");
    row.push(curr);
    // start with a neigh of curr. We need to pick a "direction" and we might
    //  reach either of our found corners
    curr = adj_list[&curr].iter().copied().next().unwrap();
    // println!("curr {curr:?}");
    row.push(curr);
    // let mut it = 0;
    while !corners.contains(&curr) {
        // find the neigh that has three neighs and continue ahead
        curr = adj_list[&curr]
            .iter()
            .copied()
            .map(|n| (n, adj_list.get(&n).unwrap().len()))
            .find(|(n, nns)| (*nns == 3 && *n != row[row.len() - 2]) || corners.contains(n))
            .unwrap()
            .0;
        row.push(curr);
        // println!("curr {curr:?}");
        // println!("row {row:?}");
        // it += 1;
        // if it > 10 {
        //     panic!("it > 10");
        // }
    }
    // we have a line
    println!("first row {row:?}");
    let mut grid: Grid<u32> = Grid::new(row.len() - 1, row.len());
    grid.insert_row(0, row.clone());
    assert_eq!(adj_list.len(), grid.rows() * grid.cols());
    // iterate over rows 1..end and fill in the gaps
    let mut visited: HashSet<u32> = HashSet::from_iter(row.iter().copied());
    for r in 1..grid.rows() {
        for c in 0..grid.cols() {
            let value = if c == 0 {
                let top = grid.get(r - 1, c).unwrap();
                *adj_list
                    .iter()
                    .find(|(n, set)| set.contains(top) && !visited.contains(n))
                    .unwrap()
                    .0
            } else {
                let top = grid.get(r - 1, c).unwrap();
                let left = grid.get(r, c - 1).unwrap();
                *adj_list
                    .iter()
                    .find(|(n, set)| {
                        set.contains(top) && set.contains(left) && !visited.contains(n)
                    })
                    .unwrap()
                    .0
            };
            grid[(r, c)] = value;
            visited.insert(value);
        }
    }
    println!("grid {grid:?}");
    let mut it = 0;
    let check = |grid: &Grid<u32>| {
        // the coords we're looking for are "relative": our
        //  square might sit in a different place on the coords grid,
        //  not necessarily with the top-left corner at 0,0
        // attempt to find the offset based on light 1
        let coords: (usize, usize) = grid.indexed_iter().find(|(_, n)| **n == 1).unwrap().0;
        let offset = (coords.0 as i32 - 47, coords.1 as i32 - 30);
        (
            grid.get(47 + offset.0, 30 + offset.1).copied().unwrap_or(0) == 1
                && grid.get(29 + offset.0, 59 + offset.1).copied().unwrap_or(0) == 2
                && grid.get(56 + offset.0, 35 + offset.1).copied().unwrap_or(0) == 3,
            offset,
        )
    };
    let mut ch = check(&grid);
    while !ch.0 {
        it += 1;
        grid.rotate_left();
        if it == 4 {
            grid.transpose();
        }
        ch = check(&grid);
        if it > 8 {
            panic!("it > 8");
        }
    }
    for r in 0..grid.rows() {
        for c in 0..grid.cols() {
            if grid[(r, c)] == 2026 {
                return (r as i32 - ch.1.0, c as i32 - ch.1.1);
            }
        }
    }
    panic!();
}

// parse and make sure connections are mirrored
//  (they are not in the input)
fn parse(input: &str) -> AdjList {
    let adj_list: nom::IResult<&str, AdjList> = all_consuming(
        separated_list1(
            line_ending,
            separated_pair(u32, char('-'), separated_list1(char(','), u32)),
        )
        .map(|list| {
            let mut adj_list: AdjList = HashMap::new();
            list.into_iter().for_each(|(from, tos)| {
                adj_list
                    .entry(from)
                    .and_modify(|set| {
                        tos.iter().copied().for_each(|to| {
                            set.insert(to);
                        });
                    })
                    .or_insert(HashSet::from_iter(tos.iter().copied()));
                for to in tos {
                    adj_list
                        .entry(to)
                        .and_modify(|set| {
                            set.insert(from);
                        })
                        .or_insert(HashSet::from_iter([from]));
                }
            });
            adj_list
        }),
    )
    .parse(input);
    adj_list.unwrap().1
}

fn main() -> anyhow::Result<()> {
    println!("advent of code!");

    let args: Vec<String> = env::args().collect();
    let filename = args[1..].first().expect("usage: cargo run -- [input]");
    let file = File::open(filename).unwrap();
    let lines = BufReader::new(file).lines();

    let input = lines.map_while(Result::ok).collect::<Vec<_>>().join("\n");
    let adj_list = parse(&input[..]);
    let result1 = solve_part1(&adj_list);
    println!("result part 1: {result1}");
    let result2 = solve_part2(&adj_list);
    println!("result part 2: {result2:?}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    //// PARSING TESTS ////////////////////////////////////////////////////////

    // builds the expected adjacency list from a readable table
    fn adj(entries: &[(Tile, &[Tile])]) -> AdjList {
        entries
            .iter()
            .map(|(tile, neighbours)| (*tile, neighbours.iter().copied().collect()))
            .collect()
    }

    // input text for a side x side grid, ids 1.. row by row, where each
    // light lists only its right and down neighbours
    fn grid_input(side: u32) -> String {
        let mut lines = vec![];
        for row in 0..side {
            for col in 0..side {
                let id = row * side + col + 1;
                let mut neighbours = vec![];
                if col + 1 < side {
                    neighbours.push(id + 1);
                }
                if row + 1 < side {
                    neighbours.push(id + side);
                }
                if !neighbours.is_empty() {
                    let list: Vec<String> = neighbours.iter().map(u32::to_string).collect();
                    lines.push(format!("{id}-{}", list.join(",")));
                }
            }
        }
        lines.join("\n")
    }

    #[test]
    fn parse_single_connection() {
        // a connection is undirected: both lights know about each other
        assert_eq!(parse("1-2"), adj(&[(1, &[2]), (2, &[1])]));
    }

    #[test]
    fn parse_several_neighbours_on_one_line() {
        let expected = adj(&[(5, &[7, 6, 2]), (7, &[5]), (6, &[5]), (2, &[5])]);
        assert_eq!(parse("5-7,6,2"), expected);
    }

    #[test]
    fn parse_multi_digit_ids() {
        let expected = adj(&[(10, &[200, 3000]), (200, &[10]), (3000, &[10])]);
        assert_eq!(parse("10-200,3000"), expected);
    }

    #[test]
    fn parse_connection_written_in_both_directions() {
        // saying it twice must not duplicate anything
        assert_eq!(parse("1-2\n2-1"), adj(&[(1, &[2]), (2, &[1])]));
    }

    // not expected from the dataset
    // #[test]
    // fn parse_light_with_two_lines_of_its_own() {
    //     // light 1 is the start of two separate lines: both must be kept
    //     let expected = adj(&[(1, &[2, 3]), (2, &[1]), (3, &[1])]);
    //     assert_eq!(parse("1-2\n1-3"), expected);
    // }

    #[test]
    fn parse_light_seen_as_neighbour_before_its_own_line() {
        // light 2 appears as a neighbour first, then gets a line of its own
        let expected = adj(&[(1, &[2]), (2, &[1, 3]), (3, &[2])]);
        assert_eq!(parse("1-2\n2-3"), expected);
    }

    #[test]
    fn parse_light_seen_as_neighbour_after_its_own_line() {
        // same as above with the lines swapped
        let expected = adj(&[(1, &[2]), (2, &[1, 3]), (3, &[2])]);
        assert_eq!(parse("2-3\n1-2"), expected);
    }

    #[test]
    fn parse_puzzle_example_matches_the_drawn_grid() {
        //   4--9--2
        //   |  |  |
        //   1--6--5
        //   |  |  |
        //   3--8--7
        let expected = adj(&[
            (4, &[9, 1]),
            (9, &[4, 2, 6]),
            (2, &[9, 5]),
            (1, &[4, 6, 3]),
            (6, &[9, 1, 5, 8]),
            (5, &[2, 6, 7]),
            (3, &[1, 8]),
            (8, &[6, 3, 7]),
            (7, &[5, 8]),
        ]);
        let input = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";
        assert_eq!(parse(input), expected);
    }

    #[test]
    fn parse_no_light_is_its_own_neighbour() {
        let input = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";
        for (tile, neighbours) in parse(input) {
            assert!(!neighbours.contains(&tile), "{tile} is next to itself");
        }
    }

    #[test]
    fn parse_every_connection_is_symmetric() {
        let adj_list = parse(&grid_input(5));
        for (from, neighbours) in &adj_list {
            for to in neighbours {
                assert!(
                    adj_list[to].contains(from),
                    "{from} lists {to}, but {to} does not list {from}"
                );
            }
        }
    }

    #[test]
    fn parse_5x5_grid_shape() {
        let adj_list = parse(&grid_input(5));
        assert_eq!(adj_list.len(), 25);
        assert_eq!(adj_list[&1].len(), 2); // corner
        assert_eq!(adj_list[&25].len(), 2); // opposite corner
        assert_eq!(adj_list[&2].len(), 3); // edge
        assert_eq!(adj_list[&13].len(), 4); // centre
        assert_eq!(adj_list[&13], HashSet::from([8, 12, 14, 18]));
    }

    //// SOLVING TESTS ////////////////////////////////////////////////////////

    // from the puzzle page (3x3 grid)
    #[test]
    fn example1() {
        let input = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";
        assert_eq!(solve_part1(&parse(input)), 6);
    }

    // my own cases below

    // ids laid out row by row, each light lists its right and down neighbours
    #[test]
    fn row_major_3x3() {
        let input = "1-2,4\n2-3,5\n3-6\n4-5,7\n5-6,8\n6-9\n7-8\n8-9";
        assert_eq!(solve_part1(&parse(input)), 5);
    }

    // same grid, but every connection is written the other way around
    // (connections are undirected, so the answer must not change)
    #[test]
    fn connections_are_undirected() {
        let input = "2-1\n3-2\n4-1\n5-2,4\n6-3,5\n7-4\n8-5,7\n9-6,8";
        assert_eq!(solve_part1(&parse(input)), 5);
    }

    // same grid, lines in a scrambled order
    #[test]
    fn line_order_does_not_matter() {
        let input = "8-9\n5-6,8\n1-2,4\n7-8\n6-9\n4-5,7\n3-6\n2-3,5";
        assert_eq!(solve_part1(&parse(input)), 5);
    }

    // 5x5 grid, ids 1..=25 row by row
    #[test]
    fn row_major_5x5() {
        let input = "\
1-2,6
2-3,7
3-4,8
4-5,9
5-10
6-7,11
7-8,12
8-9,13
9-10,14
10-15
11-12,16
12-13,17
13-14,18
14-15,19
15-20
16-17,21
17-18,22
18-19,23
19-20,24
20-25
21-22
22-23
23-24
24-25";
        assert_eq!(solve_part1(&parse(input)), 13);
    }
}
