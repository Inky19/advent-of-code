use std::{collections::HashMap, fs};

pub fn run() {
    let file = fs::read_to_string("../data/2026/day_01.txt").expect("Could not read input.txt");
    let lines: Vec<_> = file.lines().collect();
    pb1and2(&lines);
}

fn pb1and2(lines: &[&str]) {
    let mut counts: HashMap<i32, i32> = HashMap::new();
    for line in lines {
        let id = line.parse::<i32>().unwrap();
        if !counts.contains_key(&id) {
            counts.insert(id, 0);
        }
        counts.insert(id, counts.get(&id).unwrap() + 1);
    }
    let mut sorted_counts: Vec<(&i32, &i32)> = counts.iter().collect();
    sorted_counts.sort_by(|c1, c2| c2.1.cmp(c1.1));

    println!("\n====== Problem 1 ======");
    println!(
        "Top 3 most common IDs: {} {} {}",
        sorted_counts[0].0, sorted_counts[1].0, sorted_counts[2].0
    );
    let product_max = sorted_counts[0].0 * sorted_counts[1].0 * sorted_counts[2].0;
    println!("Product: {}", product_max);
    println!("\n====== Problem 2 ======");
    let size = sorted_counts.len();
    println!(
        "Top 3 least common IDs: {} {} {}",
        sorted_counts[size - 1].0,
        sorted_counts[size - 2].0,
        sorted_counts[size - 3].0
    );
    let product_min =
        sorted_counts[size - 1].0 * sorted_counts[size - 2].0 * sorted_counts[size - 3].0;
    println!("Product: {}", product_min)
}
