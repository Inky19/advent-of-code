use itertools::Itertools;
use std::{collections::HashSet, fs, sync::LazyLock};

use regex::Regex;

pub fn run() {
    let file = fs::read_to_string("../data/2026/day_05.txt").expect("Could not read input.txt");
    let line = file.lines().next().unwrap();
    pb1(&line);
    pb2(&line);
}

struct Button {
    apply: Box<dyn Fn(&str) -> String>,
}

const REG_NUMBER: LazyLock<Regex> = LazyLock::new(|| Regex::new("[0-9]+").unwrap());
const REG_MUL: LazyLock<Regex> = LazyLock::new(|| Regex::new("\\*[0-9]+").unwrap());
const REG_DIV: LazyLock<Regex> = LazyLock::new(|| Regex::new("\\/[0-9]+").unwrap());
const REG_SWAP: LazyLock<Regex> = LazyLock::new(|| Regex::new("[0-9]+->[0-9]+").unwrap());

impl Button {
    pub fn new(button: &str) -> Self {
        let operation = button[1..button.len() - 1].to_string();
        if operation == "bksp" {
            return Self {
                apply: Box::new(|number| {
                    if number.len() == 1 {
                        return "0".to_string();
                    } else {
                        return (&number[..number.len() - 1]).to_string();
                    }
                }),
            };
        } else if operation == "oct" {
            return Self {
                apply: Box::new(|number| {
                    let number_i32 = number.parse::<i32>().unwrap();
                    return format!("{number_i32:o}");
                }),
            };
        } else if REG_SWAP.is_match(operation.as_str()) {
            return Self {
                apply: Box::new(move |number| {
                    let binding = REG_NUMBER;
                    let mut iterator: regex::Matches<'_, '_> =
                        binding.find_iter(operation.as_str());
                    let source = iterator.next().unwrap().as_str();
                    let destination = iterator.next().unwrap().as_str();
                    return number.replace(source, destination);
                }),
            };
        } else if REG_MUL.is_match(operation.as_str()) {
            return Self {
                apply: Box::new(move |number| {
                    let number_i32 = number.parse::<i32>().unwrap();
                    let multiplier = REG_NUMBER
                        .find_iter(&operation[1..operation.len()])
                        .next()
                        .unwrap()
                        .as_str()
                        .parse::<i32>()
                        .unwrap();
                    return format!("{}", number_i32 * multiplier);
                }),
            };
        } else if REG_DIV.is_match(operation.as_str()) {
            return Self {
                apply: Box::new(move |number| {
                    let number_i32 = number.parse::<i32>().unwrap();
                    let divider = REG_NUMBER
                        .find_iter(&operation[1..operation.len()])
                        .next()
                        .unwrap()
                        .as_str()
                        .parse::<i32>()
                        .unwrap();
                    return format!("{}", number_i32 / divider);
                }),
            };
        } else if REG_NUMBER.is_match(operation.as_str()) {
            return Self {
                apply: Box::new(move |number| {
                    if number == "0" {
                        return operation.to_string();
                    }
                    return format!("{}{}", number, operation);
                }),
            };
        }
        panic!("Unknow operation {}", operation);
    }
}

fn pb1(line: &str) {
    let buttons: Vec<Button> = line
        .split_ascii_whitespace()
        .map(|button| Button::new(button))
        .collect();
    let mut values: HashSet<i32> = HashSet::new();
    for i in 1..4 {
        let product: Vec<Vec<&Button>> = (0..i)
            .map(|_| buttons.iter())
            .multi_cartesian_product()
            .collect();

        product.iter().for_each(|combination| {
            let mut value = "0".to_string();
            combination.iter().for_each(|button| {
                value = (button.apply)(value.as_str());
            });
            values.insert(value.parse::<i32>().unwrap());
        });
    }
    let sum: i32 = values.iter().sum();
    println!("\n====== Problem 1 ======");
    println!("Sum of possible values: {}", sum);
}

fn pb2(line: &str) {
    let mut unexplored_values: HashSet<String> = HashSet::from(["0".to_string()]);
    let mut values: HashSet<i32> = HashSet::new();
    let buttons: Vec<Button> = line
        .split_ascii_whitespace()
        .map(|button| Button::new(button))
        .collect();

    while !unexplored_values.is_empty() {
        let value = unexplored_values.iter().next().unwrap().clone();
        unexplored_values.remove(&value);
        buttons.iter().for_each(|button| {
            let new_value = (button.apply)(value.as_str());
            if new_value.len() > 4 {
                return;
            }
            let new_value_int = new_value.parse::<i32>().unwrap();
            if !values.contains(&new_value_int) {
                unexplored_values.insert(new_value);
                values.insert(new_value_int);
            }
        });
    }
    let sum: i32 = values.iter().sum();
    println!("\n====== Problem 2 ======");
    println!("Sum of possible values: {}", sum);
}
