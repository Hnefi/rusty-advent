use std::collections::{HashMap, VecDeque};

use commons::array_utilities::TwoDimensionalArray;
use commons::{arg_parsing::get_file_name_or_quit, io_utilities::read_file_lines};

struct GardenPlot {
    plant: char,
    region: Option<usize>,
    neighbours: Vec<usize>, // stores the indices of this plot's neighbours
}

impl GardenPlot {
    fn is_unvisited(&self) -> bool {
        self.region.is_none()
    }
}

struct RegionCost {
    area: usize,
    perimeter: usize,
}
type GardenCostMap = HashMap<usize, RegionCost>;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Direction { Up, Right, Down, Left }

impl Direction {
    fn turn_right(&self) -> Direction {
        match self {
            Direction::Up => Direction::Right,
            Direction::Right => Direction::Down,
            Direction::Down => Direction::Left,
            Direction::Left => Direction::Up,
        }
    }
    
    fn turn_left(&self) -> Direction {
        match self {
            Direction::Up => Direction::Left,
            Direction::Left => Direction::Down,
            Direction::Down => Direction::Right,
            Direction::Right => Direction::Up,
        }
    }
}

fn get_idx_in_direction(current_idx: usize, dir: Direction, line_length: usize, num_rows: usize) -> Option<usize> {
    let row = current_idx / line_length;
    let col = current_idx % line_length;
    
    match dir {
        Direction::Up if row > 0 => Some(current_idx - line_length),
        Direction::Down if row < num_rows - 1 => Some(current_idx + line_length),
        Direction::Left if col > 0 => Some(current_idx - 1),
        Direction::Right if col < line_length - 1 => Some(current_idx + 1),
        _ => None
    }
}

fn is_same_region(idx: usize, region_id: usize, gardens: &TwoDimensionalArray<GardenPlot>) -> bool {
    gardens.data[idx].region == Some(region_id)
}

fn add_to_perimeter(perimeter: &mut usize) {
    *perimeter += 1;
}

fn trace_region_boundary(start_idx: usize, region_id: usize, gardens: &TwoDimensionalArray<GardenPlot>) -> usize {
    let mut perimeter = 0;
    let mut current_idx = start_idx;
    let mut current_dir = Direction::Up;  // Start moving up
    let mut start_found = false;

    assert!(gardens.data.len() % gardens.line_length == 0);
    let num_rows = gardens.data.len() / gardens.line_length;

    loop {
        // Look left relative to current direction to check if we're on the boundary
        let left_dir = current_dir.turn_left();
        let left_idx = get_idx_in_direction(current_idx, left_dir, gardens.line_length, num_rows);
        // If left cell is outside grid or different region, we're on a boundary
        if left_idx.is_none() || !is_same_region(left_idx.unwrap(), region_id, gardens) {
            
            // Try to move forward
            if let Some(next_idx) = get_idx_in_direction(current_idx, current_dir, gardens.line_length, num_rows) {
                if is_same_region(next_idx, region_id, gardens) {
                    current_idx = next_idx;
                } else {
                    // Can't move forward, turn right
                    current_dir = current_dir.turn_right();
                    // Count this as part of perimeter. For conceptual understanding, this "count"
                    // corresponds to the edge _on the left of the current plot_.
                    add_to_perimeter(&mut perimeter);
                }
            } else {
                // Hit grid boundary, turn right
                current_dir = current_dir.turn_right();
                // Count this as part of perimeter. For conceptual understanding, this "count"
                // corresponds to the edge _on the left of the current plot_.
                add_to_perimeter(&mut perimeter);
            }
        } else {
            add_to_perimeter(&mut perimeter);
            // No boundary to left, so move left and keep boundary on our left
            current_idx = left_idx.unwrap();
            current_dir = left_dir;
        }
        // Check if we've completed the circuit
        if start_found && current_idx == start_idx && current_dir == Direction::Up {
            break;
        }
        start_found = true;
    }
    
    perimeter
}

fn get_plot_array(lines: Vec<String>) -> TwoDimensionalArray<GardenPlot> {
    let line_length = lines.len();

    // Make a garden plot for each character in the array and create the 2D array.
    // TODO: Does rust give us strong order on the output of map, flat_map, and collect()?
    let plots: Vec<GardenPlot> = lines
        .iter()
        .flat_map(|line| {
            line.chars().map(|c| GardenPlot {
                plant: c,
                region: None,
                neighbours: Vec::new(),
            })
        })
        .collect();
    TwoDimensionalArray::new_from_data(plots, line_length)
}

