use std::{
    collections::{HashMap, HashSet},
    fs,
};

use glam::{IVec2, Mat2, ivec2};

use regex::Regex;

pub fn run() {
    let file = fs::read_to_string("../data/2026/day_06.txt").expect("Could not read input.txt");
    let lines: Vec<_> = file.lines().collect();
    pb1and2(&lines);
}

fn build_side(
    starting_corner: i32,
    first_node: i32,
    corners: &HashSet<i32>,
    lights: &HashMap<i32, HashSet<i32>>,
) -> Vec<i32> {
    let mut side: Vec<i32> = Vec::from([starting_corner, first_node]);
    let mut current_node = &first_node;
    loop {
        current_node = lights
            .get(current_node)
            .unwrap()
            .iter()
            .find(|light| {
                *light != &starting_corner
                    && lights.get(light).unwrap().len() <= 3
                    && !side.contains(*light)
            })
            .unwrap();
        side.push(*current_node);
        if corners.contains(&current_node) {
            return side;
        }
    }
}

fn check_for_special_light(light: i32, pos: (i32, i32), special_lights: &mut [IVec2]) {
    if light < 4 && light > 0 {
        special_lights[light as usize - 1] = ivec2(pos.0, pos.1);
    } else if light == 2026 {
        special_lights[3] = ivec2(pos.0, pos.1);
    }
}

fn pb1and2(lines: &[&str]) {
    let reg_number = Regex::new("[0-9]+").unwrap();
    let mut lights: HashMap<i32, HashSet<i32>> = HashMap::new();
    for line in lines {
        let mut iter = reg_number.find_iter(*line);
        let id = iter.next().unwrap().as_str().parse::<i32>().unwrap();
        let connections: HashSet<i32> = iter.map(|m| m.as_str().parse::<i32>().unwrap()).collect();
        connections.iter().for_each(|light| {
            if lights.contains_key(light) {
                lights.get_mut(light).unwrap().insert(id);
            } else {
                lights.insert(*light, HashSet::from([id]));
            }
        });
        if lights.contains_key(&id) {
            let existing_connections = lights.get_mut(&id).unwrap();
            connections.iter().for_each(|light| {
                existing_connections.insert(*light);
            });
        } else {
            lights.insert(id, connections);
        }
    }
    let corners: HashSet<i32> = lights
        .iter()
        .filter(|(_, connections)| connections.len() == 2)
        .map(|corner| *corner.0)
        .collect();
    let starting_corner = corners.iter().next().unwrap();
    let starting_corner_connections: Vec<&i32> =
        lights.get(starting_corner).unwrap().iter().collect();
    let side: Vec<i32> = build_side(
        *starting_corner,
        *starting_corner_connections[0],
        &corners,
        &lights,
    );

    let middle_index = side.len() / 2;
    let mut current_middle_light = side[middle_index];
    let mut middle_line: Vec<i32> = Vec::from([current_middle_light]);
    let starting_old_neighbours: HashSet<i32> =
        HashSet::from([side[middle_index - 1], side[middle_index + 1]]);
    let mut old_neighbours: &HashSet<i32> = &starting_old_neighbours;
    // Build a line of middle lights up until the center of the grid.
    // The next middle light is found by checking that it was not reachable from the previous neighbours.
    while middle_line.len() <= middle_index {
        let neighbours: &HashSet<i32> = lights.get(&current_middle_light).unwrap();
        current_middle_light = *neighbours
            .iter()
            .find(|light| {
                lights.get(light).unwrap().iter().all(|l| {
                    old_neighbours
                        .iter()
                        .filter(|n| n != &&current_middle_light)
                        .all(|n| *n != *l)
                        && !old_neighbours.contains(*light)
                })
            })
            .unwrap();
        middle_line.push(current_middle_light);
        old_neighbours = neighbours;
    }
    println!("\n====== Problem 1 ======");
    println!("Middle light: {}", middle_line[middle_line.len() - 1]);

    // Building a grid as a temporary coordinate system.
    let mut grid: Vec<Vec<i32>> = Vec::new();
    let size = side.len();
    let mut already_visited: HashSet<i32> = HashSet::new();
    side.iter().for_each(|n| {
        already_visited.insert(*n);
    });

    // Lights to keep track of.
    // Indexes 0 to 2 are for light 1 to 3. Index 3 is for light 2026.
    let mut special_lights = [ivec2(0, 0); 4];

    side.iter().enumerate().for_each(|l| {
        check_for_special_light(*l.1, (l.0 as i32, grid.len() as i32), &mut special_lights)
    });
    grid.push(side);
    while grid.len() < size {
        let mut new_line: Vec<i32> = Vec::new();
        for i in 0..size {
            let prev_light = &grid.last().unwrap()[i];
            let new_light = lights
                .get(&prev_light)
                .unwrap()
                .iter()
                .find(|l| !already_visited.contains(l))
                .unwrap();
            already_visited.insert(*new_light);
            new_line.push(*new_light);
            check_for_special_light(
                *new_light,
                (i as i32, grid.len() as i32),
                &mut special_lights,
            );
        }
        grid.push(new_line);
    }

    // Affine tranformation from the grid to the reference coordinate system.
    let reference_coordinates = [ivec2(47, 30), ivec2(29, 59), ivec2(56, 35)];
    let d1 = special_lights[1] - special_lights[0];
    let d2 = special_lights[2] - special_lights[0];
    let e1 = reference_coordinates[1] - reference_coordinates[0];
    let e2 = reference_coordinates[2] - reference_coordinates[0];

    let d = Mat2::from_cols(d1.as_vec2(), d2.as_vec2());
    let e = Mat2::from_cols(e1.as_vec2(), e2.as_vec2());
    let m = e * d.inverse();
    let t = (reference_coordinates[0].as_vec2() - m * special_lights[0].as_vec2()).as_ivec2();

    let target_point = (m * special_lights[3].as_vec2()).as_ivec2() + t;
    println!("\n====== Problem 2 ======");
    println!("Light coordinates: {},{}", target_point.x, target_point.y);
}
