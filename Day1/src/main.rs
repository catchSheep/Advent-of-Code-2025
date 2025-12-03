// use std::io;
use std::collections::HashMap;
use std::fs;

fn read_rotation(code: &String) -> i32 {
    let direction_map = HashMap::from([('R', 1), ('L', -1)]);
    let movement: i32 = code[1..].parse::<i32>().unwrap();
    let direction_char = code.chars().nth(0).unwrap();
    let direction = *direction_map.get(&direction_char).unwrap();
    movement * direction
}

fn main() {
    let data = fs::read_to_string("./input.txt").expect("Failed to read input data");

    let lines: Vec<&str> = data.lines().collect(); // or .split('\n') if not using lines()
                                                   // println!("{}");

    let mut position: i32 = 50;
    let mut zero_count: i32 = 0;
    let mut movement: i32;

    for line in &lines {
        movement = read_rotation(&line.to_string());
        position = (position + movement) % 100;
        // println!("Position {}", position);
        if position == 0 {
            zero_count += 1
        }
    }

    println!("Part 1: Zero count {}", zero_count);

    let movements: &Vec<i32> = &lines
        .iter()
        .map(|x| read_rotation(&x.to_string()))
        .collect();
    let num_positions: i32 = movements
        .into_iter()
        .map(|x| x.abs())
        .collect::<Vec<i32>>()
        .iter()
        .sum::<i32>();

    println!("Num positions to iterate through {}", num_positions);

    let mut expanded_positions = vec![-1; (num_positions + 1) as usize];
    expanded_positions[0] = 50;
    let mut current_turn: usize = 1;
    let mut direction: i32;
    for movement in movements.iter() {
        direction = movement.signum();
        for _i in 0..movement.abs() {
            expanded_positions[current_turn] =
                (expanded_positions[current_turn - 1] + direction) % 100;
            current_turn += 1
        }
    }
    let num_clicks = expanded_positions[0..current_turn]
        .iter()
        .map(|x| (*x == 0) as i32)
        .reduce(|acc, e| acc + e) // summing in a different way... parkour
        .unwrap_or(-1);

    println!("Part 2: Number of clicks was {}", num_clicks);
}
