use std::{collections::HashMap, fs, sync::LazyLock};

pub fn run() {
    let file = fs::read_to_string("../data/2026/day_02.txt").expect("Could not read input.txt");

    let line = file.lines().next().unwrap();
    pb1(line);
    pb2(line);
}

const PATTERN: &str = "roygbv";
const COLOR_INDICES: LazyLock<HashMap<char, i32>> = LazyLock::new(|| {
    let mut indices: HashMap<char, i32> = HashMap::new();
    PATTERN.char_indices().for_each(|c| {
        indices.insert(c.1, c.0 as i32);
    });
    return indices;
});

fn pb1(line: &str) {
    let mut current_index = 0;
    let mut distance = 0;
    for character in line.chars() {
        let next_index = *COLOR_INDICES.get(&character).unwrap();
        if next_index <= current_index {
            distance += COLOR_INDICES.len();
        }
        current_index = next_index;
    }
    distance += current_index as usize;
    println!("\n====== Problem 1 ======");
    println!("Distance: {}", distance);
}

fn pb2(line: &str) {
    let mut index_counts: HashMap<i32, i32> = HashMap::new();
    for character in line.chars() {
        let offset = *COLOR_INDICES.get(&character).unwrap();
        if !index_counts.contains_key(&offset) {
            index_counts.insert(offset, 0);
        }
        index_counts.insert(offset, index_counts.get(&offset).unwrap() + 1);
    }

    let last_index = get_last_index(&index_counts);
    let distance = ((line.len() - 1) * COLOR_INDICES.len()) as i32
        + if last_index == 0 {
            COLOR_INDICES.len() as i32 // Case of only 'r' waypoints.
        } else {
            last_index
        };
    println!("\n====== Problem 2 ======");
    println!("Distance: {}", distance);
}

fn get_last_index(index_counts: &HashMap<i32, i32>) -> i32 {
    for i in 1..COLOR_INDICES.len() {
        if index_counts.contains_key(&(i as i32)) {
            return i as i32;
        }
    }
    return 0;
}
