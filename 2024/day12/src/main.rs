use std::collections::{HashMap, HashSet, VecDeque};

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
    plant: char,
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

#[derive(Debug, Clone)]
struct Edge {
    start_idx: usize,
    end_idx: usize,
    direction: Direction,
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

fn trace_region_boundary(
    start_idx: usize,
    region_id: usize,
    gardens: &TwoDimensionalArray<GardenPlot>,
) -> (Vec<Edge>, usize) {
    // Start moving right because the caller always starts at the smallest index
    // which is the top-left corner in a 2D grid.
    let starting_direction = Direction::Right;

    let mut edges = Vec::new();
    let mut perimeter = 0;
    let mut current_idx = start_idx;
    let mut current_dir = starting_direction;
    let mut start_found = false;
    let mut edge_start_idx = start_idx;
    let mut edge_dir = current_dir;

    assert!(gardens.data.len() % gardens.line_length == 0);
    let num_rows = gardens.data.len() / gardens.line_length;

    loop {
        // Look left relative to current direction to check if we're on the boundary
        let left_dir = current_dir.turn_left();
        let left_idx = get_idx_in_direction(current_idx, left_dir, gardens.line_length, num_rows);
        // If left cell is outside grid or different region, we're on a boundary
        if left_idx.is_none() || !is_same_region(left_idx.unwrap(), region_id, gardens) {
            // TODO: Maybe remove this, it might be too complicated and unnecessary.
            // The left index is in a different region, so we add its region ID to the "boundary_regions" set.
            // If the left index is not yet assigned to a region, it cannot possibly enclose this region, because
            // otherwise it must have been encountered already during the region discovery (because it happens in order)
            // of indices defined by the 2D array.
            // if let Some(left_idx) = left_idx {
            //     if let Some(region_id) = gardens.data[left_idx].region {
            //         boundary_regions.insert(region_id);
            //     }
            // }
            
            // Try to move forward
            if let Some(next_idx) = get_idx_in_direction(current_idx, current_dir, gardens.line_length, num_rows) {
                if is_same_region(next_idx, region_id, gardens) {
                    // If direction changes, close the previous edge and start a new one
                    if current_dir != edge_dir {
                        edges.push(Edge {
                            start_idx: edge_start_idx,
                            end_idx: current_idx,
                            direction: edge_dir,
                        });
                        edge_start_idx = current_idx;
                        edge_dir = current_dir;
                    }
                    current_idx = next_idx;
                } else {
                    // Can't move forward, turn right
                    current_dir = current_dir.turn_right();
                    // Count this as part of perimeter. For conceptual understanding, this "count"
                    // corresponds to the edge _on the left of the current plot_.
                    perimeter += 1;
                }
            } else {
                // Hit grid boundary, turn right and mark that this region is NOT enclosed by a surrounding one,
                // because we've hit the edge of the grid.
                current_dir = current_dir.turn_right();
                perimeter += 1;
            }
        } else {
            // No boundary to the left, so we now turn left and continue tracing.
            // Also close the previous edge and start a new one
            if left_dir != edge_dir {
                edges.push(Edge {
                    start_idx: edge_start_idx,
                    end_idx: current_idx,
                    direction: edge_dir,
                });
                edge_start_idx = current_idx;
                edge_dir = left_dir;
            }
            perimeter += 1;
            current_idx = left_idx.unwrap();
            current_dir = left_dir;
        }
        // Check if we've completed the circuit
        if start_found && current_idx == start_idx && current_dir == starting_direction {
            // Close the last edge
            edges.push(Edge {
                start_idx: edge_start_idx,
                end_idx: current_idx,
                direction: edge_dir,
            });
            break;
        }
        start_found = true;
    }
    (edges, perimeter)

    // TODO: Probably can remove this, it's related to an old way of handling regions.
    // region_costs.get_mut(&region_id).unwrap().perimeter = perimeter;

    // let mut all_boundary_regions_same = false;
    // if region_is_enclosed {
    //     // We never touched the edge of the grid, so check if all boundary regions are identical
    //     if !boundary_regions.is_empty() {
    //         let first_region = gardens.data[*boundary_regions.iter().next().unwrap()].region;
    //         all_boundary_regions_same = boundary_regions.iter().all(|&idx| gardens.data[idx].region == first_region);
    //     }
    // }

    // if all_boundary_regions_same {
    //     println!("Region {} is enclosed by region {}", region_id, boundary_regions.iter().next().unwrap());
    //     // Add the perimeter of this region to the perimeter of the boundary region which encloses it.
    //     let boundary_region = boundary_regions.iter().next().unwrap();
    //     if let Some(region_cost) = region_costs.get_mut(boundary_region) {
    //         region_cost.perimeter += perimeter;
    //         println!("Added {} to perimeter of region {}, final perimeter is {}", perimeter, boundary_region, region_cost.perimeter);
    //     }
    // }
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
                plant: gardens.data.get(plot_idx).unwrap().plant,
                area: 1,
                perimeter: 0,
            },
        );
    }
    return;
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
    let (edges, outer_perimeter) = trace_region_boundary(smallest_idx, region_id, gardens);
    region_costs.get_mut(&region_id).unwrap().perimeter = outer_perimeter; // FIXME: Calculate the inner perimeter later as well.

    // Now determine if this region has any "holes" in it which also need to be fenced. Algorithm:
    // 1. Find the 2D bounding box of the region by finding the min and max row and column indices from the edges.
    let mut min_row = usize::MAX;
    let mut max_row = 0;
    let mut min_col = usize::MAX;
    let mut max_col = 0;
    for edge in &edges {
        let start_row = edge.start_idx / gardens.line_length;
        let start_col = edge.start_idx % gardens.line_length;
        let end_row = edge.end_idx / gardens.line_length;
        let end_col = edge.end_idx % gardens.line_length;

        min_row = min_row.min(start_row).min(end_row);
        max_row = max_row.max(start_row).max(end_row);
        min_col = min_col.min(start_col).min(end_col);
        max_col = max_col.max(start_col).max(end_col);
    }

    // 2. Create a temporary array to determine which plots in the bounding box have been visited during tracing 'region_id'.
    // Flood-fill the bounding box to find all the plots contained within the region edges which are _NOT_ part of the region.
    let visited_bbox: Vec<bool> = flood_fill_bounding_box(gardens, min_row, max_row, min_col, max_col, region_id);

    // 3. Iterate over all the elements of visited_bbox and determine which "non-filled" plots are contained within the region
    // identified by 'region_id'.
    let contained_points: Vec<bool> = get_points_contained_in_region(gardens, region_id);

    // 3. For each of these contained points, assign it a 'temporary region id' so that we can treat it as temporarily contiguous regardless
    //    of the plant type. This is because we want to trace the region boundary of this hole and add it to the outer perimeter of the region.

}

