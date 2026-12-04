use std::cmp::max;
use std::collections::HashSet;

const INPUT: &str = include_str!("../../inputs/day04.txt");

// assumes rectangular input

fn main() {
    let input: Vec<&str> = INPUT.lines().collect();

    let mut min_instructions = 0;

    for line in input {
        min_instructions += get_min_line_instructions(line);
    }

    println!("Part 1\n-------\nMinimum instructions required:\n{min_instructions}\n\n");
}

fn get_min_line_instructions(line: &str) -> usize {
    let mut unique_chars: HashSet<char> = HashSet::from_iter(line.chars());
    unique_chars.remove(&'?');
    let min_length = max(1, unique_chars.len());

    let mut valid_indices;
    for instruction_length in min_length..line.len() + 1 {
        //println!("instr length: {instruction_length}");
        valid_indices = 0;
        for instruction_index in 0..instruction_length {
            //println!("instr index: {instruction_index}");
            let character: char = line
                .chars()
                .skip(instruction_index)
                .step_by(instruction_length)
                .fold('?', |char, next| {
                    //println!("current: {char}; next: {next}");
                    match char {
                        '?' => next,
                        '!' => '!',
                        _ => {
                            if next == char || next == '?' {
                                char
                            } else {
                                '!'
                            }
                        }
                    }
                });
            //println!("{character}");
            if character == '!' {
                break;
            }
            valid_indices += 1;
        }
        if instruction_length == valid_indices {
            return instruction_length;
        }
    }
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rgbrgbrgbr() {
        assert_eq!(get_min_line_instructions("rgbrgbrgbr"), 3);
    }

    #[test]
    fn xrv() {
        assert_eq!(get_min_line_instructions("?rv"), 2);
    }

    #[test]
    fn third() {
        assert_eq!(get_min_line_instructions("o??v???y"), 5);
    }

    #[test]
    fn fourth() {
        assert_eq!(get_min_line_instructions("??bg?v??"), 4);
    }

    #[test]
    fn fifth() {
        assert_eq!(get_min_line_instructions("??b?????"), 1);
    }

    #[test]
    fn sixth() {
        assert_eq!(get_min_line_instructions("???"), 1);
    }
}
