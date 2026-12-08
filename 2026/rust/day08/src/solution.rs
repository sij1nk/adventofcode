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

fn solve(input: Input, start_plus: u64) -> anyhow::Result<String> {
    let Input {
        seed,
        start,
        length,
    } = input;
    let start = start + start_plus;
    let seed_len = seed.len() as u64;

    let range = (start - 1)..(start + length - 1);

    Ok(range
        .into_iter()
        .map(|mut x| {
            while x > seed_len - 1 {
                x = backtrack(x, seed_len);
            }
            seed.chars().nth(x as usize).unwrap()
        })
        .collect::<String>())
}

pub fn part1<'a, I, S>(lines: I) -> anyhow::Result<String>
where
    I: IntoIterator<Item = &'a S>,
    S: AsRef<str> + 'a,
{
    let input = parse_input(lines)?;
    solve(input, 0)
}

pub fn part2<'a, I, S>(lines: I) -> anyhow::Result<String>
where
    I: IntoIterator<Item = &'a S>,
    S: AsRef<str> + 'a,
{
    let input = parse_input(lines)?;
    solve(input, 100000000000000)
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
    fn backtrack_test() {
        assert_eq!(backtrack(20, 5), 10);
        assert_eq!(backtrack(25, 5), 5);
    }

    #[test]
    fn part2_test() {
        let result = part2(EXAMPLE).unwrap();

        assert_eq!(result, "edebcaac".to_string());
    }
}