fn get_points_contained_in_region(
    gardens: &TwoDimensionalArray<GardenPlot>,
) -> Vec<bool> {
    
}

fn flood_fill_bounding_box(
    gardens: &TwoDimensionalArray<GardenPlot>,
    min_row: usize,
    max_row: usize,
    min_col: usize,
    max_col: usize,
    region_id: usize,
) -> Vec<bool> {
    let rows = max_row - min_row + 1;
    let cols = max_col - min_col + 1;
    let mut visited = vec![false; rows * cols];
    let mut queue = VecDeque::new();

    // Enqueue all cells inside the bounding box that are NOT part of the region
    for r in min_row..=max_row {
        for c in min_col..=max_col {
            let idx = r * gardens.line_length + c;
            let local_idx = (r - min_row) * cols + (c - min_col);
            if gardens.data[idx].region != Some(region_id) && !visited[local_idx] {
                visited[local_idx] = true;
                queue.push_back((r, c));
            }
        }
    }

    // 4-way flood fill
    let directions = [(0isize, 1isize), (1, 0), (0, -1), (-1, 0)];
    while let Some((r, c)) = queue.pop_front() {
        for (dr, dc) in &directions {
            let nr = r as isize + dr;
            let nc = c as isize + dc;
            if nr < min_row as isize || nr > max_row as isize || nc < min_col as isize || nc > max_col as isize {
                continue;
            }
            let nr = nr as usize;
            let nc = nc as usize;
            let idx = nr * gardens.line_length + nc;
            let local_idx = (nr - min_row) * cols + (nc - min_col);
            if gardens.data[idx].region != Some(region_id) && !visited[local_idx] {
                visited[local_idx] = true;
                queue.push_back((nr, nc));
            }
        }
    }
    visited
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
                "For region {} with plant type {}, the area was {} and perimeter {}, giving a total cost of {}.",
                item.0, item.1.plant, item.1.area, item.1.perimeter, local_cost
            );
            local_cost
        }) // return the value of each region
        .sum();
    println!("Cost of fencing all regions: {}", cost);
}

