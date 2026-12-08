use std::{
    collections::{HashMap, HashSet},
    env,
    fs::{read_to_string, write},
};

use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::{tag, take_while1},
    character::complete::{line_ending, space1},
    combinator::all_consuming,
    multi::separated_list1,
    sequence::{preceded, separated_pair, terminated},
};

#[derive(Debug, PartialEq)]
struct Location {
    name: String,
    instr: Instruction,
}
#[derive(Debug, PartialEq, Clone)]
enum Instruction {
    IsAt(u32, u32),
    IsFrom(i32, i32, String),
    IsBetween(String, String),
    IsInLineWith(String, String), // inference
}

fn parse_location_name(str: &str) -> IResult<&str, &str> {
    take_while1(|c: char| c.is_uppercase()).parse(str)
}

fn parse(input: &str) -> HashMap<String, Vec<Instruction>> {
    // instructions without the source
    let mut map = HashMap::new();
    all_consuming(separated_list1(
        line_ending,
        // parse location name
        (
            terminated(parse_location_name, space1),
            alt((
                // parse between
                preceded(
                    tag("is between "),
                    separated_pair(parse_location_name, tag(" and "), parse_location_name)
                        .map(|r| (r.0.to_owned(), r.1.to_owned())),
                )
                .map(|r| Instruction::IsBetween(r.0, r.1)),
                // parse is at
                preceded(
                    tag("is at "),
                    separated_pair(
                        nom::character::complete::u32,
                        tag(","),
                        nom::character::complete::u32,
                    ),
                )
                .map(|r| Instruction::IsAt(r.0, r.1)),
                // parse is from
                preceded(
                    tag("is "),
                    separated_pair(
                        separated_pair(
                            nom::character::complete::i32,
                            tag(","),
                            nom::character::complete::i32,
                        ),
                        tag(" from "),
                        parse_location_name,
                    ),
                )
                .map(|r| Instruction::IsFrom(r.0.0, r.0.1, r.1.to_owned())),
            )),
        )
            .map(|(name, instr)| Location {
                name: name.to_owned(),
                instr,
            }),
    ))
    .parse(input)
    .unwrap()
    .1
    .into_iter()
    .for_each(|location| {
        map.entry(location.name)
            .and_modify(|lst: &mut Vec<Instruction>| lst.push(location.instr.clone()))
            .or_insert(vec![location.instr.clone()]);
    });
    map
}

fn fill_inferences(
    old_map: HashMap<String, Vec<Instruction>>,
) -> HashMap<String, Vec<Instruction>> {
    let mut new_map = HashMap::new();
    for (name, instrs) in old_map {
        for instr in instrs.iter() {
            new_map
                .entry(name.clone())
                .and_modify(|is: &mut Vec<Instruction>| is.push(instr.clone()))
                .or_insert(vec![instr.clone()]);
            // add mirrors
            match instr {
                Instruction::IsBetween(from, to) => {
                    let instr1 = Instruction::IsInLineWith(name.clone(), to.clone());
                    let instr2 = Instruction::IsInLineWith(name.clone(), from.clone());
                    new_map
                        .entry(from.clone())
                        .and_modify(|is| is.push(instr1.clone()))
                        .or_insert(vec![instr1]);
                    new_map
                        .entry(to.clone())
                        .and_modify(|is| is.push(instr2.clone()))
                        .or_insert(vec![instr2]);
                }
                Instruction::IsFrom(x, y, other) => {
                    let x = x.clone();
                    let y = y.clone();
                    let instr = Instruction::IsFrom(-x, -y, name.clone());
                    new_map
                        .entry(other.clone())
                        .and_modify(|is| is.push(instr.clone()))
                        .or_insert(vec![instr]);
                }
                _ => {}
            }
        }
    }
    new_map
}

struct Finder {
    locations: HashMap<String, Vec<Instruction>>,
    known_locations: HashMap<String, (u32, u32)>,
}

