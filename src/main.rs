use std::{
    f64::consts::PI,
    io::{Write, stdin, stdout},
};

use crate::logic::{compute_angles, compute_free, compute_segments, to_polar, verify_angle};

mod logic;
mod reader;
mod visualize;

fn main() {
    print!("Gib bitte den Pfad ein: ");
    stdout().flush().unwrap();
    let mut file_path = String::new();
    stdin()
        .read_line(&mut file_path)
        .expect("Eingabe konnte nicht eingelesen werden!");
    file_path = file_path.trim().to_owned();
    let input = reader::read_input(&file_path);
    let radius = input.radius;
    let cartesian_a = input.toppings_a.clone();
    let cartesian_b = input.toppings_b.clone();
    let toppings_a = to_polar(input.toppings_a);
    let toppings_b = to_polar(input.toppings_b);
    let segments_a = compute_segments(toppings_a);
    let segments_b = compute_segments(toppings_b);
    let free_segments = compute_free(segments_a.clone(), segments_b.clone());
    let angle_options = compute_angles(free_segments.clone());
    let mut solution = None;
    for angle in &angle_options {
        if verify_angle(*angle, &segments_a, &segments_b) {
            println!("Lösung: {:?}({:?}°)", angle, (angle / PI) * 180.0);
            solution = Some(*angle);
            break;
        }
    }
    visualize::export_png(
        &file_path,
        radius,
        &cartesian_a,
        &cartesian_b,
        &segments_a,
        &segments_b,
        &free_segments,
        &angle_options,
        solution,
    )
    .expect("PNG-Export fehlgeschlagen");
}
