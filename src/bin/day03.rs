const INPUT: &str = include_str!("../../inputs/day03.txt");

fn main() {
    // part1_simple();
    part1_filter();
}

fn part1_filter() {
    let parsed_input: Vec<Vec<usize>> = INPUT
        .lines()
        .map(|line| {
            line.chars()
                .enumerate()
                .filter(|(_, char)| *char == '#')
                .map(|(index, _)| index)
                .collect()
        })
        .collect();

    let mut squares = 0;

    for top_row in 0..parsed_input.len() - 1 {
        for top_left in 0..parsed_input[top_row].len() - 1 {
            for top_right in top_left + 1..parsed_input[top_row].len() {
                let left_index = parsed_input[top_row][top_left];
                let right_index = parsed_input[top_row][top_right];
                let distance = right_index - left_index;
                if top_row + distance >= parsed_input.len() {
                    continue;
                }
                squares += (parsed_input[top_row + distance].contains(&left_index)
                    && parsed_input[top_row + distance].contains(&right_index))
                    as usize;
            }
        }
    }

    println!("Part 1\n-------\nNumber of squares:\n{squares}");
}

// fn part1_simple() {
//     let parsed_input: Vec<bool> = INPUT
//         .chars()
//         .filter(|char| *char != '\n')
//         .map(|char| match char {
//             '#' => true,
//             '.' => false,
//             _ => panic!(),
//         })
//         .collect();

//     let height = INPUT.len() - parsed_input.len();
//     let width = INPUT.find('\n').unwrap();

//     assert_eq!(parsed_input.len(), height * width);

//     let mut squares = 0;

//     for top_row in 0..height - 1 {
//         for top_left in 0..width - 1 {
//             for top_right in top_left + 1..width {
//                 let distance = top_right - top_left;
//                 if top_row + distance >= height {
//                     continue;
//                 }

//                 squares += (parsed_input[top_row * height + top_left]
//                     && parsed_input[top_row * height + top_right]
//                     && parsed_input[(top_row + distance) * height + top_left]
//                     && parsed_input[(top_row + distance) * height + top_right])
//                     as usize
//             }
//         }
//     }

//     println!("Part 1\n-------\nNumber of squares:\n{squares}");
// }
// let grid = vec![0; height*width];

// let parsed_input: Vec<Vec<usize>> = INPUT
//     .lines()
//     .map(|line| {
//         line.chars()
//             .enumerate()
//             .filter(|(index, char)| *char == '#')
//             .map(|(index, char)| index)
//             .collect()
//     })
//     .collect();
