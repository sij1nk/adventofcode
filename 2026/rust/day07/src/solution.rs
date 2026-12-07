use regex::{regex, Regex};
use std::collections::HashMap;

type Id = String;

type Pos = (i32, i32);

type Known = HashMap<Id, Pos>;

struct AtInstruction {
    id: Id,
    pos: Pos,
}

struct FromInstruction {
    id: Id,
    from: Id,
    d: Pos,
}

struct BetweenInstruction {
    id: Id,
    from: Id,
    to: Id,
}

enum Instruction {
    At(AtInstruction),
    From(FromInstruction),
    Between(BetweenInstruction),
}

fn parse_num(s: &str) -> Option<i32> {
    s.trim_prefix('+').parse::<i32>().ok()
}

fn try_parse_at_ins(line: &str) -> Option<AtInstruction> {
    let re = regex!(r"^(.*) is at (.*),(.*)");

    let caps = re.captures(line)?;

    println!("{:?}", caps);

    let id = caps[1].to_string();
    let x = parse_num(&caps[2])?;
    let y = parse_num(&caps[3])?;

    Some(AtInstruction { id, pos: (x, y) })
}

fn try_parse_from_ins(line: &str) -> Option<FromInstruction> {
    let re = regex!(r"^(.*) is (.*),(.*) from (.*)");

    let caps = re.captures(line)?;

    println!("{:?}", caps);

    let id = caps[1].to_string();
    let dx = parse_num(&caps[2])?;
    let dy = parse_num(&caps[3])?;
    let from = caps[4].to_string();

    Some(FromInstruction {
        id,
        from,
        d: (dx, dy),
    })
}

fn try_parse_between_ins(line: &str) -> Option<BetweenInstruction> {
    let re = regex!(r"^(.*) is between (.*) and (.*)");

    let caps = re.captures(line)?;

    println!("{:?}", caps);

    let id = caps[1].to_string();
    let from = caps[2].to_string();
    let to = caps[3].to_string();

    Some(BetweenInstruction { id, from, to })
}

fn parse_op(line: &str) -> Option<Instruction> {
    todo!()
}

pub fn part1<'a, I, S>(lines: I) -> anyhow::Result<String>
where
    I: IntoIterator<Item = &'a S>,
    S: AsRef<str> + 'a,
{
    let mut known: Known = HashMap::new();
    // "A is at 10606,13707",
    // "C is -91,+60 from D",
    // "D is between E and B",

    let between_re = Regex::new(r"^(.*) is between (.*) and (.*)").unwrap();

    for line in lines.into_iter().map(|l| l.as_ref()) {}

    todo!()
}

pub fn part2<'a, I, S>(lines: I) -> anyhow::Result<u32>
where
    I: IntoIterator<Item = &'a S>,
    S: AsRef<str> + 'a,
{
    todo!()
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

        let ins = try_parse_at_ins(input).unwrap();

        assert_eq!(ins.id, "A".to_string());
        assert_eq!(ins.pos.0, -10606);
        assert_eq!(ins.pos.1, 13707);
    }

    #[test]
    fn try_parse_from_ins_test() {
        let input = "C is -91,+60 from D";

        let ins = try_parse_from_ins(input).unwrap();

        assert_eq!(ins.id, "C".to_string());
        assert_eq!(ins.from, "D".to_string());
        assert_eq!(ins.d.0, -91);
        assert_eq!(ins.d.1, 60);
    }

    #[test]
    fn try_parse_between_ins_test() {
        let input = "D is between E and B";

        let ins = try_parse_between_ins(input).unwrap();

        assert_eq!(ins.id, "D".to_string());
        assert_eq!(ins.from, "E".to_string());
        assert_eq!(ins.to, "B".to_string());
    }

    #[test]
    fn part1_test() {
        let result = part1(EXAMPLE).unwrap();

        assert_eq!(result, "10185,13797".to_string());
    }

    #[test]
    fn part2_test() {
        let result = part2(EXAMPLE).unwrap();

        assert_eq!(result, 0);
    }
}
