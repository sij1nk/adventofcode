use std::collections::{BTreeMap, BTreeSet, VecDeque};

fn get_connections<'a, I, S>(lines: I) -> anyhow::Result<BTreeMap<u32, BTreeSet<u32>>>
where
    I: IntoIterator<Item = &'a S>,
    S: AsRef<str> + 'a,
{
    let mut conns = BTreeMap::<u32, BTreeSet<u32>>::new();

    for line in lines.into_iter().map(|l| l.as_ref()) {
        let (from_str, to_str) = line
            .split_once('-')
            .ok_or_else(|| anyhow::anyhow!("no '-' in input line"))?;
        let from = from_str.parse::<u32>()?;
        let mut to = to_str
            .split(',')
            .map(|s| s.parse::<u32>().map_err(anyhow::Error::msg))
            .collect::<anyhow::Result<BTreeSet<_>>>()?;

        for num in to.iter() {
            conns.entry(*num).or_default().insert(from);
        }

        conns.entry(from).or_default().append(&mut to);
    }

    Ok(conns)
}

pub fn part1<'a, I, S>(lines: I) -> anyhow::Result<u32>
where
    I: IntoIterator<Item = &'a S>,
    S: AsRef<str> + 'a,
{
    let conns = get_connections(lines)?;

    let corners = conns
        .iter()
        .filter(|&(_, to)| to.len() == 2)
        .map(|(k, _)| *k);

    let mut seen = BTreeSet::<u32>::new();
    let mut buf = VecDeque::from_iter(corners);

    while buf.len() > 1 {
        let from = buf.pop_front().expect("buf is not empty");
        seen.insert(from);

        let to = conns[&from]
            .iter()
            .filter(|num| !seen.contains(num))
            .copied()
            .collect::<Vec<_>>();
        buf.extend(to.iter());
        seen.extend(to);
    }

    buf.pop_back()
        .ok_or_else(|| anyhow::anyhow!("buf last element was not retained"))
}

fn get_distances(id: u32, conns: &BTreeMap<u32, BTreeSet<u32>>) -> BTreeMap<u32, u32> {
    let mut distances = BTreeMap::<u32, u32>::from([(id, 0)]);
    let mut queue = VecDeque::from([(id, 0)]);

    while !queue.is_empty() {
        let (num, dist) = queue.pop_front().expect("buf is not empty");
        let neighbors = conns[&num]
            .iter()
            .filter(|n| !distances.contains_key(n))
            .map(|n| (*n, dist + 1))
            .collect::<Vec<_>>();

        distances.extend(neighbors.iter().copied());
        queue.extend(neighbors);
    }

    distances
}

fn get_circle(x: u32, y: u32, d: i32) -> BTreeSet<(u32, u32)> {
    let x = x as i32;
    let y = y as i32;

    (0..=d)
        .flat_map(|n| [(n, d - n), (-n, d - n), (n, -(d - n)), (-n, -(d - n))])
        .map(|(dx, dy)| (x + dx, y + dy))
        .filter(|&(x, y)| x >= 0 && y >= 0)
        .map(|(x, y)| (x as u32, y as u32))
        .collect::<BTreeSet<_>>()
}

fn get_possible_coords(
    distances: &BTreeMap<u32, u32>,
    known_coords: &BTreeMap<u32, (u32, u32)>,
) -> BTreeSet<(u32, u32)> {
    known_coords
        .iter()
        .map(|(id, &(x, y))| get_circle(x, y, distances[id] as i32))
        .reduce(|c1, c2| c1.intersection(&c2).copied().collect())
        .unwrap()
}

pub fn part2<'a, I, S>(
    lines: I,
    target: u32,
    ref1: (u32, u32),
    ref2: (u32, u32),
    ref3: (u32, u32),
) -> anyhow::Result<String>
where
    I: IntoIterator<Item = &'a S>,
    S: AsRef<str> + 'a,
{
    let conns = get_connections(lines)?;

    let grid_width = conns.len().isqrt() as u32;

    let top_left_corner = conns
        .iter()
        .find(|&(_, v)| v.len() == 2)
        .map(|(k, _)| *k)
        .expect("corner exists");

    let mut grid = BTreeMap::<u32, (u32, u32)>::new();
    grid.insert(top_left_corner, (0, 0));

    let mut current = top_left_corner;
    let mut seen = BTreeSet::from([current]);

    for i in 1..grid_width {
        let edge_or_corner = conns[&current]
            .iter()
            .find(|&id| conns[id].len() < 4 && !seen.contains(id))
            .copied()
            .expect("edge exists");

        grid.insert(edge_or_corner, (i, 0));
        seen.insert(edge_or_corner);
        current = edge_or_corner;
    }

    let top_right_corner = current;

    let top_left_distances = get_distances(top_left_corner, &conns);
    let top_right_distances = get_distances(top_right_corner, &conns);

    for (id, d1) in top_left_distances {
        let d2 = top_right_distances[&id];
        let y = (1 + d1 + d2 - grid_width) / 2;
        let x = d1 - y;

        grid.insert(id, (x, y));
    }

    let p1 = grid[&1];
    let p2 = grid[&2];
    let p3 = grid[&3];
    let ptarget = grid[&target];

    let mut ps = [p1, p2, p3, ptarget];

    ps.sort_by_key(|p| p.0);
    let x_deltas = ps
        .iter()
        .map(|p| p.0)
        .take(ps.len() - 1)
        .zip(ps.iter().map(|p| p.0).skip(1))
        .map(|(x1, x2)| x2 - x1)
        .collect::<Vec<_>>();

    ps.sort_by_key(|p| p.1);
    let y_deltas = ps
        .iter()
        .map(|p| p.1)
        .take(ps.len() - 1)
        .zip(ps.iter().map(|p| p.1).skip(1))
        .map(|(x1, x2)| x2 - x1)
        .collect::<Vec<_>>();

    let mut ref_xs = [ref1.0, ref2.0, ref3.0];
    ref_xs.sort();

    // NOTE: not suitable for all inputs (e.g. if target x is lower than the lowest ref x, or higher
    // than highest ref x)
    // let x_target =
    //     if (ref1.0 + x_deltas[0] == ref2.0 && ref2.0 + x_deltas[1] + x_deltas[2] == ref3.0) {
    //         ref2.0 + x_deltas[1]
    //     };

    // || (ref1.0 + x_deltas[0] + x_deltas[1] == ref2.0 && ref2.0 + x_deltas[2] == ref3.0)
    // TODO:
    // dumb way:
    // 1. get coords of 1,2,3,2026 in parsed coordinate system
    // 2. order them by x, extract deltas between each -> d1, d2, d3
    // 3. do the same for y
    // 4. get coords of 1,2,3 from args
    // 5. order them by x
    // 6. try overlay both deltas on x and see which one fits better.
    // one of the deltas will fit like this:
    //    x1 ---d1+d2---> x2 --d3---> x3, or x1 --d1--> x2 --d2+d3---> x3
    // 7. between d1-d2 or d2-d3 is 2026.x
    // 8. apply other delta set on y to get 2026.y
    // smart way: ???????

    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    static EXAMPLE: &[&str] = &["7-8", "6-9,8", "1-4,6", "5-7,6,2", "9-2,4", "3-1", "8-3"];

    #[test]
    fn part1_test() {
        let result = part1(EXAMPLE).unwrap();

        assert_eq!(result, 6);
    }

    #[test]
    fn part2_test() {
        let result = part2(EXAMPLE, 7, (11, 20), (10, 22), (12, 20)).unwrap();
        assert_eq!(result, String::from("12,22"));
    }
}
