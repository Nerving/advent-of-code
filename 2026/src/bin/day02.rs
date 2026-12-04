const INPUT: &str = include_str!("../../inputs/day02.txt");
// const WAYPOINTS: &str = "roygbv";

fn parse_input(input: &str) -> Vec<i32> {
    input
        .trim()
        .chars()
        .map(|char| match char {
            'r' => 6,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!(),
        })
        .collect()
}

fn main() {
    let mut program = parse_input(INPUT);
    let mut current = 0;
    let mut distance = 0;

    for next in &program {
        distance += 6 - (current - next).rem_euclid(6);
        current = *next;
    }

    println!("Part 1\n-------\nTotal travel distance:\n{}\n\n", distance);

    program.sort();
    program.reverse();
    let mut current = 0;
    let mut distance = 0;

    for next in program {
        distance += 6 - (current - next).rem_euclid(6);
        current = next;
    }

    println!("Part 2\n-------\nTotal travel distance:\n{}", distance);
}
