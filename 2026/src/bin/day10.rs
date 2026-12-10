use std::{cmp::Reverse, collections::{BinaryHeap, HashMap, VecDeque}, rc::Rc};

use rayon::iter::{IntoParallelIterator, ParallelIterator};
use rustc_hash::FxHashMap;

#[derive(Eq, PartialEq)]
enum Tile {
    Crystal,
    Path,
    Shelter
}

impl Tile {
    fn new(c: char) -> Self {
        match c {
            '#' => Self::Crystal,
            '.' => Self::Path,
            'S' => Self::Shelter,
            '@' => Self::Path,   // Robots cover paths
            _ => panic!("Invalid char: {c:?}")
        }
    }
}

struct Grid {
    width: usize,
    height: usize,
    cells: Vec<Tile>
}

impl Grid {
    fn from_str(grid: &str) -> Self {
        let rows: Vec<_> = grid.lines().collect();
        let width = rows.first().map_or(0, |row| row.chars().count());
        assert!(rows.iter().all(|row| row.chars().count() == width),
            "Grid rows must have equal widths");
        Grid {
            width,
            height: rows.len(),
            cells: rows.iter().flat_map(|row| row.chars().map(Tile::new)).collect(),
        }
    }

    fn get(&self, (x, y): (usize, usize)) -> Option<&Tile> {
        if x < self.width && y < self.height {
            Some(&self.cells[y * self.width + x])
        } else {
            None
        }
    }

    fn get_all_matches(&self, val: &Tile) -> Vec<(usize, usize)> {
        let mut locs = vec![];
        for x in 0..self.width {
            for y in 0..self.height {
                if self[(x, y)] == *val {
                    locs.push((x, y));
                }
            }
        }
        return locs;
    }

    // Order: Up, Down, Right, Left. Opposite directions have indices d ^ 1.
    fn neighbors(&self, (x, y): (usize, usize)) -> [Option<(usize, usize)>; 4] {
        [
            y.checked_sub(1).map(|ny| (x, ny)),
            y.checked_add(1).filter(|&ny| ny < self.height).map(|ny| (x, ny)),
            x.checked_add(1).filter(|&nx| nx < self.width).map(|nx| (nx, y)),
            x.checked_sub(1).map(|nx| (nx, y)),
        ]
    }

    fn bfs(&self, start_loc: (usize, usize)) -> HashMap<(usize, usize), usize> {
        let mut queue = VecDeque::from([start_loc]);
        let mut dist = HashMap::new();
        dist.insert(start_loc, 0);
        while let Some(node) = queue.pop_front() {
            for neighbor in self.neighbors(node).into_iter().flatten() {
                if matches!(self[neighbor], Tile::Crystal) { continue; }
                if let None = dist.get(&neighbor) {
                    dist.insert(neighbor, dist.get(&node).unwrap() + 1);
                    queue.push_back(neighbor);
                }
            }
        }
        return dist;
    }
}

impl std::ops::Index<(usize, usize)> for Grid {
    type Output = Tile;

    fn index(&self, pos: (usize, usize)) -> &Tile {
        self.get(pos).expect("Grid coordinate out of bounds")
    }
}

fn part1(input: &str) -> u64 {
    let grid_strs: Vec<_> = input.trim().split("\n\n").collect();
    let grids: Vec<_> = grid_strs.iter().map(|grid| Grid::from_str(grid)).collect();
    // Find locations of robots
    let robots: Vec<_> = grid_strs.iter().map(|grid| grid.lines().enumerate()
        .flat_map(|(row, line)|
            line.chars().enumerate().filter_map(move |(col, c)| if c == '@' { Some((col, row)) } else { None }))
        .collect::<Vec<_>>()).collect();

    let all_shelters: Vec<_> = grids.iter().map(|grid| grid.get_all_matches(&Tile::Shelter)).collect();

    let robots_dists: Vec<_> = (0..grids.len()).map(|i| {
        let grid_robots = &robots[i];
        let grid = &grids[i];
        grid_robots.iter().map(|r| grid.bfs(*r)).collect::<Vec<_>>()
    }).collect();

    let min_instrs: Vec<_> = (0..grids.len()).map(|i| {
        let robot_dist = &robots_dists[i];
        let shelters = &all_shelters[i];

        // Get the number of steps from each robot to each shelter
        // Each robot can only access one shelter, others are inaccessible
        robot_dist.iter()
            .flat_map(|r|
                shelters.iter().filter_map(|s|
                    r.get(s).copied())).sum()
    }).collect();

    min_instrs.iter().product::<usize>() as u64
}

enum Dir {
    Up,
    Down,
    Left,
    Right
}

impl Dir {
    fn mv(&self, point: &(usize, usize)) -> (usize, usize) {
        match self {
            Dir::Up => (point.0, point.1 - 1),
            Dir::Down => (point.0, point.1 + 1),
            Dir::Left => (point.0 - 1, point.1),
            Dir::Right => (point.0 + 1, point.1)
        }
    }

    fn iter_dirs() -> impl Iterator<Item = Dir> {
        [Dir::Down, Dir::Right, Dir::Left, Dir::Up].into_iter()
    }
}