#[cfg(test)]
mod tests {
    use super::*;

    // Helper function to create a simple garden for testing
    fn create_test_garden(pattern: &[&str]) -> TwoDimensionalArray<GardenPlot> {
        let line_length = pattern[0].len();
        let plots: Vec<GardenPlot> = pattern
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

    // Helper function to assign regions to a garden
    fn assign_regions(gardens: &mut TwoDimensionalArray<GardenPlot>, region_assignments: &[(usize, usize)]) {
        for &(idx, region_id) in region_assignments {
            gardens.data[idx].region = Some(region_id);
        }
    }

    #[test]
    fn test_simple_square_region() {
        // Create a 3x3 garden with a 2x2 region in the top-left corner
        let mut gardens = create_test_garden(&[
            "AAA",
            "AAA",
            "BBB",
        ]);
        
        // Assign region 0 to the A's
        assign_regions(&mut gardens, &[
            (0, 0), (1, 0), (2, 0),
            (3, 0), (4, 0), (5, 0),
        ]);
        
        let mut region_costs = HashMap::new();
        region_costs.insert(0, RegionCost {
            plant: 'A',
            area: 6,
            perimeter: 0,
        });
        
        // Trace the boundary starting from the top-left corner
        let (_, perimeter) = trace_region_boundary(0, 0, &gardens);
        // The perimeter should be 4 (1+1+1+1) - each continuous side counts as 1
        assert_eq!(perimeter, 4);
    }

    #[test]
    fn test_region_with_hole() {
        // Create a 4x4 garden with a region that has a hole
        let mut gardens = create_test_garden(&[
            "AAAA",
            "ABBA",
            "ABBA",
            "AAAA",
        ]);
        
        // Assign region 0 to the A's
        assign_regions(&mut gardens, &[
            (0, 0), (1, 0), (2, 0), (3, 0),
            (4, 0), (7, 0),
            (8, 0), (11, 0),
            (12, 0), (13, 0), (14, 0), (15, 0),
        ]);
        
        // Assign region 1 to the B's
        assign_regions(&mut gardens, &[
            (5, 1), (6, 1),
            (9, 1), (10, 1),
        ]);
        
        let mut region_costs = HashMap::new();
        region_costs.insert(0, RegionCost {
            plant: 'A',
            area: 12,
            perimeter: 0,
        });
        region_costs.insert(1, RegionCost {
            plant: 'B',
            area: 4,
            perimeter: 0,
        });
        
        // Trace the boundary starting from the top-left corner
        let (_, perimeter) = trace_region_boundary(0, 0, &gardens);
        // The perimeter should be 4 (outer boundary), and then tracing the next region should add 4 more.
        assert_eq!(perimeter, 8);
        let (_, perimeter) = trace_region_boundary(5, 1, &gardens);
        assert_eq!(perimeter, 4);
    }

    #[test]
    fn test_complex_pattern_from_full_test_input() {
        // Create a small section of the input pattern
        let mut gardens = create_test_garden(&[
            "YYYYYYYYYYYYYYYYY",
            "YYYYYYYYRZIZYYYYY",
            "YYYYYYYYYZZZYYYYY",
            "YYYYYYYYYYZZYYYYY",
            "YYYYYYYYYYZZYYFYY",
            "YYYYYYYYYYYYYYYYY",
        ]);

        // Y region (0)
        assign_regions(&mut gardens, &[
            (0, 0), (1, 0), (2, 0), (3, 0), (4, 0), (5, 0), (6, 0), (7, 0), (8, 0), (9, 0), (10, 0), (11, 0), (12, 0), (13, 0), (14, 0), (15, 0), (16, 0),
            (17, 0), (18, 0), (19, 0), (20, 0), (21, 0), (22, 0), (23, 0), (24, 0), (29, 0), (30, 0), (31, 0), (32, 0), (33, 0),
            (34, 0), (35, 0), (36, 0), (37, 0), (38, 0), (39, 0), (40, 0), (41, 0), (42, 0), (46, 0), (47, 0), (48, 0), (49, 0), (50, 0),
            (51, 0), (52, 0), (53, 0), (54, 0), (55, 0), (56, 0), (57, 0), (58, 0), (59, 0), (60, 0), (63, 0), (64, 0), (65, 0), (66, 0), (67, 0),
            (68, 0), (69, 0), (70, 0), (71, 0), (72, 0), (73, 0), (74, 0), (75, 0), (76, 0), (77,0), (80, 0), (81, 0), (83, 0), (84, 0),
            (85, 0), (86, 0), (87, 0), (88, 0), (89, 0), (90, 0), (91, 0), (92, 0), (93, 0), (94, 0), (95, 0), (96, 0), (97, 0), (98, 0), (99, 0), (100, 0), (101, 0)
        ]);
        
        
        // Z region (2)
        assign_regions(&mut gardens, &[
            (26, 2), (28, 2),
            (43, 2), (44, 2), (45, 2),
            (61, 2), (62, 2),
            (78, 2), (79, 2),
        ]);
        
        // I region (3)
        assign_regions(&mut gardens, &[
            (27, 3),
        ]);
        
        let mut region_costs = HashMap::new();
        region_costs.insert(0, RegionCost { plant: 'Y', area: 82, perimeter: 0 });
        region_costs.insert(2, RegionCost { plant: 'Z', area: 9, perimeter: 0 });
        region_costs.insert(3, RegionCost { plant: 'I', area: 1, perimeter: 0 });

        // Test tracing the boundary of the Y region
        let (_, perimeter) = trace_region_boundary(0, 0, &gardens);
        // The perimeter should be 18 (4 for the outer boundary, 10 for the inner region of Z/I/R,
        // and 4 for the inner region of F)
        assert_eq!(perimeter, 18);
        
        // Test tracing the boundary of the Z region
        let (_, perimeter) = trace_region_boundary(26, 2, &gardens);
        
        // The perimeter should be 10 (each continuous side counts as 1)
        assert_eq!(perimeter, 10);

        // Test tracing the boundary of the I region
        let (_, perimeter) = trace_region_boundary(27, 3, &gardens);
        assert_eq!(perimeter, 4);

    }

    #[test]
    fn test_region_at_grid_boundary() {
        // Create a 3x3 garden with a region at the grid boundary
        let mut gardens = create_test_garden(&[
            "AAA",
            "AAA",
            "BBB",
        ]);
        
        // Assign region 0 to the A's
        assign_regions(&mut gardens, &[
            (0, 0), (1, 0), (2, 0),
            (3, 0), (4, 0), (5, 0),
        ]);
        
        // Assign region 1 to the B's
        assign_regions(&mut gardens, &[
            (6, 1), (7, 1), (8, 1),
        ]);

        let mut region_costs = HashMap::new();
        region_costs.insert(0, RegionCost {
            plant: 'A',
            area: 6,
            perimeter: 0,
        });
        region_costs.insert(1, RegionCost {
            plant: 'B',
            area: 3,
            perimeter: 0,
        });
        
        // Trace the boundary starting from the top-left corner
        let (_, perimeter) = trace_region_boundary(0, 0, &gardens);
        
        // The perimeter should be 4 (each continuous side counts as 1)
        assert_eq!(perimeter, 4);

        let (_, perimeter) = trace_region_boundary(6, 1, &gardens);
        assert_eq!(perimeter, 4);

        // Should not have added any more perimeter to region 0
        assert_eq!(region_costs.get(&0).unwrap().perimeter, 0);
    }

    #[test]
    fn test_region_with_diagonal_neighbors() {
        // Create a 3x3 garden with a region that has diagonal neighbors
        let mut gardens = create_test_garden(&[
            "AAA",
            "ABA",
            "AAA",
        ]);
        
        // Assign region 0 to the A's
        assign_regions(&mut gardens, &[
            (0, 0), (1, 0), (2, 0),
            (3, 0), (5, 0),
            (6, 0), (7, 0), (8, 0),
        ]);
        
        // Assign region 1 to the B
        assign_regions(&mut gardens, &[
            (4, 1),
        ]);
        
        let mut region_costs = HashMap::new();
        region_costs.insert(0, RegionCost {
            plant: 'A',
            area: 8,
            perimeter: 0,
        });
        region_costs.insert(1, RegionCost {
            plant: 'B',
            area: 1,
            perimeter: 0,
        });
        
        // Trace the boundary starting from the top-left corner
        let (_, perimeter) = trace_region_boundary(0, 0, &gardens);
        
        // The perimeter should be 4 (each continuous side counts as 1)
        assert_eq!(perimeter, 4);
    }

    #[test]
    fn test_flood_fill_bounding_box_with_hole() {
        // 4x4 garden, region 0 is a 2x2 square in the center, rest is unassigned
        let mut gardens = create_test_garden(&[
            "AAAA",
            "ABBA",
            "ABBA",
            "AAAA",
        ]);
        assign_regions(&mut gardens, &[
            (0, 0), (1, 0), (2, 0), (3, 0),
            (4, 0), (7, 0),
            (8, 0), (11, 0),
            (12, 0), (13, 0), (14, 0), (15, 0),
        ]);
        // Bounding box is the whole grid
        let visited = flood_fill_bounding_box(&gardens, 0, 3, 0, 3, 0);
        // Only the 2x2 center should be visited, not the outer edges already assigned.
        let expected = vec![false, false, false, false,
                            false, true, true, false,
                            false, true, true, false,
                            false, false, false, false];
        assert_eq!(visited, expected);
    }

    #[test]
    fn test_flood_fill_bounding_box_full_region() {
        // 2x2 garden, all assigned to region 0
        let mut gardens = create_test_garden(&[
            "AA",
            "AA",
        ]);
        assign_regions(&mut gardens, &[
            (0, 0), (1, 0), (2, 0), (3, 0),
        ]);
        let visited = flood_fill_bounding_box(&gardens, 0, 1, 0, 1, 0);
        // None should be reachable from outside
        let expected = vec![false, false,
                            false, false];
        assert_eq!(visited, expected);
    }

    #[test]
    fn test_flood_fill_bounding_box_complex() {
        let mut gardens = create_test_garden(&[
            "YYYYYYYYYYYYYYYYY",
            "YYYYYYYYRZIZYYYYY",
            "YYYYYYYYYZZZYYYYY",
            "YYYYYYYYYYZZYYYYY",
            "YYYYYYYYYYZZYYFYY",
            "YYYYYYYYYYYYYYYYY",
        ]);
        assign_regions(&mut gardens, &[
            (0, 0), (1, 0), (2, 0), (3, 0), (4, 0), (5, 0), (6, 0), (7, 0), (8, 0), (9, 0), (10, 0), (11, 0), (12, 0), (13, 0), (14, 0), (15, 0), (16, 0),
            (17, 0), (18, 0), (19, 0), (20, 0), (21, 0), (22, 0), (23, 0), (24, 0), (29, 0), (30, 0), (31, 0), (32, 0), (33, 0),
            (34, 0), (35, 0), (36, 0), (37, 0), (38, 0), (39, 0), (40, 0), (41, 0), (42, 0), (46, 0), (47, 0), (48, 0), (49, 0), (50, 0),
            (51, 0), (52, 0), (53, 0), (54, 0), (55, 0), (56, 0), (57, 0), (58, 0), (59, 0), (60, 0), (63, 0), (64, 0), (65, 0), (66, 0), (67, 0),
            (68, 0), (69, 0), (70, 0), (71, 0), (72, 0), (73, 0), (74, 0), (75, 0), (76, 0), (77,0), (80, 0), (81, 0), (83, 0), (84, 0),
            (85, 0), (86, 0), (87, 0), (88, 0), (89, 0), (90, 0), (91, 0), (92, 0), (93, 0), (94, 0), (95, 0), (96, 0), (97, 0), (98, 0), (99, 0), (100, 0), (101, 0)
        ]);
        let visited = flood_fill_bounding_box(&gardens, 0, 5, 0, 16, 0);
        // The expected flood fill result should cover all cells labelled "R,Z,I", and the single "F" cell in the following pattern:
            // "YYYYYYYYYYYYYYYYY",
            // "YYYYYYYYRZIZYYYYY",
            // "YYYYYYYYYZZZYYYYY",
            // "YYYYYYYYYYZZYYYYY",
            // "YYYYYYYYYYZZYYFYY",
            // "YYYYYYYYYYYYYYYYY",
        // Y = false, R/Z/I/F = true
        let expected = vec![
            false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
            false, false, false, false, false, false, false, false, true, true, true, true, false, false, false, false, false,
            false, false, false, false, false, false, false, false, false, true, true, true, false, false, false, false, false,
            false, false, false, false, false, false, false, false, false, false, true, true, false, false, false, false, false,
            false, false, false, false, false, false, false, false, false, false, true, true, false, false, true, false, false,
            false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
        ];
        assert_eq!(visited, expected);
    }
}