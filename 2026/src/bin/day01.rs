use std::{collections::HashMap, fmt::Display};

const INPUT: &str = include_str!("../../inputs/day01.txt");

enum FrequencyType {
    Least,
    Most,
}

impl Display for FrequencyType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                FrequencyType::Most => "Part 1:\nMost frequent IDs",
                FrequencyType::Least => "Part 2:\nLeast frequent IDs",
            }
        )
    }
}

fn main() {
    let input: Vec<u64> = INPUT.lines().map(|line| line.parse().unwrap()).collect();

    let frequencies = create_hashmap(input);

    // assumption:
    // If multiple numbers have the same count,
    // the order of their appearance does not matter.
    // (If e.g. 4 numbers had the same highest count,
    // some rule to decide which one is left out would
    // have to be chosen, which is not stated.)

    hashmap_sort(&frequencies);
}

fn create_hashmap(input: Vec<u64>) -> HashMap<u64, u64> {
    let mut hashmap: HashMap<u64, u64> = HashMap::new();
    for entry in input {
        *hashmap.entry(entry).or_insert(0) += 1;
    }

    hashmap
}

fn hashmap_sort(frequencies: &HashMap<u64, u64>) {
    let mut sorted: Vec<(u64, u64)> = frequencies
        .iter()
        .map(|(&id, &count)| (id, count))
        .collect();
    sorted.sort_by_key(|(_, count)| *count);
    let length = sorted.len();

    write_results(&sorted[length - 3..length], FrequencyType::Most);
    write_results(&sorted[0..3], FrequencyType::Least);
}

fn write_results(top3: &[(u64, u64)], frequency_type: FrequencyType) {
    let product = top3[0].0 * top3[1].0 * top3[2].0;
    println!(
        "{}\n-------------------\n{}: {} times\n{}: {} times\n{}: {} times\n\nProduct: {}\n\n",
        frequency_type, top3[0].0, top3[0].1, top3[1].0, top3[1].1, top3[2].0, top3[2].1, product
    );
}