// Moves all robots in a direction
fn move_robots(grid: &Grid, robots: &[(usize, usize)], direction: Dir) -> Vec<(usize, usize)> {
    robots.into_iter().map(|robot| {
        let new_robot = direction.mv(robot);
        if grid[new_robot] != Tile::Crystal {
            new_robot
        } else {
            *robot
        }
    }).collect()
}

fn canonicalize(mut state: Vec<(usize, usize)>) -> Vec<(usize, usize)> {
    state.sort_unstable();
    state.dedup();
    state
}

// Shortest sequence of moves that gets all robots to a shelter
fn shortest_sequence(grid: &Grid, robots: Vec<(usize, usize)>) -> u64 {
    type State = Rc<[(usize, usize)]>;
    
    let robots = canonicalize(robots);
    let shelters = canonicalize(grid.get_all_matches(&Tile::Shelter));

    // Cache the nearest reachable shelter's BFS distance for each cell.
    let mut shelter_distances = vec![usize::MAX; grid.cells.len()];

    for &(sx, sy) in &shelters {
        for ((x, y), distance) in grid.bfs((sx, sy)) {
            let index = y * grid.width + x;
            shelter_distances[index] =
                shelter_distances[index].min(distance);
        }
    }

    let heuristic = |robots: &[(usize, usize)]| {
        robots.iter()
            .map(|&(x, y)| shelter_distances[y * grid.width + x])
            .max()
            .unwrap_or(0)
    };
    let mut priority_queue = BinaryHeap::new();

    // We don't want to be repeatedly duplicating states, so we give each state an index in this vec
    let mut states: Vec<State> = vec![Rc::from(robots.clone())];
    let mut state_ids: FxHashMap<State, usize> = FxHashMap::default();
    state_ids.insert(Rc::clone(&states[0]), 0);

    // We wrap elements in Reverse() so this heap returns the LOWEST priority element
    // Tuple: (f_score, g_score, state_id)
    priority_queue.push(Reverse((heuristic(&robots), Reverse(0), 0)));

    // For node n, g_score[n] is the currently known cost of the cheapest path from the start to n
    // Initial robots has a g_score of 0
    let mut g_score = vec![0usize];

    // Select the smallest f = g + h.
    // Tiebreaker is highest value of g --- if two routes have the same estimated end length, choose
    // the one which is closer to completion.
    while let Some(Reverse((_, Reverse(queued_g), current))) = priority_queue.pop() {
        // In this case, two different `current`s were pushed to the priority_queue, but the lower
        // cost one has already been dealt with!
        if queued_g != g_score[current] {
            continue;
        }
        if states[current].as_ref() == shelters.as_slice() {
            // All robots are in a shelter!
            return queued_g as u64;
        }

        // Iterate over possible moves
        let g_new = queued_g + 1;
        for dir in Dir::iter_dirs() {
            let neighbor = canonicalize(move_robots(grid, &states[current], dir));
            let neighbor_idx = match state_ids.get(neighbor.as_slice()) {
                Some(&id) => id,
                None => {
                    let id = states.len();
                    let state: State = Rc::from(neighbor);
                    state_ids.insert(Rc::clone(&state), id);
                    states.push(state);
                    g_score.push(usize::MAX);
                    id
                }
            };
            if g_new < g_score[neighbor_idx] {
                // This path to the neighbor is better than any current one
                // came_from.insert(neighbor.clone(), current.clone());
                g_score[neighbor_idx] = g_new;
                let priority = g_new + heuristic(&states[neighbor_idx]);

                // We may insert multiple of the same node n (here: `neighbor`). But the check at
                // the top of the loop makes sure that, if a lower priority version of the same node
                // in the priority queue has already been processed, it is ignored
                priority_queue.push(Reverse((priority, Reverse(g_new), neighbor_idx)));
            }
        }
    }
    u64::MAX
}

fn part2(input: &str) -> u64 {
    let grid_strs: Vec<_> = input.trim().split("\n\n").collect();
    let grids: Vec<_> = grid_strs.iter().map(|grid| Grid::from_str(grid)).collect();
    // Find locations of robots
    let robots: Vec<_> = grid_strs.iter().map(|grid| grid.lines().enumerate()
        .flat_map(|(row, line)|
            line.chars().enumerate().filter_map(move |(col, c)| if c == '@' { Some((col, row)) } else { None }))
        .collect::<Vec<_>>()).collect();

    let shortest_seqs = (0..grids.len()).into_par_iter().map(|i| {
        let result = shortest_sequence(&grids[i], robots[i].clone());
        result
    });

    shortest_seqs.product()
}

pub(crate) fn main() -> Result<(), Box<dyn std::error::Error>> {
    aoc2026::run(10, part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../inputs/day10-example.txt");

    #[test]
    #[ignore = "Add example input and expected answer, then remove this attribute"]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE), 0); // Replace 0 with the expected answer.
    }

    #[test]
    #[ignore = "Add example input and expected answer, then remove this attribute"]
    fn example_part2() {
        assert_eq!(part2(EXAMPLE), 0); // Replace 0 with the expected answer.
    }
}
