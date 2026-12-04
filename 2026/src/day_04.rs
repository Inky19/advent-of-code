use std::fs;

pub fn run() {
    let file = fs::read_to_string("../data/2026/day_04.txt").expect("Could not read input.txt");
    let lines: Vec<_> = file.lines().collect();
    pb1(&lines);
    pb2(&lines);
}

fn check_conflict(chunks: Vec<&[u8]>, chunk_size: usize) -> bool {
    for i in 0..chunk_size {
        let mut color = b'?';
        for chunk in &chunks {
            if i >= chunk.len() || chunk[i] == b'?' || chunk[i] == color {
                continue;
            } else if color == b'?' {
                color = chunk[i];
            } else {
                return false;
            }
        }
    }
    return true;
}

fn pb1(lines: &[&str]) {
    let mut sum = 0;
    for line in lines {
        for chunk_size in 1..line.len() + 1 {
            let chunks: Vec<&[u8]> = line.as_bytes().chunks(chunk_size).collect();
            if check_conflict(chunks, chunk_size) {
                sum += chunk_size;
                break;
            }
        }
    }
    println!("\n====== Problem 1 ======");
    println!("Number of instructions: {}", sum);
}

fn pb2(lines: &[&str]) {
    let mut sum = 0;
    let barcode = lines.join("");
    for chunk_size in 1..barcode.len() + 1 {
        let chunks: Vec<&[u8]> = barcode.as_bytes().chunks(chunk_size).collect();
        if check_conflict(chunks, chunk_size) {
            sum += chunk_size;
            break;
        }
    }
    println!("\n====== Problem 2 ======");
    println!("Number of instructions: {}", sum);
}
