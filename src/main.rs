use std::f64::consts::PI;

use crate::logic::{compute_angles, compute_free, compute_segments, to_polar, verify_angle};

mod logic;
mod reader;

fn main() {
    let file_path = "../451/J1_HalbUndHalb/halb00.txt";
    let input = reader::read_input(file_path);
    println!("{:?}", input.toppings_a);
    println!("{:?}", input.toppings_b);
    let toppings_a = to_polar(input.toppings_a);
    let toppings_b = to_polar(input.toppings_b);
    let segments_a = compute_segments(toppings_a);
    let segments_b = compute_segments(toppings_b);
    println!("{:?}", segments_a.clone());
    println!("{:?}", segments_b.clone());
    let free_segments = compute_free(segments_a.clone(), segments_b.clone());
    println!("{:?}", free_segments.clone());
    let angle_options = compute_angles(free_segments);
    println!("{:?}", angle_options.clone());
    for angle in angle_options {
        if verify_angle(angle, &segments_a, &segments_b) {
            println!("Solution: {:?}({:?}°)", angle, (angle / PI) * 180.0);
            break;
        }
    }
}