fn get_neighbour_indices(plot_idx: usize, gardens: &TwoDimensionalArray<GardenPlot>) -> Vec<usize> {
    let mut neighbours = Vec::new();
    let self_plant = gardens.data.get(plot_idx).unwrap().plant;
    if let Some(neighbour_idx) = plot_idx.checked_sub(gardens.line_length) {
        let neighbour = gardens.data.get(neighbour_idx).unwrap();
        if self_plant == neighbour.plant {
            neighbours.push(neighbour_idx);
        }
    }

    let neighbour_idx = plot_idx + gardens.line_length;
    if neighbour_idx < gardens.data.len() {
        let neighbour = gardens.data.get(neighbour_idx).unwrap();
        if self_plant == neighbour.plant {
            neighbours.push(neighbour_idx);
        }
    }

    let neighbour_idx = plot_idx + 1;
    if (neighbour_idx < gardens.data.len())
        && ((plot_idx / gardens.line_length) == (neighbour_idx / gardens.line_length))
    {
        let neighbour = gardens.data.get(neighbour_idx).unwrap();
        if self_plant == neighbour.plant {
            neighbours.push(neighbour_idx);
        }
    }

    if let Some(neighbour_idx) = plot_idx.checked_sub(1) {
        if (plot_idx / gardens.line_length) == (neighbour_idx / gardens.line_length) {
            let neighbour = gardens.data.get(neighbour_idx).unwrap();
            if self_plant == neighbour.plant {
                neighbours.push(neighbour_idx);
            }
        }
    }
    neighbours
}

fn is_collinear(plot_idx: usize, neighbour_idx: usize, line_length: usize) -> bool {
    let plot_row = plot_idx / line_length;
    let plot_col = plot_idx % line_length;
    let neighbour_row = neighbour_idx / line_length;
    let neighbour_col = neighbour_idx % line_length;
    (neighbour_row == plot_row) || (neighbour_col == plot_col)
}

fn visit_plot(
    plot_idx: usize,
    gardens: &mut TwoDimensionalArray<GardenPlot>,
    region_costs: &mut GardenCostMap,
    region_id: usize,
) {
    // To visit a plot, assign its region_id variable.
    // Also assign this plot's neighbours so that we can update the cost of fencing it.
    if !gardens.data.get(plot_idx).unwrap().is_unvisited() {
        return;
    }

    // Get all the data we need before any mutable operations
    let neighbours = get_neighbour_indices(plot_idx, gardens);
    let plot = gardens.data.get_mut(plot_idx).unwrap();
    plot.region = Some(region_id);
    plot.neighbours = neighbours;
    if let Some(region_cost) = region_costs.get_mut(&region_id) {
        region_cost.area += 1;
    } else {
        region_costs.insert(
            region_id,
            RegionCost {
                area: 1,
                perimeter: 0,
            },
        );
    }
    return;

    // println!("Neighbours: {:?}", neighbours);
    // println!("Neighbour unvisited: {:?}", neighbour_unvisited);

    // Based on the arrangement of the neighbours, update this plot's cost.
    // - Possibilities:
    //     * 1 neighbour (central A):
    //            D D D
    //            A A C
    //            B C E
    //          - always adds "1" to the side cost, because of the end
    //          - If the single neighbour is _not visited_ already, add an extra "2"
    //            for the continous sides (top and bottom).
    //          - If the single neighbour is visited already, need to check how many "corners"
    //            it has (i.e., how many of the neighbours' neighbours are not collinear with the node being visited).
    //     * 2 neighbours, arrangement 1 (central A):
    //          A A A
    //          - Adds "0" to the side cost if either neighbour is already visited.
    //          - Otherwise, adds "2" for continuous top and bottom.
    //     * 2 neighbours, arrangement 2 (top central A):
    //          A A B
    //          C A B
    //          - Adds 1 to side cost per unvisited neighbour, otherwise 0.
    //      * 3 neighbours (only one arrangement, symmetric)
    //          C C C
    //          A A A
    //          B A B
    //          - Adds 0 to side cost if any neighbour is visited (I think).
    //          - If none are visited, adds 1 to the side cost for the top fence.
    //      * 4 neighbours (only one arrangement)
    //          C A C
    //          A A A
    //          B A B
    //          - always adds 0 to side cost

    // let mut side_cost = 0;
    // match neighbours.len() {
    //     0 => {
    //         //println!("No neighbors - adding cost of 4");
    //         side_cost += 4;
    //     }
    //     1 => {
    //         let n_idx = neighbours.first().unwrap();
    //         //println!("1 neighbor - initial cost of 1");
    //         side_cost = 1; // Always need the end
    //         if neighbour_unvisited[0] {
    //             //println!("1 neighbor (unvisited) - adding cost of 2 for top/bottom");
    //             side_cost += 2; // Add top and bottom if neighbor unvisited
    //         } else {
    //             //println!("1 neighbor (visited) - checking non-collinear neighbors");
    //             // If neighbour is visited, get the neighbours' neighbours, and increment the
    //             // side count by 1 for each one which is non-collinear with the current plot.
    //             let n_neighbours = get_neighbour_indices(*n_idx, gardens);
    //             for n_neighbour in n_neighbours.iter() {
    //                 if *n_neighbour != plot_idx && !is_collinear(*n_neighbour, *n_idx, gardens.line_length) {
    //                     //println!("Found non-collinear neighbor - adding cost of 1");
    //                     side_cost += 1;
    //                 }
    //             }
    //         }
    //     }
    //     2 => {
    //         let n1_idx = neighbours[0];
    //         let n2_idx = neighbours[1];
            
    //         //println!("2 neighbors - checking if straight line");
    //         // Check if neighbors are in a straight line by comparing their indices
    //         let is_straight = is_collinear(n1_idx, n2_idx, gardens.line_length);
            
    //         if is_straight {
    //             //println!("2 neighbors (straight line)");
    //             // Straight line arrangement
    //             if neighbour_unvisited[0] && neighbour_unvisited[1] {
    //                 //println!("Both neighbors unvisited - adding cost of 2");
    //                 side_cost = 2; // Add 2 for continuous top/bottom sides
    //             }
    //         } else {
    //             //println!("2 neighbors (corner)");
    //             // Corner arrangement
    //             for &is_unvisited in &neighbour_unvisited {
    //                 if is_unvisited {
    //                     //println!("Unvisited neighbor in corner - adding cost of 1");
    //                     side_cost += 1;
    //                 }
    //             }
    //         }
    //     }
    //     3 => {
    //         //println!("3 neighbors");
    //         if neighbour_unvisited.iter().all(|&x| x) {
    //             //println!("All neighbors unvisited - adding cost of 1");
    //             side_cost = 1; // Add 1 for the top fence
    //         }
    //     }
    //     4 => {
    //         //println!("4 neighbors - no additional cost");
    //         side_cost = 0; // Always 0 for 4 neighbors
    //     }
    //     _ => {
    //         unreachable!("Impossible to have more than 4 neighbours.");
    //     }
    // }

    // // Update the plot and the region cost.

}

