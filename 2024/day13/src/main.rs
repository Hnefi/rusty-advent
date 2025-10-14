use commons::{arg_parsing::get_file_name_or_quit, io_utilities::read_file_to_string};
use faer::prelude::*;

// Day 13: Claw Contraption

fn is_integer_robust(x: f32) -> bool {
    (x - x.round()).abs() < f32::EPSILON
}

pub trait Solve {
    fn solve(&mut self);
}

#[derive(Debug)]
struct MachineSolution {
    // represents the number of times to press the A and B buttons
    x: (i32, i32),
    token_cost: i32
}

#[derive(Debug)]
struct Machine {
    button_a: Button,
    button_b: Button,
    prize: Prize,
    solution: Option<MachineSolution>
}

impl Solve for Machine {
    fn solve(&mut self) {
        let A = mat![
            [self.button_a.x_dist as f32, self.button_b.x_dist as f32],
            [self.button_a.y_dist as f32, self.button_b.y_dist as f32]
        ];
        let b = col![self.prize.x_coord as f32, self.prize.y_coord as f32];
        let lu = A.partial_piv_lu();
        let sol = lu.solve(&b);
        if is_integer_robust(sol[0]) && is_integer_robust(sol[1]) {
            let a_presses_int = sol[0].round() as i32;
            let b_presses_int = sol[1].round() as i32;
            const MAX_PRESSES: i32 = 100;
            if a_presses_int <= MAX_PRESSES && b_presses_int <= MAX_PRESSES {
                self.solution = Some(MachineSolution{
                    // this is ugly but safe because we checked above they are integers less
                    // than the EPSILON value.
                    x: (a_presses_int, b_presses_int),
                    token_cost: 3*a_presses_int + b_presses_int
                });
                // println!("Solution: {:?}", self.solution);
            }
        }
    }
}

#[derive(Debug)]
struct Button {
    x_dist: i32,
    y_dist: i32,
}

#[derive(Debug)]
struct Prize {
    x_coord: i32,
    y_coord: i32,
}

// Parse the input file in the following format:
// Button A: X+<X distance value>, Y+<Y distance value>
// Button B: X+<X distance value>, Y+<Y distance value>
// Prize: X=<X prize coordinate>, Y=<Y prize coordinate>
// Example:
// Button A: X+94, Y+34
// Button B: X+22, Y+67
// Prize: X=8400, Y=5400
fn parse_input(input: &str) -> Vec<Machine> {
    let mut result = Vec::new();
    let mut lines = input.lines();

    let parse_button = |line: &str| {
        let parts: Vec<&str> = line.split([' ', ',', '+']).collect();
        let x_dist: i32 = parts[3].parse().expect("Invalid X distance");
        let y_dist: i32 = parts[6].parse().expect("Invalid Y distance");
        Button{
            x_dist: x_dist,
            y_dist: y_dist
        }
    };

    let parse_prize = |line: &str| {
        let parts: Vec<&str> = line.split([' ', '=', ',']).collect();
        let x_coord: i32 = parts[2].parse().expect("Invalid X coordinate");
        let y_coord: i32 = parts[5].parse().expect("Invalid Y coordinate");
        Prize{
            x_coord: x_coord,
            y_coord: y_coord
        }
    };

    // probably not the best way to do this, assuming a blank line at the end of the file
    // plus the repeated Some(). Would be better if we could take the lines and use a chunk
    // iterator.
    while let (Some(button_a_line), Some(button_b_line), Some(prize_line), Some(_))
            = (lines.next(), lines.next(), lines.next(), lines.next()) {
        let button_a = parse_button(button_a_line);
        let button_b = parse_button(button_b_line);
        let prize = parse_prize(prize_line);
        result.push(Machine {
            button_a,
            button_b,
            prize,
            solution: None
        });
    }
    result
}


fn main() {
    let fname = get_file_name_or_quit();
    println!("AOC Day 13 - Parsing input {fname}...");
    let input = read_file_to_string(&fname);
    let parsed_machines = parse_input(&input);
    let solved_machines: Vec<Machine> = parsed_machines.into_iter()
        .map(|mut mach| {mach.solve(); mach})
        .filter(|mach| mach.solution.is_some())
        .collect();
    let tokens: i32 = solved_machines.iter()
        .map(|mach|{
            // also safe because we filtered for Some above
            let sol = mach.solution.as_ref().unwrap();
            sol.token_cost
        })
        .sum();
    println!("Token sum for all solved machines: {:#?}", tokens);

}
