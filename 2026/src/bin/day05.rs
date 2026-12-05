use std::collections::HashSet;
use std::str::FromStr;

const INPUT: &str = include_str!("../../inputs/day05.txt");
const STEPS: u8 = 3;

#[derive(Debug)]
enum Button {
    Append(u32, u32),
    Multiply(u32),
    Divide(u32),
    Replace(String, String),
    Oct,
    Bksp,
}

impl Button {
    fn press(&self, input: u32) -> u32 {
        match self {
            Button::Append(number, pow_10) => input * pow_10 + number,
            Button::Multiply(number) => input * number,
            Button::Divide(number) => input / number,
            Button::Replace(to_replace, replace_with) => input
                .to_string()
                .replace(to_replace, replace_with)
                .parse()
                .unwrap(),
            Button::Oct => format!("{:o}", input).to_string().parse().unwrap(),
            Button::Bksp => input / 10,
        }
    }
}

#[derive(Debug)]
struct ParseButtonError;

impl FromStr for Button {
    type Err = ParseButtonError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let content = &s[1..s.len() - 1];
        let button = match content {
            "oct" => Button::Oct,
            "bksp" => Button::Bksp,
            _ if content.starts_with('*') => Button::Multiply(content[1..].parse().unwrap()),
            _ if content.starts_with('/') => Button::Divide(content[1..].parse().unwrap()),
            _ if let Some((left, right)) = content.split_once("->") => {
                Button::Replace(left.parse().unwrap(), right.parse().unwrap())
            }
            _ => {
                let to_append: u32 = content.parse().unwrap();
                let pow_10 = 10_u32.pow(to_append.checked_ilog10().unwrap_or(0) + 1);
                Button::Append(to_append, pow_10)
            }
        };
        Ok(button)
    }
}

fn main() {
    let buttons: Vec<Button> = INPUT
        .split_whitespace()
        .map(|button| Button::from_str(button).unwrap())
        .collect();

    let mut set: HashSet<u32> = HashSet::from([0]);
    let mut checked: HashSet<u32> = HashSet::new();

    for _ in 0..STEPS {
        do_loop(&buttons, &mut set, &mut checked, false);
    }

    let sum_p1: u32 = set.iter().sum::<u32>() + checked.iter().sum::<u32>();

    println!("Part 1\n-------\nSum of reachable numbers:\n{sum_p1}\n\n");

    set.retain(|number| *number < 10000);
    checked.retain(|number| *number < 10000);

    while !set.is_empty() {
        do_loop(&buttons, &mut set, &mut checked, true);
    }

    let sum_p2: u32 = checked.iter().sum();

    println!("Part 2\n-------\nSum of reachable numbers:\n{sum_p2}\n\n");
}

fn do_loop(buttons: &Vec<Button>, set: &mut HashSet<u32>, checked: &mut HashSet<u32>, part2: bool) {
    let mut to_add = Vec::new();
    let mut to_remove = Vec::new();
    for number in set.iter() {
        for button in buttons {
            let button_output = button.press(*number);
            if part2 && button_output > 9999 {
                continue;
            }
            if checked.contains(&button_output) {
                continue;
            }
            to_add.push(button_output);
        }

        checked.insert(*number);
        to_remove.push(*number);
    }

    set.extend(to_add);
    for number in to_remove {
        set.remove(&number);
    }
}