fn complete_region(
    idx: usize,
    gardens: &mut TwoDimensionalArray<GardenPlot>,
    region_costs: &mut GardenCostMap,
    region_id: usize,
) {
    // BFS the entire Gardens starting from index i.
    let mut queue: VecDeque<usize> = VecDeque::from([idx]);
    let mut smallest_idx = idx;
    while !queue.is_empty() {
        // Visit the current node. Can use an unchecked unwrap() because the queue is by definition
        // not empty at this point.
        let current_idx = queue.pop_front().unwrap();
        visit_plot(current_idx, gardens, region_costs, region_id);

        let neighbours = &gardens.data.get(current_idx).unwrap().neighbours;
        // Then add all the neighbours to the back of the queue (BFS).
        neighbours.iter().for_each(|idx| {
            if gardens.data.get(*idx).unwrap().is_unvisited() {
                queue.push_back(*idx);
                if *idx < smallest_idx {
                    smallest_idx = *idx;
                }
            }
        });
    }

    // Calculate the cost of fencing the region by tracing its perimeter.
    // Start at the smallest index in the region which guarantees we are at the top left in a 2D grid.
    let perimeter = trace_region_boundary(smallest_idx, region_id, gardens);
    region_costs.get_mut(&region_id).unwrap().perimeter = perimeter;
}

fn discover_region_costs(gardens: &mut TwoDimensionalArray<GardenPlot>) -> GardenCostMap {
    // Given a garden plot, return a HashMap keyed on the region IDs and whose values are the
    // costs of fencing each region.
    let mut region_costs: GardenCostMap = HashMap::new();
    let mut region_id = 0;

    // For each node in the gardens plot that is unvisited/not assigned to a region, do a
    // BFS over the entire gardens structure and find its associated plots.
    for i in 0..gardens.data.len() {
        if gardens.data.get(i).unwrap().is_unvisited() {
            // this plot is unassigned, search for its region.
            complete_region(i, gardens, &mut region_costs, region_id);
            region_id += 1;
        }
    }
    region_costs
}

fn main() {
    let fname = get_file_name_or_quit();
    println!("AOC Day 12 - Parsing input {fname}...");
    let lines: Vec<String> = read_file_lines(&fname);
    let mut gardens = get_plot_array(lines);
    println!("Fencing regions....");
    let cost: usize = discover_region_costs(&mut gardens)
        .into_iter()
        .map(|item| {
            let local_cost = item.1.area * item.1.perimeter;
            println!(
                "For region {}, the area was {} and perimeter {}, giving a total cost of {}.",
                item.0, item.1.area, item.1.perimeter, local_cost
            );
            local_cost
        }) // return the value of each region
        .sum();
    println!("Cost of fencing all regions: {}", cost);
}