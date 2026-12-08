use regex::regex;
use std::collections::{HashMap, HashSet};

type Id = String;

type Pos = (i32, i32);

type Known = HashMap<Id, Pos>;
type Follows = HashMap<Id, HashSet<Instruction>>;

#[derive(Eq, Hash, PartialEq, Clone)]
struct AtInstruction {
    id: Id,
    pos: Pos,
}

#[derive(Eq, Hash, PartialEq, Clone)]
struct FromInstruction {
    id: Id,
    from: Id,
    d: Pos,
}

#[derive(Eq, Hash, PartialEq, Clone)]
struct BetweenInstruction {
    id: Id,
    from: Id,
    to: Id,
}

#[derive(Eq, Hash, PartialEq, Clone)]
enum Instruction {
    At(AtInstruction),
    From(FromInstruction),
    Between(BetweenInstruction),
}

fn parse_num(s: &str) -> Option<i32> {
    s.trim_prefix('+').parse::<i32>().ok()
}

fn parse_at_ins(line: &str) -> Option<Instruction> {
    let re = regex!(r"^(.*) is at (.*),(.*)");

    let caps = re.captures(line)?;

    let id = caps[1].to_string();
    let x = parse_num(&caps[2])?;
    let y = parse_num(&caps[3])?;

    Some(Instruction::At(AtInstruction { id, pos: (x, y) }))
}

fn parse_from_ins(line: &str) -> Option<Instruction> {
    let re = regex!(r"^(.*) is (.*),(.*) from (.*)");

    let caps = re.captures(line)?;

    let id = caps[1].to_string();
    let dx = parse_num(&caps[2])?;
    let dy = parse_num(&caps[3])?;
    let from = caps[4].to_string();

    Some(Instruction::From(FromInstruction {
        id,
        from,
        d: (dx, dy),
    }))
}

fn parse_between_ins(line: &str) -> Option<Instruction> {
    let re = regex!(r"^(.*) is between (.*) and (.*)");

    let caps = re.captures(line)?;

    let id = caps[1].to_string();
    let from = caps[2].to_string();
    let to = caps[3].to_string();

    Some(Instruction::Between(BetweenInstruction { id, from, to }))
}

fn parse_instruction(line: &str) -> Option<Instruction> {
    parse_at_ins(line)
        .or(parse_from_ins(line))
        .or(parse_between_ins(line))
}

pub fn solve<'a, I, S>(lines: I, target: &str) -> anyhow::Result<String>
where
    I: IntoIterator<Item = &'a S>,
    S: AsRef<str> + 'a,
{
    let mut known: Known = HashMap::new();
    let mut follows: Follows = HashMap::new();

    for line in lines.into_iter().map(|l| l.as_ref()) {
        let ins = parse_instruction(line)
            .ok_or_else(|| anyhow::anyhow!("failed to parse instruction '{}'", line))?;

        if let Instruction::At(AtInstruction { id, pos }) = ins {
            known.insert(id.clone(), pos);
            seen.insert(id);
        } else if let Instruction::From(FromInstruction { ref from, .. }) = ins {
            follows.entry(from.clone()).or_default().insert(ins);
        } else if let Instruction::Between(BetweenInstruction {
            ref from, ref to, ..
        }) = ins
        {
            follows.entry(from.clone()).or_default().insert(ins.clone());
            follows.entry(to.clone()).or_default().insert(ins);
        }
    }

    while !known.contains_key(target) {
        let computable_ins = known
            .keys()
            .flat_map(|k| follows.get(k))
            .flatten()
            .collect::<Vec<_>>();

        for ins in computable_ins.iter() {
            if let Instruction::From(FromInstruction { id, from, d }) = ins {
                let from = known.get(from).expect("should be known");
                let pos = (from.0 + d.0, from.1 + d.1);
                if !seen.contains(id) {
                    known.insert(id.clone(), pos);
                    seen.insert(id.clone());
                }
            } else if let Instruction::Between(BetweenInstruction { id, from, to }) = ins {
                let Some(from) = known.get(from) else {
                    continue;
                };
                let Some(to) = known.get(to) else {
                    continue;
                };

                if !seen.contains(id) {
                    known.insert(id.clone(), ((from.0 + to.0) / 2, (from.1 + to.1) / 2));
                    seen.insert(id.clone());
                }
            }
        }
    }

    let target_pos = known.get(target).expect("should be computed now");

    Ok(format!("{},{}", target_pos.0, target_pos.1))
}

pub fn part1<'a, I, S>(lines: I) -> anyhow::Result<String>
where
    I: IntoIterator<Item = &'a S>,
    S: AsRef<str> + 'a,
{
    solve(lines, "SHOVEL")
}

pub fn part2<'a, I, S>(lines: I) -> anyhow::Result<String>
where
    I: IntoIterator<Item = &'a S>,
    S: AsRef<str> + 'a,
{
    solve(lines, "X")
}

#[cfg(test)]
mod tests {
    use super::*;

    static EXAMPLE: &[&str] = &[
        "A is at 10606,13707",
        "B is +17,-161 from A",
        "C is -91,+60 from D",
        "E is at 10379,13888",
        "G is +0,-0 from H",
        "SHOVEL is between F and C",
        "F is at 9960,13817",
        "D is between E and B",
    ];

    #[test]
    fn try_parse_at_ins_test() {
        let input = "A is at -10606,+13707";

        let ins = parse_at_ins(input).unwrap();
        let Instruction::At(AtInstruction { id, pos }) = ins else {
            panic!()
        };

        assert_eq!(id, "A".to_string());
        assert_eq!(pos.0, -10606);
        assert_eq!(pos.1, 13707);
    }

    #[test]
    fn try_parse_from_ins_test() {
        let input = "C is -91,+60 from D";

        let ins = parse_from_ins(input).unwrap();
        let Instruction::From(FromInstruction { id, from, d }) = ins else {
            panic!()
        };

        assert_eq!(id, "C".to_string());
        assert_eq!(from, "D".to_string());
        assert_eq!(d.0, -91);
        assert_eq!(d.1, 60);
    }

    #[test]
    fn try_parse_between_ins_test() {
        let input = "D is between E and B";

        let ins = parse_between_ins(input).unwrap();
        let Instruction::Between(BetweenInstruction { id, from, to }) = ins else {
            panic!()
        };

        assert_eq!(id, "D".to_string());
        assert_eq!(from, "E".to_string());
        assert_eq!(to, "B".to_string());
    }

    #[test]
    fn part1_test() {
        let result = part1(EXAMPLE).unwrap();

        assert_eq!(result, "10185,13797".to_string());
    }
}
