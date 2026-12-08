pub fn part1<'a, I, S>(lines: I) -> anyhow::Result<String>
where
    I: IntoIterator<Item = &'a S>,
    S: AsRef<str> + 'a,
{
    let mut lines = lines.into_iter().map(|l| l.as_ref());
    let seed = lines
        .next()
        .expect("seed line exists")
        .split_once(':')
        .expect("can split seed line")
        .1
        .trim();
    let start = lines
        .next()
        .expect("start line exists")
        .split_once(':')
        .expect("can split start line")
        .1
        .trim()
        .parse::<u32>()?;
    let length = lines
        .next()
        .expect("length line exists")
        .split_once(':')
        .expect("can split length line")
        .1
        .trim()
        .parse::<u32>()?;

    let mut s = seed.to_string();
    let mut n = 1;

    while (s.len() as u32) < start + length {
        let word = &s[n - 1..n + n - 1].chars().rev().collect::<String>();
        s = s + word;
        n += 1;
    }

    Ok(s[((start - 1) as usize)..((start + length - 1) as usize)].to_string())
}

pub fn part2<'a, I, S>(lines: I) -> anyhow::Result<String>
where
    I: IntoIterator<Item = &'a S>,
    S: AsRef<str> + 'a,
{
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    static EXAMPLE: &[&str] = &["Seed: abcde", "Password start: 60", "Password length: 8"];

    #[test]
    fn part1_test() {
        let result = part1(EXAMPLE).unwrap();

        assert_eq!(result, "dceacbed".to_string());
    }

    #[test]
    fn part2_test() {
        let result = part2(EXAMPLE).unwrap();

        assert_eq!(result, "edebcaac".to_string());
    }
}
