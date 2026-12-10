use std::collections::VecDeque;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Connection {
    Connected,
    Blocked,
    Unknown,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Wire {
    Damaged,
    Vertical,
    Horizontal,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
    Obstructed
}

struct Grid<T = Wire> {
    width: usize,
    height: usize,
    cells: Vec<T>,
}

impl<T> Grid<T> {
    fn get(&self, (x, y): (usize, usize)) -> Option<&T> {
        if x < self.width && y < self.height {
            Some(&self.cells[y * self.width + x])
        } else {
            None
        }
    }

    fn replace(&mut self, (x, y): (usize, usize), value: T) -> T {
        assert!(x < self.width && y < self.height, "Grid coordinate out of bounds");
        std::mem::replace(&mut self.cells[y * self.width + x], value)
    }

    fn iter(&self) -> impl Iterator<Item = ((usize, usize), &T)> {
        self.cells.iter().enumerate()
            .map(|(i, wire)| ((i % self.width, i / self.width), wire))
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
}

impl<T> std::ops::Index<(usize, usize)> for Grid<T> {
    type Output = T;

    fn index(&self, pos: (usize, usize)) -> &T {
        self.get(pos).expect("Grid coordinate out of bounds")
    }
}

type UndoLog = Vec<((usize, usize), Wire)>;
type CandidateGrid = Grid<Vec<Wire>>;
type CandidateUndoLog = Vec<((usize, usize), Vec<Wire>)>;

impl CandidateGrid {
    fn from_grid(input: &str) -> Self {
        let grid = Wire::from_grid(input);
        Self {
            width: grid.width,
            height: grid.height,
            cells: grid.cells.into_iter().map(|wire| match wire {
                Wire::Damaged => vec![Wire::Vertical, Wire::Horizontal, Wire::TopLeft,
                    Wire::TopRight, Wire::BottomLeft, Wire::BottomRight],
                _ => vec![wire],
            }).collect(),
        }
    }

    // Narrow possibilities until adjacent cells agree. An empty set is a contradiction.
    fn propagate(
        &mut self,
        pending: impl IntoIterator<Item = (usize, usize)>,
        undo: &mut CandidateUndoLog,
    ) -> bool {
        let mut pending: VecDeque<_> = pending.into_iter().collect();
        while let Some(pos) = pending.pop_front() {
            let neighbors = self.neighbors(pos);
            let remaining: Vec<_> = self[pos].iter().copied().filter(|wire| {
                let connections = wire.connections();
                neighbors.iter().enumerate().all(|(direction, neighbor)| {
                    match neighbor {
                        Some(neighbor) => self[*neighbor].iter().any(|other| {
                            connections[direction] == other.connections()[direction ^ 1]
                        }),
                        None => !connections[direction],
                    }
                })
            }).collect();

            if remaining.is_empty() {
                return false;
            }
            if remaining != self[pos] {
                undo.push((pos, self.replace(pos, remaining)));
                pending.extend(neighbors.into_iter().flatten());
            }
        }
        true
    }

    fn restore(&mut self, undo: CandidateUndoLog) {
        for (pos, previous) in undo.into_iter().rev() {
            self.replace(pos, previous);
        }
    }

    // Keep existing printing and scoring helpers; unresolved cells display as '.'.
    fn to_grid(&self) -> Grid {
        Grid {
            width: self.width,
            height: self.height,
            cells: self.cells.iter().map(|shapes| match shapes.as_slice() {
                [wire] => *wire,
                _ => Wire::Damaged,
            }).collect(),
        }
    }

    fn has_premature_loop(
        &self,
        changed: impl IntoIterator<Item = (usize, usize)>,
        required_cells: usize,
    ) -> bool {
        let mut seen = vec![false; self.cells.len()];
        let mut pending = Vec::new();

        for start in changed {
            let index = start.1 * self.width + start.0;
            if seen[index] {
                // If this `start` is on an existing path, it's already been handled.
                continue;
            }

            seen[index] = true;
            pending.push(start);

            let mut size = 0;
            let mut closed = true;

            while let Some(pos) = pending.pop() {
                size += 1;
                let shapes = &self[pos];
                let mut degree = 0;

                for (direction, neighbor) in
                    self.neighbors(pos).into_iter().enumerate()
                {
                    let Some(neighbor) = neighbor else {
                        continue;
                    };

                    if !shapes.iter().all(|wire| {
                        wire.connections()[direction]
                    }) {
                        continue;
                    }

                    degree += 1;

                    let index = neighbor.1 * self.width + neighbor.0;
                    if !seen[index] {
                        seen[index] = true;
                        pending.push(neighbor);
                    }
                }

                closed &= degree == 2;
            }

            if closed && size < required_cells {
                return true;
            }
        }

        false
    }
}

impl Wire  {
    fn connections(&self) -> [bool; 4] {
        [
            Self::points_up(self) == Connection::Connected,
            Self::points_down(self) == Connection::Connected,
            Self::points_right(self) == Connection::Connected,
            Self::points_left(self) == Connection::Connected,
        ]
    }

    pub fn new(c: char) -> Wire {
        match c {
            '.' => Self::Damaged,
            '|' => Self::Vertical,
            '-' => Self::Horizontal,
            'F' => Self::TopLeft,
            '7' => Self::TopRight,
            'L' => Self::BottomLeft,
            'J' => Self::BottomRight,
            '#' => Self::Obstructed,
            _ => panic!("Invalid character for Wire!")
        }
    }

    pub fn from_grid(grid: &str) -> Grid {
        let rows: Vec<_> = grid.lines().collect();
        let width = rows.first().map_or(0, |row| row.chars().count());
        assert!(rows.iter().all(|row| row.chars().count() == width),
            "Grid rows must have equal widths");
        Grid {
            width,
            height: rows.len(),
            cells: rows.iter().flat_map(|row| row.chars().map(Self::new)).collect(),
        }
    }

    pub fn print_grid(grid: &Grid) {
        for y in 0..grid.height {
            for x in 0..grid.width {
                let c = match grid[(x, y)] {
                    Self::Damaged => '.',
                    Self::Vertical => '|',
                    Self::Horizontal => '-',
                    Self::TopLeft => 'F',
                    Self::TopRight => '7',
                    Self::BottomLeft => 'L',
                    Self::BottomRight => 'J',
                    Self::Obstructed => '#',
                };
                print!("{c}");
            }
            println!();
        }
    }

    pub fn points_down(wire: &Wire) -> Connection {
        match wire {
            Wire::Damaged => Connection::Unknown,
            Wire::Horizontal | Wire::BottomLeft | Wire::BottomRight | Wire::Obstructed => Connection::Blocked,
            Wire::Vertical | Wire::TopLeft | Wire::TopRight => Connection::Connected
        }
    }

    pub fn points_up(wire: &Wire) -> Connection {
        match wire {
            Wire::Damaged => Connection::Unknown,
            Wire::Horizontal | Wire::TopLeft | Wire::TopRight | Wire::Obstructed => Connection::Blocked,
            Wire::Vertical | Wire::BottomLeft | Wire::BottomRight => Connection::Connected
        }
    }

    pub fn points_left(wire: &Wire) -> Connection {
        match wire {
            Wire::Damaged => Connection::Unknown,
            Wire::Vertical | Wire::TopLeft | Wire::BottomLeft | Wire::Obstructed => Connection::Blocked,
            Wire::Horizontal | Wire::TopRight | Wire::BottomRight => Connection::Connected
        }
    }

    pub fn points_right(wire: &Wire) -> Connection {
        match wire {
            Wire::Damaged => Connection::Unknown,
            Wire::Vertical | Wire::TopRight | Wire::BottomRight | Wire::Obstructed => Connection::Blocked,
            Wire::Horizontal | Wire::TopLeft | Wire::BottomLeft => Connection::Connected
        }
    }

    // Returns None if you can't figure out what the wire should be from its neighbors
    pub fn neighbors_to_wire(
        x: usize,
        y: usize,
        grid: &Grid,
    ) -> Option<Wire> {
        use Connection::*;

        // Order: Up, Down, Right, Left
        let mut connections = [Blocked; 4];
        for (nx, ny) in Self::Damaged.connection_coords(x, y, grid) {
            let direction = if ny < y {
                0 // Up
            } else if ny > y {
                1 // Down
            } else if nx > x {
                2 // Right
            } else {
                3 // Left
            };
            connections[direction] = match &grid[(nx, ny)] {
                Self::Damaged => Unknown,
                neighbor if neighbor.connection_coords(nx, ny, grid).contains(&(x, y)) => Connected,
                _ => Blocked,
            };
        }

        let connected = connections.iter().filter(|&&c| c == Connected).count();
        let blocked = connections.iter().filter(|&&c| c == Blocked).count();

        let directions = if connected == 2 {
            // Rule 1: connect the two neighbors pointing toward us.
            connections.map(|c| c == Connected)
        } else if blocked == 2 {
            // Rule 2: connect in the two directions still possible.
            connections.map(|c| c != Blocked)
        } else {
            return None;
        };

        match directions {
            // Up     Down   Right  Left
            [true,  true,  false, false] => Some(Self::Vertical),
            [false, false, true,  true ] => Some(Self::Horizontal),
            [false, true,  true,  false] => Some(Self::TopLeft),
            [false, true,  false, true ] => Some(Self::TopRight),
            [true,  false, true,  false] => Some(Self::BottomLeft),
            [true,  false, false, true ] => Some(Self::BottomRight),
            _ => None,
        }
    }

    
    pub fn elaborate_damaged(grid: &mut Grid) -> bool {
        Self::elaborate_damaged_with_undo(grid, &mut Vec::new())
    }

    pub fn elaborate_damaged_with_undo(
        grid: &mut Grid,
        undo: &mut UndoLog,
    ) -> bool {
        // Two rules:
        //  1. If a damaged wire has two adjacent traces connecting to it, it is the trace which
        //     would connect them.
        //  2. If a damaged wire is surrounded on all sides but 2 by traces not pointing at it, it
        //     connects in those directions.

        let mut updates = Vec::new();

        for ((x, y), wire) in grid.iter() {
            if let Wire::Damaged { .. } = wire {
                // Check the 4 wires around it
                if let Some(new_wire) = Wire::neighbors_to_wire(x, y, grid) {
                    updates.push(((x, y), new_wire));
                }
            }
        }

        let mut changed = false;
        for (pos, new_wire) in updates {
            let old_wire = grid.replace(pos, new_wire);
            undo.push((pos, old_wire));
            changed = true;
        }
        changed
    }

    pub fn wire_cost(&self) -> u64 {
        match self {
            Self::Vertical => 2,
            Self::Horizontal => 3,
            Self::TopLeft => 5,
            Self::TopRight => 7,
            Self::BottomLeft => 11,
            Self::BottomRight => 13,
            _ => 0
        }
    }

    pub fn grid_cost(grid: &Grid) -> u64 {
        let mut cost = 0;
        for ((x, y), wire) in grid.iter() {
            cost += wire.wire_cost() * (1 + y as u64 + (x as u64)*1000);
        }
        return cost;
    }

    pub fn connection_coords<T>(
        &self,
        x: usize,
        y: usize,
        grid: &Grid<T>,
    ) -> Vec<(usize, usize)> {
        [
            (Self::points_up(self), y.checked_sub(1).map(|ny| (x, ny))),
            (Self::points_down(self), y.checked_add(1).map(|ny| (x, ny))),
            (Self::points_left(self), x.checked_sub(1).map(|nx| (nx, y))),
            (Self::points_right(self), x.checked_add(1).map(|nx| (nx, y))),
        ]
        .into_iter()
        .filter_map(|(connection, pos)| {
            let pos = pos?;
            (connection != Connection::Blocked && grid.get(pos).is_some())
                .then_some(pos)
        })
        .collect()
    }

    fn find_loop_util(
        grid: &mut CandidateGrid,
        required_cells: usize,
    ) -> bool {
        // Take the position with the lowest number of possible shapes > 1
        let next = grid.iter()
            .filter(|(_, shapes)| shapes.len() > 1)
            .min_by_key(|(_, shapes)| shapes.len())
            .map(|(pos, _)| pos);

        let Some(pos) = next else {
            // Everything is resolved. Check the entire grid for smaller loops.
            let positions = grid.iter().map(|(pos, _)| pos);
            return !grid.has_premature_loop(positions, required_cells);
        };

        let candidates = grid[pos].clone();

        for candidate in candidates {
            let original = grid.replace(pos, vec![candidate]);
            let mut undo = Vec::new();

            // Propagate changes over this location (`next`) and its neighbors
            let pending = std::iter::once(pos)
                .chain(grid.neighbors(pos).into_iter().flatten());

            let valid = grid.propagate(pending, &mut undo);

            if valid {
                let changed = std::iter::once(pos)
                    .chain(undo.iter().map(|(pos, _)| *pos));

                // Check for loops less than `required_cells` in length
                if !grid.has_premature_loop(changed, required_cells)
                    && Self::find_loop_util(grid, required_cells)
                {
                    return true;
                }
            }

            grid.restore(undo);
            grid.replace(pos, original);
        }

        false
    }

    pub fn find_loop(grid: &mut CandidateGrid) {
        let required_cells = grid.cells.iter()
            .filter(|shapes| shapes.as_slice() != [Wire::Obstructed])
            .count();
        if !Self::find_loop_util(grid, required_cells) {
            panic!("Couldn't find loop in grid");
        }
    }
}

fn part1(input: &str) -> u64 {
    let mut grid = Wire::from_grid(input);
    while Wire::elaborate_damaged(&mut grid) {}
    // Wire::print_grid(&grid);
    Wire::grid_cost(&grid)
}

fn part2(input: &str) -> u64 {
    let mut grid = CandidateGrid::from_grid(input);
    let pending: Vec<_> = grid.iter().map(|(pos, _)| pos).collect();
    assert!(grid.propagate(pending, &mut Vec::new()), "Grid has incompatible wires");
    Wire::print_grid(&grid.to_grid());
    Wire::find_loop(&mut grid);
    let solved = grid.to_grid();
    Wire::print_grid(&solved);
    Wire::grid_cost(&solved)
}

pub(crate) fn main() -> Result<(), Box<dyn std::error::Error>> {
    aoc2026::run(9, part1, part2)
}

#[cfg(test)]
mod tests {
}