impl Finder {
    pub fn new(instr: HashMap<String, Vec<Instruction>>) -> Self {
        Finder {
            locations: instr,
            known_locations: HashMap::new(),
        }
    }

    pub fn find(&mut self, loc_name: &String) -> Option<(u32, u32)> {
        self.find_rec(loc_name, HashSet::new())
    }

    pub fn find_rec(
        &mut self,
        loc_name: &String,
        mut visited: HashSet<String>,
    ) -> Option<(u32, u32)> {
        // print!("looking for {loc_name}.. ");
        // look in cache
        if let Some(coords) = self.known_locations.get(loc_name) {
            // println!("cached at {coords:?}");
            return Some(coords.clone());
        }
        // check if visited
        if visited.contains(loc_name) {
            return None;
        }
        visited.insert(loc_name.clone());
        let instrs = self.locations.get(loc_name)?.clone();
        for instr in instrs {
            let coords = match instr {
                Instruction::IsAt(x, y) => {
                    let x = x.clone();
                    let y = y.clone();
                    Some((x, y))
                }
                Instruction::IsFrom(ofx, ofy, from_name) => {
                    let ofx = ofx.clone();
                    let ofy = ofy.clone();
                    let Some((otx, oty)) = self.find_rec(&from_name.clone(), visited.clone())
                    else {
                        continue;
                    };
                    Some((
                        otx.checked_add_signed(ofx).unwrap(),
                        oty.checked_add_signed(ofy).unwrap(),
                    ))
                }
                Instruction::IsBetween(from_name, to_name) => {
                    let from_name = from_name.clone();
                    let to_name = to_name.clone();
                    let Some((xf, yf)) = self.find_rec(&from_name, visited.clone()) else {
                        continue;
                    };
                    let Some((xt, yt)) = self.find_rec(&to_name, visited.clone()) else {
                        continue;
                    };
                    Some(((xf + xt) / 2, (yf + yt) / 2))
                }
                Instruction::IsInLineWith(middle, far) => {
                    let middle = middle.clone();
                    let far = far.clone();
                    let Some((xm, ym)) = self.find_rec(&middle, visited.clone()) else {
                        continue;
                    };
                    let Some((xf, yf)) = self.find_rec(&far, visited.clone()) else {
                        continue;
                    };
                    Some((xm * 2 - xf, ym * 2 - yf))
                }
            };
            if let Some(coords) = coords {
                self.known_locations.insert(loc_name.clone(), coords);
            }
            if let Some(coords) = coords {
                return Some(coords);
            }
        }
        None
    }

    pub fn get_known_locations(&self) -> HashMap<String, (u32, u32)> {
        self.known_locations.clone()
    }
}

fn solve_part1(input: &str) -> (u32, u32) {
    Finder::new(parse(input))
        .find(&"SHOVEL".to_owned())
        .unwrap()
}

fn solve_part2(input: &str) -> (u32, u32) {
    Finder::new(fill_inferences(parse(input)))
        .find(&"X".to_owned())
        .unwrap()
}

