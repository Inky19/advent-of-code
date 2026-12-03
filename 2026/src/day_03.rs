use std::fs;

use itertools::Itertools;

pub fn run() {
    let file = fs::read_to_string("../data/2026/day_03.txt").expect("Could not read input.txt");
    let lines: Vec<_> = file.lines().collect();
    pb1(&lines);
    pb2(&lines);
}

fn get_trees(lines: &[&str]) -> Vec<Vec<bool>> {
    let mut trees: Vec<Vec<bool>> = vec![vec![false; lines[0].len()]; lines.len()];
    for (y, line) in lines.iter().enumerate() {
        for (x, character) in line.char_indices() {
            if character == '#' {
                trees[y][x] = true;
            }
        }
    }
    return trees;
}

fn pb1(lines: &[&str]) {
    let trees = get_trees(lines);
    let mut count = 0;
    trees.iter().enumerate().for_each(|(y, row)| {
        row.iter()
            .enumerate()
            .filter(|(_, present)| **present)
            .map(|(index, _)| index)
            .combinations(2)
            .for_each(|pair| {
                let size = pair[0] - pair[1];
                let bottom = y + size;
                if bottom < trees.len() && trees[bottom][pair[0]] && trees[bottom][pair[1]] {
                    count += 1;
                }
            })
    });
    println!("\n====== Problem 1 ======");
    println!("Number of squares: {}", count);
}

fn pb2(lines: &[&str]) {
    let trees = get_trees(lines);
    let mut count = 0;
    let (width, height) = (trees[0].len(), trees.len());
    // (x0, y0) is the "top left" corner and (x1, y1) is the "top right" corner.
    trees.iter().enumerate().for_each(|(y0, row0)| {
        row0.iter()
            .enumerate()
            .filter(|(_, present)| **present)
            .for_each(|(x0, _)| {
                trees
                    .iter()
                    .enumerate()
                    .filter(|(y1, _)| y1 >= &y0)
                    .for_each(|(y1, row1)| {
                        row1.iter()
                            .enumerate()
                            .filter(|(x1, present)| **present && x1 > &x0)
                            .for_each(|(x1, _)| {
                                let (dx, dy) = (x1 - x0, y1 - y0);
                                if dy > x0 || dy > x1 {
                                    return;
                                }
                                let (x2, y2) = (x0 - dy, y0 + dx);
                                let (x3, y3) = (x1 - dy, y1 + dx);
                                if x2 >= width || x3 >= width || y2 >= height || y3 >= height {
                                    return;
                                }
                                if trees[y2][x2] && trees[y3][x3] {
                                    count += 1;
                                }
                            });
                    });
            })
    });
    println!("\n====== Problem 2 ======");
    println!("Number of squares: {}", count);
}
