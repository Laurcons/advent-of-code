use std::{
    collections::{HashSet, VecDeque},
    env,
    fmt::Debug,
    fs::File,
    io::{BufRead, BufReader},
};

use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{char, digit1},
    combinator::{all_consuming, cut},
    multi::separated_list1,
    sequence::{preceded, separated_pair, terminated},
};

// NAVIGATING THIS SOLUTION: A MAP
// Section 1: Button definitions: parsing code, and operation code
// Section 2: Recursive solution (part 1)
// Section 3: Iterative solution (part 2)
// Section 4: Main parsing code
// Section 5: Main function
// Section 6: Tests

//// SECTION 1 /// BUTTON DEFINITIONS ////////////////////////////////////////

pub trait Button: Debug {
    fn try_parse(input: &str) -> IResult<&str, Box<dyn Button>>
    where
        Self: Sized;
    fn operate(&self, mw_value: u32) -> u32;
}

#[derive(Debug)]
struct AddButton {
    value: u32,
}
impl Button for AddButton {
    fn try_parse(i: &str) -> IResult<&str, Box<dyn Button>> {
        let (i, digits) = digit1.parse(i)?;
        Ok((
            i,
            Box::new(AddButton {
                value: u32::from_str_radix(digits, 10).unwrap(),
            }),
        ))
    }

    fn operate(&self, mw_value: u32) -> u32 {
        mw_value * 10 + self.value
    }
}

#[derive(Debug)]
struct MulButton {
    value: u32,
}
impl Button for MulButton {
    fn try_parse(i: &str) -> IResult<&str, Box<dyn Button>> {
        let (i, (_, digits)) = ((tag("*"), digit1)).parse(i)?;
        Ok((
            i,
            Box::new(MulButton {
                value: u32::from_str_radix(digits, 10).unwrap(),
            }),
        ))
    }

    fn operate(&self, mw_value: u32) -> u32 {
        mw_value * self.value
    }
}

#[derive(Debug)]
struct DivButton {
    value: u32,
}
impl Button for DivButton {
    fn try_parse(i: &str) -> IResult<&str, Box<dyn Button>> {
        let (i, (_, digits)) = ((tag("/"), digit1)).parse(i)?;
        Ok((
            i,
            Box::new(DivButton {
                value: u32::from_str_radix(digits, 10).unwrap(),
            }),
        ))
    }

    fn operate(&self, mw_value: u32) -> u32 {
        mw_value / self.value
    }
}

#[derive(Debug)]
struct ReplaceButton {
    from: u32,
    to: u32,
}
impl Button for ReplaceButton {
    fn try_parse(i: &str) -> IResult<&str, Box<dyn Button>> {
        let (i, (digits_from, digits_to)) = separated_pair(digit1, tag("->"), digit1).parse(i)?;
        Ok((
            i,
            Box::new(ReplaceButton {
                from: u32::from_str_radix(digits_from, 10).unwrap(),
                to: u32::from_str_radix(digits_to, 10).unwrap(),
            }),
        ))
    }

    fn operate(&self, mut mw_value: u32) -> u32 {
        if mw_value == 0 && mw_value == self.from {
            return self.to;
        }
        let mut out = 0;
        let mut pow = 1;
        while mw_value > 0 {
            let mut last = mw_value % 10;
            // switch if needed
            if last == self.from {
                last = self.to;
            }
            // add back to number
            out = last * pow + out;
            pow *= 10;
            mw_value /= 10;
        }
        out
    }
}

#[derive(Debug)]
struct OctButton {}
impl Button for OctButton {
    fn try_parse(i: &str) -> IResult<&str, Box<dyn Button>> {
        let (i, _) = tag("oct").parse(i)?;
        Ok((i, Box::new(OctButton {})))
    }

    fn operate(&self, mw_value: u32) -> u32 {
        let oct = format!("{mw_value:o}");
        oct.parse().unwrap()
    }
}

#[derive(Debug)]
struct BkspButton {}
impl Button for BkspButton {
    fn try_parse(i: &str) -> IResult<&str, Box<dyn Button>> {
        let (i, _) = tag("bksp").parse(i)?;
        Ok((i, Box::new(BkspButton {})))
    }

    fn operate(&self, mw_value: u32) -> u32 {
        mw_value / 10
    }
}

//// SECTION 2 /// RECURSIVE SOLUTION (part 1) /////////////////////////////////

fn solve1_rec(buttons: &[Box<dyn Button>], mw_value: u32, depth_rem: usize) -> Vec<u32> {
    if depth_rem == 0 {
        return vec![];
    }
    let mut values = vec![];
    for button in buttons {
        let val = button.operate(mw_value);
        values.push(val);
        // recurse down
        values.append(&mut solve1_rec(buttons, val, depth_rem - 1));
    }
    values
}

fn solve_part1(input: &str) -> u64 {
    let buttons = parse_button_list(input).unwrap();
    println!("{buttons:?}");
    let buttons = buttons.1;
    let mut values = solve1_rec(&buttons, 0, 3);
    // remove duplicates
    values.sort_unstable();
    values.dedup();
    values.into_iter().map(u64::from).sum()
}

//// SECTION 3 /// ITERATIVE SOLUTION (part 2) /////////////////////////////////

