use std::collections::BTreeMap;

pub fn part1<'a, I, S>(lines: I) -> anyhow::Result<u32>
where
    I: IntoIterator<Item = &'a S>,
    S: AsRef<str> + 'a,
{
    let mut map = BTreeMap::<u32, u32>::new();

    for line in lines.into_iter().map(|l| l.as_ref()) {
        let num = line.parse::<u32>()?;

        *map.entry(num).or_default() += 1;
    }

    let mut vec = map.iter().collect::<Vec<_>>();
    vec.sort_by_key(|(_, v1)| *v1);
    vec.reverse();

    let product = vec[0].0 * vec[1].0 * vec[2].0;

    Ok(product)
}

pub fn part2<'a, I, S>(lines: I) -> anyhow::Result<u32>
where
    I: IntoIterator<Item = &'a S>,
    S: AsRef<str> + 'a,
{
    let mut map = BTreeMap::<u32, u32>::new();

    for line in lines.into_iter().map(|l| l.as_ref()) {
        let num = line.parse::<u32>()?;

        *map.entry(num).or_default() += 1;
    }

    let mut vec = map.iter().collect::<Vec<_>>();
    vec.sort_by_key(|(_, v1)| *v1);

    let product = vec[0].0 * vec[1].0 * vec[2].0;

    Ok(product)
}

#[cfg(test)]
mod tests {
    use super::*;

    static EXAMPLE: &[&str] = &[
        "57", "57", "55", "57", "76", "78", "57", "45", "43", "78", "43", "76", "43", "78", "57",
        "45", "57", "76", "43", "43", "76",
    ];

    #[test]
    fn part1_test() {
        let result = part1(EXAMPLE).unwrap();

        assert_eq!(result, 186276);
    }

    #[test]
    fn part2_test() {
        let result = part2(EXAMPLE).unwrap();

        assert_eq!(result, 193050);
    }
}
