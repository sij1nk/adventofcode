use std::{
    collections::{BTreeSet, HashSet},
    iter,
};

use itertools::Itertools;

fn add(n: u32, other: u32) -> u32 {
    if n == 0 {
        other
    } else {
        n * 10 + other
    }
}

fn mul(n: u32, other: u32) -> u32 {
    n * other
}

fn div(n: u32, other: u32) -> u32 {
    n / other
}

fn replace(n: u32, from: u32, to: u32) -> u32 {
    let n_str = n.to_string();
    let replaced_str = n_str.replace(&from.to_string(), &to.to_string());

    replaced_str.parse::<u32>().unwrap()
}

fn oct(n: u32) -> u32 {
    let octal_str = format!("{:o}", n);

    octal_str.parse::<u32>().unwrap()
}

fn bksp(n: u32) -> u32 {
    n / 10
}

fn parse_op(op_str: &str) -> anyhow::Result<Op> {
    let op: Op = if let Ok(num) = op_str.parse::<u32>() {
        Box::new(move |n| add(n, num))
    } else if let Some(num) = op_str
        .strip_prefix('*')
        .and_then(|num_str| num_str.parse::<u32>().ok())
    {
        Box::new(move |n| mul(n, num))
    } else if let Some(num) = op_str
        .strip_prefix('/')
        .and_then(|num_str| num_str.parse::<u32>().ok())
    {
        Box::new(move |n| div(n, num))
    } else if op_str.contains("->") {
        let n1 = op_str.chars().next().unwrap().to_digit(10).unwrap();
        let n2 = op_str.chars().last().unwrap().to_digit(10).unwrap();
        Box::new(move |n| replace(n, n1, n2))
    } else if op_str == "oct" {
        Box::new(oct)
    } else if op_str == "bksp" {
        Box::new(bksp)
    } else {
        anyhow::bail!("failed to parse op: '{}'", op_str);
    };

    Ok(Box::new(op))
}

type Op = Box<dyn Fn(u32) -> u32>;

pub fn part1<'a, I, S>(lines: I) -> anyhow::Result<u32>
where
    I: IntoIterator<Item = &'a S>,
    S: AsRef<str> + 'a,
{
    let line = lines.into_iter().map(|l| l.as_ref()).next().unwrap();
    let ops = line
        .replace(['[', ']'], "")
        .split_whitespace()
        .map(parse_op)
        .collect::<anyhow::Result<Vec<_>>>()?;

    let nums = iter::repeat_n(ops.iter(), 3)
        .flatten()
        .permutations(3)
        .map(|ops| {
            let op1 = ops[0];
            let op2 = ops[1];
            let op3 = ops[2];

            op1(op2(op3(0)))
        })
        .collect::<HashSet<_>>();

    Ok(nums.iter().sum())
}

pub fn part2<'a, I, S>(lines: I) -> anyhow::Result<u32>
where
    I: IntoIterator<Item = &'a S>,
    S: AsRef<str> + 'a,
{
    let line = lines.into_iter().map(|l| l.as_ref()).next().unwrap();
    let ops = line
        .replace(['[', ']'], "")
        .split_whitespace()
        .map(parse_op)
        .collect::<anyhow::Result<Vec<_>>>()?;

    let mut seen = BTreeSet::from([0]);
    let mut buf = vec![0];

    while !buf.is_empty() {
        let n = buf.remove(buf.len() - 1);
        for op in ops.iter() {
            let new = op(n);
            if new == n || seen.contains(&new) || new >= 10000 {
                continue;
            }
            buf.push(new);
            seen.insert(new);
        }
    }

    Ok(seen.iter().sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    static EXAMPLE: &[&str] = &["[9] [*9] [/2] [1->9] [oct] [bksp]"];

    #[test]
    fn part1_test() {
        let result = part1(EXAMPLE).unwrap();

        assert_eq!(result, 4268);
    }

    #[test]
    fn part2_test() {
        let result = part2(EXAMPLE).unwrap();

        assert_eq!(result, 35332647);
    }
}
