use std::collections::BTreeMap;

pub fn part1<'a, I, S>(lines: I) -> anyhow::Result<u32>
where
    I: IntoIterator<Item = &'a S>,
    S: AsRef<str> + 'a,
{
    let mut map = BTreeMap::<u32, Vec<u32>>::new();

    for (y, line) in lines.into_iter().map(|l| l.as_ref()).enumerate() {
        let y = y as u32;
        let xs = line
            .chars()
            .enumerate()
            .filter(|(_, c)| *c == '#')
            .map(|(x, _)| x as u32)
            .collect::<Vec<_>>();

        if xs.len() < 2 {
            continue;
        }

        map.insert(y, xs);
    }

    let mut count = 0;

    for (y, xs) in map.iter() {
        for (i, x1) in xs.iter().enumerate().take(xs.len() - 1) {
            for x2 in xs.iter().skip(i + 1) {
                let d = x2 - x1;
                if map
                    .get(&(y + d))
                    .map(|xs| xs.contains(x1) && xs.contains(x2))
                    .is_some_and(|b| b)
                {
                    count += 1;
                }
            }
        }
    }
    Ok(count)
}

pub fn part2<'a, I, S>(lines: I) -> anyhow::Result<u32>
where
    I: IntoIterator<Item = &'a S>,
    S: AsRef<str> + 'a,
{
    let mut map = BTreeMap::<u32, Vec<u32>>::new();

    let lines = lines.into_iter().map(|l| l.as_ref()).collect::<Vec<_>>();
    let y_max = lines.len() as u32;

    for (y, line) in lines.into_iter().enumerate() {
        let y = y as u32;
        let xs = line
            .chars()
            .enumerate()
            .filter(|(_, c)| *c == '#')
            .map(|(x, _)| x as u32)
            .collect::<Vec<_>>();

        map.insert(y, xs);
    }

    let mut count = 0;

    for (y, x) in map.iter().flat_map(|(y, xs)| xs.iter().map(|x| (*y, *x))) {
        // p1 = (x, y)
        let candidate_row_count = x + 1; // including current row
        let dmax = y_max - y - 1; // max distance of p2 (x_cand, y_cand) from p1

        for y_cand in y..y + candidate_row_count {
            let Some(xs) = map.get(&y_cand) else {
                continue;
            };

            for x_cand in xs.iter().filter(|&&x_cand| x_cand > x) {
                let xd = x_cand - x;
                let yd = y_cand - y;
                let d = xd + yd;

                if d > dmax {
                    continue;
                }

                let x3 = x_cand - yd;
                let y3 = y_cand + xd;

                let x4 = x3 - xd;
                let y4 = y3 - yd;

                if map.get(&y3).is_some_and(|xs| xs.contains(&x3))
                    && map.get(&y4).is_some_and(|xs| xs.contains(&x4))
                {
                    count += 1;
                }
            }
        }
    }

    Ok(count)
}

#[cfg(test)]
mod tests {

    use super::*;

    static EXAMPLE1: &[&str] = &["#.###", ".##.#", "##.##", ".#.#.", ".##.#"];
    static EXAMPLE2: &[&str] = &["#...#", ".....", "..#.#", ".....", "#.#.#"];
    static EXAMPLE3: &[&str] = &["#####", "#####", "#####", "#####", "#####"];
    static EXAMPLE4: &[&str] = &[
        "#..#..#", ".......", ".......", "#..#..#", ".......", ".......", "#..#..#",
    ];
    static EXAMPLE5: &[&str] = &[
        "..#....", "....#..", ".#....#", "...#...", "#....#.", "..#....", "....#..",
    ];
    static EXAMPLE6: &[&str] = &[".#...", "....#", ".....", "#....", "...#."];
    static EXAMPLE7: &[&str] = &["..#..", ".....", "#...#", ".....", "..#.."];
    static EXAMPLE8: &[&str] = &[
        "#######", "#######", "#######", "#######", "#######", "#######", "#######",
    ];
    #[test]
    fn part1_test() {
        let result1 = part1(EXAMPLE1).unwrap();
        let result2 = part1(EXAMPLE2).unwrap();
        let result3 = part1(EXAMPLE3).unwrap();

        assert_eq!(result1, 1);
        assert_eq!(result2, 2);
        assert_eq!(result3, 30);
    }

    macro_rules! p2tests {
        ($($name:ident: $value:expr,)*) => {
        $(
            #[test]
            fn $name() {
                let (input, expected) = $value;
                assert_eq!(part2(input).unwrap(), expected);
            }
        )*
        }
    }

    p2tests! {
        t1: (EXAMPLE1, 5),
        t4: (EXAMPLE4, 6),
        t5: (EXAMPLE5, 6),
        t6: (EXAMPLE6, 1),
        t7: (EXAMPLE7, 1),
        t3: (EXAMPLE8, 196),
    }
}
