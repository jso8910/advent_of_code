use std::collections::{HashMap, HashSet, VecDeque};

fn part1(input: &str) -> u64 {
    let mut grid = input.lines()
        .map(|l| l.split_once("-").unwrap())
        .map(|(num, conns)| (num.parse().unwrap(), conns.split(",").map(|n| n.parse().unwrap()).collect::<Vec<_>>()))
        .collect::<HashMap<u64, Vec<u64>>>();

    // Change unidirectional connections into bidirectional connections
    let reverse_connections = grid
        .iter()
        .flat_map(|(light, conns)| conns.iter().map(move |con| (*con, *light)))
        .collect::<Vec<_>>();
    for (con, light) in reverse_connections {
        grid.entry(con).or_default().push(light);
    }

    let mut grid_degrees = grid
        .iter().map(|(light, conns)| (*light, conns.len()))
        .collect::<HashMap<_, _>>();

    // If the degree is <= 3, it is on the edge.
    // What we can do is repeatedly find all the edge nodes, remove them from the grid, until
    // we only have one node left (the centermost one)
    while grid_degrees.iter().count() != 1 {
        let to_remove = grid_degrees.iter()
            .filter_map(|(num, i)| if *i <= 3 { Some(*num) } else { None })
            .collect::<HashSet<_>>();
        for light in to_remove.iter() {
            for connection in grid.get(light).unwrap() {
                if let Some(e) = grid_degrees.get_mut(connection) { *e -= 1 };
            }
            grid_degrees.remove(light);
        }
    }

    return *grid_degrees.iter().next().unwrap().0 as u64;
}

fn bfs_dist(start_loc: u64, grid: &HashMap<u64, Vec<u64>>) -> HashMap<u64, u64> {
    let mut queue = VecDeque::from([start_loc]);
    let mut dist = HashMap::new();
    dist.insert(start_loc,0);
    while let Some(node) = queue.pop_front() {
        for neighbor in grid.get(&node).unwrap() {
            if let None = dist.get(neighbor) {
                dist.insert(*neighbor, dist.get(&node).unwrap() + 1);
                queue.push_back(*neighbor);
            }
        }
    }
    return dist;
}

fn provisional_coords(
    point: u64,
    from_origin: &HashMap<u64, u64>,
    from_x_corner: &HashMap<u64, u64>,
    from_y_corner: &HashMap<u64, u64>,
    side_len: u64,
) -> (u64, u64) {
    let d_origin = *from_origin.get(&point).expect("point is unreachable from origin");
    let d_x = *from_x_corner.get(&point).expect("point is unreachable from x corner");
    let d_y = *from_y_corner.get(&point).expect("point is unreachable from y corner");

    let x = (d_origin + side_len - d_x) / 2;
    let y = (d_origin + side_len - d_y) / 2;
    (x, y)
}

const ONE_LOC: (u64, u64) = (47, 30);
const TWO_LOC: (u64, u64) = (29, 59);
const THREE_LOC: (u64, u64) = (56, 35);
fn part2(input: &str) -> String {
    let mut grid = input.lines()
        .map(|l| l.split_once("-").unwrap())
        .map(|(num, conns)| (num.parse().unwrap(), conns.split(",").map(|n| n.parse().unwrap()).collect::<Vec<_>>()))
        .collect::<HashMap<u64, Vec<u64>>>();

    // Change unidirectional connections into bidirectional connections
    let reverse_connections = grid
        .iter()
        .flat_map(|(light, conns)| conns.iter().map(move |con| (*con, *light)))
        .collect::<Vec<_>>();
    for (con, light) in reverse_connections {
        grid.entry(con).or_default().push(light);
    }

    let corners: Vec<_> = grid.iter()
        .filter_map(|(v, conns)| {
            if conns.len() == 2 {
                Some(*v)
            } else {
                None
            }
        })
        .collect();

    let corners_dists = corners.iter()
        .map(|c| bfs_dist(*c, &grid))
        .collect::<Vec<_>>();

    assert_eq!(corners.len(), 4, "expected four grid corners");

    // Choose an arbitrary corner and use its two adjacent corners as provisional axes.
    // Try the different origin_idxes until we get a consistent answer
    for origin_idx in 0..=3 {
        let origin = corners[origin_idx];
        let adjacent_corner_indices = corners.iter()
            .enumerate()
            .filter_map(|(i, &corner)| {
                (i != origin_idx && corners_dists[origin_idx].get(&corner) == Some(&40_u64))
                    .then_some(i)
            })
            .collect::<Vec<_>>();

        for axis_comb in 0..=1 {
            let x_axis_idx = adjacent_corner_indices[axis_comb];
            let x_axis_corner = corners[x_axis_idx];
            let y_axis_idx = adjacent_corner_indices[1 - axis_comb];

            // Assume the point is correctly oriented wrt 1
            let coords_one = provisional_coords(
                1,
                &corners_dists[origin_idx],
                &corners_dists[x_axis_idx],
                &corners_dists[y_axis_idx],
                40,
            );
            let offset_x = ONE_LOC.0 as i64 - coords_one.0 as i64;
            let offset_y = ONE_LOC.1 as i64 - coords_one.1 as i64;

            let coords_two = provisional_coords(
                2,
                &corners_dists[origin_idx],
                &corners_dists[x_axis_idx],
                &corners_dists[y_axis_idx],
                40,
            );
            let coords_two = (
                coords_two.0 as i64 + offset_x,
                coords_two.1 as i64 + offset_y,
            );
            if coords_two != (TWO_LOC.0 as i64, TWO_LOC.1 as i64) {
                continue;
            }

            let coords_three = provisional_coords(
                3,
                &corners_dists[origin_idx],
                &corners_dists[x_axis_idx],
                &corners_dists[y_axis_idx],
                40,
            );
            let coords_three = (
                coords_three.0 as i64 + offset_x,
                coords_three.1 as i64 + offset_y,
            );
            if coords_three != (THREE_LOC.0 as i64, THREE_LOC.1 as i64) {
                continue;
            }

            let (x, y) = provisional_coords(
                2026,
                &corners_dists[origin_idx],
                &corners_dists[x_axis_idx],
                &corners_dists[y_axis_idx],
                40,
            );
            let x = x as i64 + offset_x;
            let y = y as i64 + offset_y;
            return format!("{x},{y}");
        }
    }

    panic!("Didn't find solution!");
}

pub(crate) fn main() -> Result<(), Box<dyn std::error::Error>> {
    aoc2026::run(6, part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../inputs/day06-example.txt");

    #[test]
    #[ignore = "Add example input and expected answer, then remove this attribute"]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE), 0); // Replace 0 with the expected answer.
    }

}
