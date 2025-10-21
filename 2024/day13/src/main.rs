use commons::{arg_parsing::get_file_name_or_quit, io_utilities::read_file_to_string};
use faer::prelude::*;
use quit::with_code;

// Day 13: Claw Contraption

pub trait Solve {
    fn solve(&mut self);
    fn compute_rank(&self, m: &Mat<f64>) -> usize;
}

#[derive(Debug)]
struct MachineSolution {
    // represents the number of times to press the A and B buttons
    x: (u64, u64),
    token_cost: u64
}

#[derive(Debug)]
struct Machine {
    button_a: Button,
    button_b: Button,
    prize: Prize,
    solution: Option<MachineSolution>
}

impl Solve for Machine {
    fn compute_rank(&self, m: &Mat<f64>) -> usize {
        let lu = m.full_piv_lu();
        /* Compute rank of the augmented matrix to determine if there is no solution, unique solution
         * or many solutions. */
        let u = lu.compute_u();
        let mut rank = 0;
        for i in 0..u.nrows() {
            let row = u.row(i);
            let non_zero_count = row.iter().filter(|&&x| x.abs() > f64::EPSILON).count();
            if non_zero_count > 0 {
                rank +=1 ;
            }
        }
        rank
    }

    fn solve(&mut self) {
        let a = mat![
            [self.button_a.x_dist as f64, self.button_b.x_dist as f64],
            [self.button_a.y_dist as f64, self.button_b.y_dist as f64]
        ];
        let augmented = mat![
            [self.button_a.x_dist as f64, self.button_b.x_dist as f64, self.prize.x_coord as f64],
            [self.button_a.y_dist as f64, self.button_b.y_dist as f64, self.prize.y_coord as f64]
        ];

        let rank_a = self.compute_rank(&a);
        let rank_augmented = self.compute_rank(&augmented);
        if rank_a == rank_augmented && rank_a == a.nrows() {
            // unique solution
            let b = col![self.prize.x_coord as f64, self.prize.y_coord as f64];
            let lu = a.full_piv_lu();
            let sol = lu.solve(&b);
            let a_presses_int = sol[0].round() as u64;
            let b_presses_int = sol[1].round() as u64;
            // uncomment for part 1
            // const MAX_PRESSES: u64 = 100;
            // if a_presses_int <= MAX_PRESSES && b_presses_int <= MAX_PRESSES
            let solved_x_coord: u64 = (a_presses_int * self.button_a.x_dist) + (b_presses_int * self.button_b.x_dist);
            let solved_y_coord: u64 = (a_presses_int * self.button_a.y_dist) + (b_presses_int * self.button_b.y_dist);
            // println!("\tSolved coords: ({}, {})\n\tPrize coords: ({}, {})", solved_x_coord, solved_y_coord, self.prize.x_coord, self.prize.y_coord);
            if solved_x_coord == self.prize.x_coord && solved_y_coord == self.prize.y_coord {
                self.solution = Some(MachineSolution{
                    // this is ugly but safe because we checked above they are integers less
                    // than the EPSILON value.
                    x: (a_presses_int, b_presses_int),
                    token_cost: 3*a_presses_int + b_presses_int
                });
                // println!("\t Added token cost soln: {:?}", self.solution);
            }
        } else if rank_a == rank_augmented && rank_a < a.nrows() {
            println!("Infinite solutions! Code not implemented! Rank of A {:?}, Rank of A_Aug {:?}", rank_a, rank_augmented);
            with_code(1);
        } 
    }
}

#[derive(Debug)]
struct Button {
    x_dist: u64,
    y_dist: u64,
}

#[derive(Debug)]
struct Prize {
    x_coord: u64,
    y_coord: u64,
}

// Parse the input file in the following format:
// Button A: X+<X distance value>, Y+<Y distance value>
// Button B: X+<X distance value>, Y+<Y distance value>
// Prize: X=<X prize coordinate>, Y=<Y prize coordinate>
// Example:
// Button A: X+94, Y+34
// Button B: X+22, Y+67
// Prize: X=8400, Y=5400
// Add 10000000000000 to each Prize coordinate.
fn parse_input(input: &str) -> Vec<Machine> {
    let mut result = Vec::new();
    let mut lines = input.lines();
    const PREFIX: u64 = 10000000000000;

    let parse_button = |line: &str| {
        let parts: Vec<&str> = line.split([' ', ',', '+']).collect();
        let x_dist: u64 = parts[3].parse().expect("Invalid X distance");
        let y_dist: u64 = parts[6].parse().expect("Invalid Y distance");
        Button{
            x_dist: x_dist,
            y_dist: y_dist
        }
    };

    let parse_prize = |line: &str| {
        let parts: Vec<&str> = line.split([' ', '=', ',']).collect();
        let x_coord: u64 = (parts[2].parse::<u64>().expect("Invalid X distance")) + PREFIX;
        let y_coord: u64 = (parts[5].parse::<u64>().expect("Invalid Y distance")) + PREFIX;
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
    let tokens: u64 = solved_machines.iter()
        .map(|mach|{
            // also safe because we filtered for Some above
            let sol = mach.solution.as_ref().unwrap();
            sol.token_cost
        })
        .sum();

    println!("Token sum for all solved machines: {:#?}", tokens);

}
