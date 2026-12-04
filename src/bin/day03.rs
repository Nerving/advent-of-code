const INPUT: &str = include_str!("../../inputs/day03.txt");

// assumes rectangular input

fn main() {
    // part1_simple();
    filter(filter_input(INPUT));
    // part2_filter();
}

fn filter_input(input: &str) -> Vec<Vec<isize>> {
    input
        .lines()
        .map(|line| {
            line.chars()
                .enumerate()
                .filter(|(_, char)| *char == '#')
                .map(|(index, _)| index as isize)
                .collect()
        })
        .collect()
}

fn filter(parsed_input: Vec<Vec<isize>>) -> (isize, isize) {
    let height = parsed_input.len();

    #[cfg(not(test))]
    let width = INPUT.find('\n').unwrap();

    #[cfg(test)]
    let width = parsed_input.len();

    assert!(height == width);
    let mut squares = 0;

    for top_row in 0..height - 1 {
        if parsed_input[top_row].is_empty() {
            continue;
        }
        for top_left in 0..parsed_input[top_row].len() - 1 {
            for top_right in top_left + 1..parsed_input[top_row].len() {
                let left_index = parsed_input[top_row][top_left];
                let right_index = parsed_input[top_row][top_right];
                let distance = right_index - left_index;
                if top_row + distance as usize >= height {
                    continue;
                }
                squares += (parsed_input[top_row + distance as usize].contains(&left_index)
                    && parsed_input[top_row + distance as usize].contains(&right_index))
                    as isize;
            }
        }
    }

    println!("Part 1\n-------\nNumber of squares:\n{squares}\n\n");

    // part 2

    let mut squares2 = 0;

    for top_corner_row in 0..height - 1 {
        for top_corner in &parsed_input[top_corner_row] {
            for snd_corner_row in top_corner_row + 1..height {
                for snd_corner in &parsed_input[snd_corner_row] {
                    if snd_corner == top_corner {
                        continue;
                    }
                    let (offset_ver, offset_hor) = get_offsets(
                        (top_corner_row as isize, *top_corner),
                        (snd_corner_row as isize, *snd_corner),
                    );
                    // + offset_hor - offset_ver
                    let top_corner_row_offset = top_corner_row as isize + offset_hor;
                    let snd_corner_row_offset = snd_corner_row as isize + offset_hor;

                    if (top_corner_row_offset < 0) || (top_corner_row_offset >= height as isize) {
                        continue;
                    }
                    if (snd_corner_row_offset < 0) || (snd_corner_row_offset >= height as isize) {
                        continue;
                    }
                    if !parsed_input[top_corner_row_offset as usize]
                        .contains(&(top_corner - offset_ver))
                    {
                        continue;
                    }
                    if !parsed_input[snd_corner_row_offset as usize]
                        .contains(&(snd_corner - offset_ver))
                    {
                        continue;
                    }
                    squares2 += 1;
                }
            }
        }
    }

    let squares_total = squares + (squares2 / 2);
    println!("Part 2\n-------\nNumber of squares:\n{squares_total}\n\n");

    return (squares, squares_total);
}

fn get_offsets(top_corner: (isize, isize), snd_corner: (isize, isize)) -> (isize, isize) {
    (snd_corner.0 - top_corner.0, snd_corner.1 - top_corner.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_full() {
        let grid: Vec<Vec<isize>> = vec![vec![0, 1, 2, 3, 4, 5, 6]; 7];
        let (part1, part2) = filter(grid);
        println!("part1: {}\npart2: {}", part1, part2);
        assert!(part1 == 91);
        assert!(part2 == 196);
    }

    #[test]
    fn test_basic1() {
        let grid = vec![vec![0, 4]; 5];
        let (part1, part2) = filter(grid);
        println!("part1: {}\npart2: {}", part1, part2);
        assert!(part1 == 1);
        assert!(part2 == 1);
    }

    #[test]
    fn test_basic2() {
        let grid = vec![vec![1], vec![4], vec![], vec![0], vec![3]];
        let (part1, part2) = filter(grid);
        println!("part1: {}\npart2: {}", part1, part2);
        assert!(part1 == 0);
        assert!(part2 == 1);
    }

    #[test]
    fn test_basic3() {
        let grid = vec![vec![2], vec![], vec![0, 4], vec![0], vec![2]];
        let (part1, part2) = filter(grid);
        println!("part1: {}\npart2: {}", part1, part2);
        assert!(part1 == 0);
        assert!(part2 == 1);
    }

    #[test]
    fn test_basic4() {
        let grid = vec![vec![4], vec![], vec![0], vec![], vec![6], vec![], vec![2]];
        let (part1, part2) = filter(grid);
        println!("part1: {}\npart2: {}", part1, part2);
        assert!(part1 == 0);
        assert!(part2 == 1);
    }

    #[test]
    fn test_advanced1() {
        let grid = vec![
            vec![0, 3, 6],
            vec![],
            vec![],
            vec![0, 3, 6],
            vec![],
            vec![],
            vec![0, 3, 6],
        ];
        let (part1, part2) = filter(grid);
        println!("part1: {}\npart2: {}", part1, part2);
        assert!(part1 == 5);
        assert!(part2 == 6);
    }

    #[test]
    fn test_advanced2() {
        let grid = vec![
            vec![2],
            vec![4],
            vec![1, 6],
            vec![3],
            vec![0, 5],
            vec![2],
            vec![4],
        ];
        let (part1, part2) = filter(grid);
        println!("part1: {}\npart2: {}", part1, part2);
        assert!(part1 == 0);
        assert!(part2 == 6);
    }

    #[test]
    fn test_advanced3() {
        let grid = vec![
            vec![0, 2, 3, 4],
            vec![1, 2, 4],
            vec![0, 1, 3, 4],
            vec![1, 3],
            vec![1, 2, 4],
        ];
        let (part1, part2) = filter(grid);
        println!("part1: {}\npart2: {}", part1, part2);
        assert!(part1 == 1);
        assert!(part2 == 5);
    }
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
