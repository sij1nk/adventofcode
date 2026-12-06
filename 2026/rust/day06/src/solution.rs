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
    let known_coords = BTreeMap::from([
        (1, (ref1.0, ref1.1)),
        (2, (ref2.0, ref2.1)),
        (3, (ref3.0, ref3.1)),
    ]);

    let conns = get_connections(lines)?;

    let corners = conns
        .iter()
        .filter(|&(_, to)| to.len() == 2)
        .map(|(k, _)| *k)
        .collect::<Vec<_>>();

    let possible_corner_coords = corners
        .iter()
        .flat_map(|&cid| {
            let ds = get_distances(cid, &conns);
            get_possible_coords(&ds, &known_coords)
        })
        .collect::<BTreeSet<_>>();

    println!("corners: {:?}", possible_corner_coords);

    let target_distances = get_distances(target, &conns);
    let possible_coords = get_possible_coords(&target_distances, &known_coords);

    println!("i2: {:?}", possible_coords);

    possible_coords
        .first()
        .map(|p| format!("{},{}", p.0, p.1))
        .ok_or_else(|| anyhow::anyhow!("there is no intersection"))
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