fn solve_part2(input: &str) -> u64 {
    let buttons: Vec<Box<dyn Button>> = parse_button_list(input).unwrap().1;
    let mut values = vec![];
    let mut mw_values = VecDeque::new();
    let mut visited_mw = HashSet::new();
    let mut i = 0;
    mw_values.push_back(0);
    while let Some(mw_value) = mw_values.pop_front() {
        i += 1;
        if i == 100000 {
            i = 0;
        }
        for button in &buttons {
            let val = button.operate(mw_value);
            if val < 10000 && !visited_mw.contains(&val) {
                values.push(val);
                mw_values.push_back(val);
                visited_mw.insert(val);
            }
        }
    }
    // remove duplicates
    values.sort_unstable();
    values.dedup();
    values.into_iter().map(u64::from).sum()
}

//// SECTION 4 /// MAIN PARSING CODE //////////////////////////////////////

fn parse_button_list(input: &str) -> IResult<&str, Vec<Box<dyn Button>>> {
    all_consuming(separated_list1(
        char(' '),
        preceded(
            tag("["),
            cut(alt((
                terminated(AddButton::try_parse, char(']')),
                terminated(MulButton::try_parse, char(']')),
                terminated(DivButton::try_parse, char(']')),
                terminated(ReplaceButton::try_parse, char(']')),
                terminated(OctButton::try_parse, char(']')),
                terminated(BkspButton::try_parse, char(']')),
            ))),
        ),
    ))
    .parse(input)
}

//// SECTION 5 /// MAIN FUNCTION ////////////////////////////////////////

fn main() {
    println!("advent of code!");

    let args: Vec<String> = env::args().collect();
    let filename = args[1..].first().expect("usage: cargo run -- [input]");
    let file = File::open(filename).unwrap();
    let lines = BufReader::new(file).lines();

    for line in lines.map_while(Result::ok) {
        let result1 = solve_part1(&line);
        println!("result part 1: {result1}");
        let result2 = solve_part2(&line);
        println!("result part 2: {result2}");
    }
}

//// SECTION 6 /// TESTS ////////////////////////////////////////

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_button() {
        let btn = AddButton::try_parse("5").unwrap().1;
        assert_eq!(btn.operate(4), 45);
        assert_eq!(btn.operate(45), 455);
    }

    #[test]
    fn mul_button() {
        let btn = MulButton::try_parse("*5").unwrap().1;
        assert_eq!(btn.operate(4), 20);
        assert_eq!(btn.operate(20), 100);
    }

    #[test]
    fn div_button() {
        let btn = DivButton::try_parse("/5").unwrap().1;
        assert_eq!(btn.operate(5), 1);
    }

    #[test]
    fn replace_button() {
        let btn = ReplaceButton::try_parse("4->7").unwrap().1;
        assert_eq!(btn.operate(143456), 173756);
        let btn = ReplaceButton::try_parse("0->7").unwrap().1;
        assert_eq!(btn.operate(0), 7);
    }

    #[test]
    fn oct_button() {
        let btn = OctButton::try_parse("oct").unwrap().1;
        assert_eq!(btn.operate(123), 173);
        assert_eq!(btn.operate(173), 255);
    }

    #[test]
    fn bksp_button() {
        let btn = BkspButton::try_parse("bksp").unwrap().1;
        assert_eq!(btn.operate(123), 12);
        assert_eq!(btn.operate(173), 17);
    }

    // from the puzzle page
    #[test]
    fn example1() {
        assert_eq!(solve_part1("[9] [*9] [/2] [1->9] [oct] [bksp]"), 4268);
    }

    // extra small cases, one button type at a time

    #[test]
    fn append() {
        // 0, 9, 99, 999
        assert_eq!(solve_part1("[9]"), 1107);
    }

    #[test]
    fn multiply() {
        // 0, 5, 15, 45, 55, 155, 165, 555
        assert_eq!(solve_part1("[5] [*3]"), 995);
    }

    #[test]
    fn divide() {
        // 0, 1, 3, 7, 37, 38, 77, 777
        assert_eq!(solve_part1("[7] [/2]"), 940);
    }

    #[test]
    fn replace() {
        // 0, 1, 8, 10, 11, 80, 81, 88, 100, 101, 110, 111
        assert_eq!(solve_part1("[1] [0] [1->8]"), 701);
    }

    #[test]
    fn replace_zero() {
        // 0, 1, 8, 11, 81, 111, 811
        assert_eq!(solve_part1("[1] [0->8]"), 1023);
    }

    #[test]
    fn octal() {
        // 0, 9, 11, 13, 99, 119, 143, 999
        assert_eq!(solve_part1("[9] [oct]"), 1393);
    }

    #[test]
    fn backspace() {
        // 0, 4, 44, 444
        assert_eq!(solve_part1("[4] [bksp]"), 492);
    }

    // part 2, from the puzzle page
    #[test]
    fn part2_example1() {
        assert_eq!(solve_part2("[9] [*9] [/2] [1->9] [oct] [bksp]"), 35332647);
    }

    // extra small part 2 cases

    #[test]
    fn part2_append() {
        // 5 values: 0, 9, 99, 999, 9999
        assert_eq!(solve_part2("[9]"), 11106);
    }

    #[test]
    fn part2_multiply() {
        // 189 values, starting 0, 1, 2, 4, 8, 11, 16, 21
        assert_eq!(solve_part2("[1] [*2]"), 630549);
    }

    #[test]
    fn part2_octal() {
        // 184 values, starting 0, 9, 11, 13, 15, 17, 21, 25
        assert_eq!(solve_part2("[9] [oct]"), 518259);
    }

    #[test]
    fn part2_replace() {
        // 48 values, starting 0, 1, 8, 10, 11, 80, 81, 88
        assert_eq!(solve_part2("[1] [0] [1->8]"), 183204);
    }
}
