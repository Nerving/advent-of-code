const INPUT: &str = include_str!("../../inputs/day02.txt");
// const WAYPOINTS: &str = "roygbv";

fn parse_input(input: &str) -> Vec<i64> {
    input
        .trim()
        .chars()
        .map(|char| match char {
            'r' => 0,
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
    let program = parse_input(INPUT);
    let mut current = 0;
    let mut distance = 0;

    for next in program {
        distance += 6 - (current - next).rem_euclid(6);
        current = next;
    }

    println!("Total travel distance:\n{}", distance);
}
