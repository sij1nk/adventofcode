#[derive(Clone, Debug)]
struct Input {
    seed: String,
    start: u64,
    length: u64,
}

fn parse_input<'a, I, S>(lines: I) -> anyhow::Result<Input>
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
        .parse::<u64>()?;
    let length = lines
        .next()
        .expect("length line exists")
        .split_once(':')
        .expect("can split length line")
        .1
        .trim()
        .parse::<u64>()?;

    let s = seed.to_string();

    Ok(Input {
        seed: s,
        start,
        length,
    })
}

fn backtrack(x: u64, seed_len: u64) -> u64 {
    let step_i = (1 + 4 * 2 * (x - seed_len)).isqrt().div_ceil(2);
    let copy_start = (step_i * (step_i - 1)) / 2 + seed_len;
    let offset = step_i - (x - copy_start) - 1;
    step_i + offset - 1
}

pub fn part1<'a, I, S>(lines: I) -> anyhow::Result<String>
where
    I: IntoIterator<Item = &'a S>,
    S: AsRef<str> + 'a,
{
    let Input {
        seed,
        start,
        length,
    } = parse_input(lines)?;
    let seed_len = seed.len() as u64;

    let mut result = Vec::<char>::with_capacity(length as usize);

    for mut x in (start - 1)..(start + length - 1) {
        while x > seed_len - 1 {
            x = backtrack(x, seed_len);
        }
        result.push(seed.chars().nth(x as usize).unwrap());
    }

    Ok(result.into_iter().collect())
}

pub fn part2<'a, I, S>(lines: I) -> anyhow::Result<String>
where
    I: IntoIterator<Item = &'a S>,
    S: AsRef<str> + 'a,
{
    let Input {
        seed,
        start,
        length,
    } = parse_input(lines)?;
    let start = start + 100000000000000;
    let seed_len = seed.len() as u64;

    let mut result = Vec::<char>::with_capacity(length as usize);

    for mut x in (start - 1)..(start + length - 1) {
        while x > seed_len - 1 {
            x = backtrack(x, seed_len);
        }
        result.push(seed.chars().nth(x as usize).unwrap());
    }

    Ok(result.into_iter().collect())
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
    fn deduce_test() {
        assert_eq!(backtrack(20, 5), 10);
        assert_eq!(backtrack(25, 5), 5);
    }

    #[test]
    fn part2_test() {
        let result = part2(EXAMPLE).unwrap();

        assert_eq!(result, "edebcaac".to_string());
    }
}
