use std::fs::read;

#[derive(Debug)]
pub struct InputData {
    /// Pizza radius from line 1 of the input file.
    pub radius: f64,
    pub toppings_a: Vec<InputTopping>,
    pub toppings_b: Vec<InputTopping>,
}

pub type Point = (f64, f64);
pub type InputTopping = Vec<Point>;

pub fn read_input(file_path: &str) -> InputData {
    let file = read(file_path).expect(&format!(
        "Datei konnte nicht gelesen werden: {:?}",
        file_path
    ));
    let lines: Vec<String> = String::from_utf8(file)
        .expect("Datei konnte nicht in UTF-8 konvertiert werden")
        .lines()
        .map(|line| line.to_string())
        .collect();
    let mut line = 0;
    let radius: f64 = lines[line]
        .trim()
        .parse()
        .expect("Pizza-Radius konnte nicht geparst werden");
    line += 1;
    let (toppings_a, new_line) = parse_toppings(line, &lines);
    line = new_line;
    let (toppings_b, _) = parse_toppings(line, &lines);
    // Implement the logic to read the input data from the file
    InputData {
        radius,
        toppings_a,
        toppings_b,
    }
}

fn parse_toppings(line: usize, lines: &Vec<String>) -> (Vec<InputTopping>, usize) {
    let mut line = line;
    let topping_count: usize = lines[line]
        .trim()
        .parse()
        .expect("Anzahl der Toppings A konnte nicht geparst werden");
    line += 1;
    let mut toppings = vec![];
    for _ in 0..topping_count {
        let topping_line = &lines[line];
        line += 1;
        let parts = topping_line.split_whitespace().collect::<Vec<&str>>();
        let mut topping = vec![];
        for j in 0..(parts.len() / 2) {
            let x: f64 = parts[1 + 2 * j] // first element is irrelevant
                .parse()
                .expect("X-Koordinate konnte nicht geparst werden");
            let y: f64 = parts[1 + 2 * j + 1] // first element is irrelevant
                .parse()
                .expect("Y-Koordinate konnte nicht geparst werden");
            topping.push((x, y));
        }
        toppings.push(topping);
    }
    return (toppings, line);
}
