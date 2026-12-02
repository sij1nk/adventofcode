use std::collections::BTreeMap;

fn char_to_i(c: char) -> u32 {
    // roygbv
    match c {
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        'r' => 6,
        _ => panic!("char should be one of roygbv"),
    }
}

pub fn part1<'a, I, S>(lines: I) -> anyhow::Result<u32>
where
    I: IntoIterator<Item = &'a S>,
    S: AsRef<str> + 'a,
{
    let mut total = 0;
    let mut curr = 0;
    let l = 6;

    let line = lines
        .into_iter()
        .map(|s| s.as_ref())
        .next()
        .ok_or(anyhow::anyhow!("missing input"))?;

    for c in line.chars() {
        let i = char_to_i(c);
        let d = i.abs_diff(curr);
        if i > curr {
            total += d;
        } else {
            total += l - d;
        }

        curr = i;
    }

    Ok(total)
}

pub fn part2<'a, I, S>(lines: I) -> anyhow::Result<u32>
where
    I: IntoIterator<Item = &'a S>,
    S: AsRef<str> + 'a,
{
    let mut total = 0;
    let mut curr = 0;
    let l = 6;

    let line = lines
        .into_iter()
        .map(|s| s.as_ref())
        .next()
        .ok_or(anyhow::anyhow!("missing input"))?;

    let mut input = BTreeMap::<u32, u32>::new();

    for c in line.chars() {
        let i = char_to_i(c);
        *input.entry(i).or_default() += 1;
    }

    for i in (1..=6).rev() {
        let n = input.get(&i).copied().unwrap_or_default();
        if n > 0 {
            let d = i.abs_diff(curr);
            if i > curr {
                total += d;
            } else {
                total += l - d;
            }
            total += l * (n - 1);
            curr = i;
        }
    }

    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    static EXAMPLE1: &[&str] = &["obbvb"];
    static EXAMPLE2: &[&str] = &["roygbv"];
    static EXAMPLE3: &[&str] = &["vbgyor"];
    static EXAMPLE4: &[&str] = &["vvvvvv"];

    #[test]
    fn part1_test() {
        let result1 = part1(EXAMPLE1).unwrap();
        let result2 = part1(EXAMPLE2).unwrap();
        let result3 = part1(EXAMPLE3).unwrap();
        let result4 = part1(EXAMPLE4).unwrap();

        assert_eq!(result1, 16);
        assert_eq!(result2, 11);
        assert_eq!(result3, 30);
        assert_eq!(result4, 35);
    }

    static EXAMPLE5: &[&str] = &["rybryb"];
    static EXAMPLE6: &[&str] = &["vrvbvg"];
    static EXAMPLE7: &[&str] = &["groovyyoyo"];
    static EXAMPLE8: &[&str] = &["roygbvroygbvroygbv"];

    #[test]
    fn part2_test() {
        let result5 = part2(EXAMPLE5).unwrap();
        let result6 = part2(EXAMPLE6).unwrap();
        let result7 = part2(EXAMPLE7).unwrap();
        let result8 = part2(EXAMPLE8).unwrap();

        assert_eq!(result5, 32);
        assert_eq!(result6, 33);
        assert_eq!(result7, 55);
        assert_eq!(result8, 103);
    }
}