fn main() {
    println!("advent of code!");

    let args: Vec<String> = env::args().collect();
    let filename = args[1..].first().expect("usage: cargo run -- [input]");
    let contents = read_to_string(filename).unwrap();

    let res1 = solve_part1(&contents);
    println!("Coords of SHOVEL: {res1:?}");

    let res2 = solve_part2(&contents);
    println!("Coords of SHOVEL: {res2:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    //// PARSING TESTS ////////////////////////////////////////////////////////

    #[test]
    fn parse_is_at() {
        assert_eq!(
            parse("A is at 10,20"),
            HashMap::from([("A".to_owned(), vec![Instruction::IsAt(10, 20)])])
        );
    }

    #[test]
    fn parse_is_from() {
        assert_eq!(
            parse("B is +17,-161 from A"),
            HashMap::from([(
                "B".to_owned(),
                vec![Instruction::IsFrom(17, -161, "A".to_owned())]
            )])
        );
    }

    #[test]
    fn parse_is_from_negative_first() {
        assert_eq!(
            parse("B is -2,+8 from A"),
            HashMap::from([(
                "B".to_owned(),
                vec![Instruction::IsFrom(-2, 8, "A".to_owned())]
            )])
        );
    }

    #[test]
    fn parse_is_from_signed_zeroes() {
        assert_eq!(
            parse("B is +0,-0 from A"),
            HashMap::from([(
                "B".to_owned(),
                vec![Instruction::IsFrom(0, 0, "A".to_owned())]
            )])
        );
    }

    #[test]
    fn parse_is_between() {
        assert_eq!(
            parse("Z is between X and Y"),
            HashMap::from([(
                "Z".to_owned(),
                vec![Instruction::IsBetween("X".to_owned(), "Y".to_owned())]
            )])
        );
    }

    #[test]
    fn parse_several_lines_and_long_names() {
        // the result is a map keyed by name, so line order no longer matters
        let input = "SHOVEL is between LEFT and RIGHT\nLEFT is at 1,2\nRIGHT is +3,-4 from LEFT";
        assert_eq!(
            parse(input),
            HashMap::from([
                (
                    "SHOVEL".to_owned(),
                    vec![Instruction::IsBetween(
                        "LEFT".to_owned(),
                        "RIGHT".to_owned()
                    )]
                ),
                ("LEFT".to_owned(), vec![Instruction::IsAt(1, 2)]),
                (
                    "RIGHT".to_owned(),
                    vec![Instruction::IsFrom(3, -4, "LEFT".to_owned())]
                ),
            ])
        );
    }

    #[test]
    fn parse_same_name_on_several_lines_keeps_every_instruction_in_line_order() {
        let input = "A is at 1,2\nA is +3,+4 from B\nA is between C and D";
        assert_eq!(
            parse(input),
            HashMap::from([(
                "A".to_owned(),
                vec![
                    Instruction::IsAt(1, 2),
                    Instruction::IsFrom(3, 4, "B".to_owned()),
                    Instruction::IsBetween("C".to_owned(), "D".to_owned()),
                ]
            )])
        );
    }

    #[test]
    fn parse_repeated_names_are_grouped_per_name() {
        let input = "A is at 1,2\nB is at 3,4\nA is at 5,6";
        assert_eq!(
            parse(input),
            HashMap::from([
                (
                    "A".to_owned(),
                    vec![Instruction::IsAt(1, 2), Instruction::IsAt(5, 6)]
                ),
                ("B".to_owned(), vec![Instruction::IsAt(3, 4)]),
            ])
        );
    }

    //// INFERENCE TESTS (fill_inferences) /////////////////////////////////////

    // the order of instructions inside one place's Vec depends on HashMap
    // iteration order, so compare the Vecs without caring about order
    fn assert_same_map(
        actual: HashMap<String, Vec<Instruction>>,
        expected: HashMap<String, Vec<Instruction>>,
    ) {
        let mut actual_keys: Vec<_> = actual.keys().collect();
        let mut expected_keys: Vec<_> = expected.keys().collect();
        actual_keys.sort();
        expected_keys.sort();
        assert_eq!(actual_keys, expected_keys, "different set of places");
        for (name, expected_instrs) in &expected {
            let actual_instrs = &actual[name];
            assert_eq!(
                actual_instrs.len(),
                expected_instrs.len(),
                "wrong number of instructions for {name}: {actual_instrs:?}"
            );
            for instr in expected_instrs {
                assert!(
                    actual_instrs.contains(instr),
                    "{name} is missing {instr:?}, has {actual_instrs:?}"
                );
            }
        }
    }

    #[test]
    fn fill_on_an_empty_map_gives_an_empty_map() {
        assert_same_map(fill_inferences(HashMap::new()), HashMap::new());
    }

    #[test]
    fn fill_leaves_is_at_alone() {
        let input = HashMap::from([("A".to_owned(), vec![Instruction::IsAt(1, 2)])]);
        assert_same_map(fill_inferences(input.clone()), input);
    }

    #[test]
    fn fill_is_from_adds_the_reverse_offset_to_the_other_place() {
        // B = A + (3,-4), so A = B + (-3,+4)
        assert_same_map(
            fill_inferences(parse("B is +3,-4 from A")),
            HashMap::from([
                (
                    "B".to_owned(),
                    vec![Instruction::IsFrom(3, -4, "A".to_owned())],
                ),
                (
                    "A".to_owned(),
                    vec![Instruction::IsFrom(-3, 4, "B".to_owned())],
                ),
            ]),
        );
    }

    #[test]
    fn fill_is_from_with_zero_offset() {
        assert_same_map(
            fill_inferences(parse("B is +0,-0 from A")),
            HashMap::from([
                (
                    "B".to_owned(),
                    vec![Instruction::IsFrom(0, 0, "A".to_owned())],
                ),
                (
                    "A".to_owned(),
                    vec![Instruction::IsFrom(0, 0, "B".to_owned())],
                ),
            ]),
        );
    }

    #[test]
    fn fill_is_between_adds_in_line_with_to_both_ends() {
        // M is between A and B: A is in line with (M, B), B is in line with (M, A)
        assert_same_map(
            fill_inferences(parse("M is between A and B")),
            HashMap::from([
                (
                    "M".to_owned(),
                    vec![Instruction::IsBetween("A".to_owned(), "B".to_owned())],
                ),
                (
                    "A".to_owned(),
                    vec![Instruction::IsInLineWith("M".to_owned(), "B".to_owned())],
                ),
                (
                    "B".to_owned(),
                    vec![Instruction::IsInLineWith("M".to_owned(), "A".to_owned())],
                ),
            ]),
        );
    }

    #[test]
    fn fill_keeps_the_instructions_the_target_already_had() {
        assert_same_map(
            fill_inferences(parse("A is at 0,0\nB is +1,+1 from A")),
            HashMap::from([
                (
                    "A".to_owned(),
                    vec![
                        Instruction::IsAt(0, 0),
                        Instruction::IsFrom(-1, -1, "B".to_owned()),
                    ],
                ),
                (
                    "B".to_owned(),
                    vec![Instruction::IsFrom(1, 1, "A".to_owned())],
                ),
            ]),
        );
    }

    #[test]
    fn fill_creates_places_that_were_only_mentioned() {
        // X and Y have no line of their own, but they are named by the between
        let filled = fill_inferences(parse("M is at 5,5\nS is between X and Y"));
        assert!(filled.contains_key("X"));
        assert!(filled.contains_key("Y"));
        assert_eq!(filled.len(), 4);
    }

    #[test]
    fn fill_mirrors_from_several_places_accumulate_on_one_place() {
        // A is the origin of both B and C
        assert_same_map(
            fill_inferences(parse("B is +1,+0 from A\nC is +0,+1 from A")),
            HashMap::from([
                (
                    "A".to_owned(),
                    vec![
                        Instruction::IsFrom(-1, 0, "B".to_owned()),
                        Instruction::IsFrom(0, -1, "C".to_owned()),
                    ],
                ),
                (
                    "B".to_owned(),
                    vec![Instruction::IsFrom(1, 0, "A".to_owned())],
                ),
                (
                    "C".to_owned(),
                    vec![Instruction::IsFrom(0, 1, "A".to_owned())],
                ),
            ]),
        );
    }

    #[test]
    fn fill_mirrors_every_instruction_of_a_place_with_several() {
        // M has two lines: a position and a between
        assert_same_map(
            fill_inferences(parse("M is at 5,5\nM is between A and B")),
            HashMap::from([
                (
                    "M".to_owned(),
                    vec![
                        Instruction::IsAt(5, 5),
                        Instruction::IsBetween("A".to_owned(), "B".to_owned()),
                    ],
                ),
                (
                    "A".to_owned(),
                    vec![Instruction::IsInLineWith("M".to_owned(), "B".to_owned())],
                ),
                (
                    "B".to_owned(),
                    vec![Instruction::IsInLineWith("M".to_owned(), "A".to_owned())],
                ),
            ]),
        );
    }

    #[test]
    fn fill_does_not_mirror_an_in_line_with() {
        // IsInLineWith is itself an inference, so it makes no new ones
        let input = HashMap::from([(
            "A".to_owned(),
            vec![Instruction::IsInLineWith("M".to_owned(), "B".to_owned())],
        )]);
        assert_same_map(fill_inferences(input.clone()), input);
    }

    #[test]
    fn fill_a_between_and_an_offset_in_the_same_input() {
        assert_same_map(
            fill_inferences(parse("M is between A and B\nB is +2,+2 from A")),
            HashMap::from([
                (
                    "M".to_owned(),
                    vec![Instruction::IsBetween("A".to_owned(), "B".to_owned())],
                ),
                (
                    "A".to_owned(),
                    vec![
                        Instruction::IsInLineWith("M".to_owned(), "B".to_owned()),
                        Instruction::IsFrom(-2, -2, "B".to_owned()),
                    ],
                ),
                (
                    "B".to_owned(),
                    vec![
                        Instruction::IsInLineWith("M".to_owned(), "A".to_owned()),
                        Instruction::IsFrom(2, 2, "A".to_owned()),
                    ],
                ),
            ]),
        );
    }

    //// SOLVING TESTS ////////////////////////////////////////////////////////

    #[test]
    fn shovel_is_at_a_known_place() {
        assert_eq!(solve_part1("SHOVEL is at 12,34"), (12, 34));
    }

    #[test]
    fn shovel_is_offset_from_a_known_place() {
        let input = "SHOVEL is +5,-3 from A\nA is at 100,200";
        assert_eq!(solve_part1(input), (105, 197));
    }

    #[test]
    fn offset_that_moves_towards_the_origin() {
        let input = "SHOVEL is -90,-100 from A\nA is at 100,150";
        assert_eq!(solve_part1(input), (10, 50));
    }

    #[test]
    fn signed_zero_offset() {
        let input = "SHOVEL is +0,-0 from A\nA is at 7,9";
        assert_eq!(solve_part1(input), (7, 9));
    }

    #[test]
    fn references_to_lines_defined_later() {
        // each line points at one further down the file
        let input = "SHOVEL is -1,+1 from B\nB is +10,+10 from A\nA is at 50,60";
        assert_eq!(solve_part1(input), (59, 71));
    }

    #[test]
    fn midpoint_of_two_known_places() {
        let input = "SHOVEL is between A and B\nA is at 10,20\nB is at 30,60";
        assert_eq!(solve_part1(input), (20, 40));
    }

    #[test]
    fn midpoint_of_two_offsets_from_the_same_place() {
        // A is needed twice: P = (24,20), Q = (20,28)
        let input =
            "SHOVEL is between P and Q\nP is +4,+0 from A\nQ is +0,+8 from A\nA is at 20,20";
        assert_eq!(solve_part1(input), (22, 24));
    }

    #[test]
    fn midpoint_of_a_midpoint() {
        // M is between (0,0) and (8,16), so M = (4,8)
        let input = "SHOVEL is between M and C\nM is between A and B\nA is at 0,0\nB is at 8,16\nC is at 20,40";
        assert_eq!(solve_part1(input), (12, 24));
    }

    #[test]
    fn lines_the_answer_does_not_depend_on_are_ignored() {
        let input = "JUNK is +1,+1 from A\nSHOVEL is at 5,6\nA is at 100,100\nOTHER is between A and SHOVEL";
        assert_eq!(solve_part1(input), (5, 6));
    }

    #[test]
    fn names_that_start_with_another_name() {
        let input = "SHOVELER is at 1,1\nSHOVEL is at 2,2";
        assert_eq!(solve_part1(input), (2, 2));
    }

    #[test]
    fn midpoint_ordering_of_operands_does_not_matter() {
        let a = "SHOVEL is between A and B\nA is at 10,20\nB is at 30,60";
        let b = "SHOVEL is between B and A\nA is at 10,20\nB is at 30,60";
        assert_eq!(solve_part1(a), solve_part1(b));
    }

    #[test]
    fn finder_can_be_asked_about_any_place() {
        let input = "SHOVEL is at 1,1\nA is +2,+3 from SHOVEL";
        let mut finder = Finder::new(parse(input));
        assert_eq!(finder.find(&"A".to_owned()), Some((3, 4)));
    }

    #[test]
    fn finder_asked_twice_gives_the_same_answer() {
        // the second answer comes from the cache
        let input = "SHOVEL is between A and B\nA is at 10,20\nB is +20,+40 from A";
        let mut finder = Finder::new(parse(input));
        let first = finder.find(&"SHOVEL".to_owned());
        assert_eq!(first, Some((20, 40)));
        assert_eq!(finder.find(&"SHOVEL".to_owned()), first);
        assert_eq!(finder.find(&"B".to_owned()), Some((30, 60)));
    }

    #[test]
    fn finder_unknown_place_is_none() {
        let mut finder = Finder::new(parse("A is at 1,1"));
        assert_eq!(finder.find(&"NOWHERE".to_owned()), None);
    }

    #[test]
    fn finder_place_that_points_at_an_unknown_place_is_none() {
        let input = "A is +1,+1 from NOWHERE\nB is between A and C\nC is at 5,5";
        let mut finder = Finder::new(parse(input));
        assert_eq!(finder.find(&"A".to_owned()), None);
        assert_eq!(finder.find(&"B".to_owned()), None);
        // a failed lookup must not break the places that are fine
        assert_eq!(finder.find(&"C".to_owned()), Some((5, 5)));
    }

    //// FINDER + INFERENCE TESTS /////////////////////////////////////////////

    #[test]
    fn without_inference_the_origin_of_an_offset_is_unknown() {
        // B is known and SHOVEL is only mentioned as B's origin
        let input = "B is at 10,10\nB is +3,+4 from SHOVEL";
        let mut finder = Finder::new(parse(input));
        assert_eq!(finder.find(&"SHOVEL".to_owned()), None);
    }

    #[test]
    fn inference_finds_the_origin_of_an_offset() {
        // B = SHOVEL + (3,4), so SHOVEL = (10,10) - (3,4)
        let input = "B is at 10,10\nB is +3,+4 from SHOVEL";
        let mut finder = Finder::new(fill_inferences(parse(input)));
        assert_eq!(finder.find(&"SHOVEL".to_owned()), Some((7, 6)));
    }

    #[test]
    fn inference_finds_the_origin_of_a_negative_offset() {
        let input = "B is at 10,10\nB is -3,-4 from SHOVEL";
        let mut finder = Finder::new(fill_inferences(parse(input)));
        assert_eq!(finder.find(&"SHOVEL".to_owned()), Some((13, 14)));
    }

    #[test]
    fn inference_does_not_change_what_was_already_findable() {
        let input = "SHOVEL is between A and B\nA is at 10,20\nB is +20,+40 from A";
        let mut finder = Finder::new(fill_inferences(parse(input)));
        assert_eq!(finder.find(&"SHOVEL".to_owned()), Some((20, 40)));
        assert_eq!(finder.find(&"B".to_owned()), Some((30, 60)));
    }
}
