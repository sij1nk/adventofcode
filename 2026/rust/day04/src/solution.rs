fn trim_str(s: &str) -> &str {
    s.trim_start_matches('?').trim_end_matches('?')
}

fn process_str(s: &str) -> u32 {
    if s.len() <= 1 {
        return 1;
    }

    'outer: for chunk_size in 1..=s.len() {
        let mut word = s[0..chunk_size].chars().collect::<Vec<_>>();

        for (i, c) in s[chunk_size..s.len()].chars().enumerate() {
            if c == '?' {
                continue;
            }
            let ci = i % chunk_size;
            let word_c = word.get_mut(ci).unwrap();
            if *word_c == '?' {
                *word_c = c;
                continue;
            }

            if c != *word_c {
                continue 'outer;
            }
        }
        return chunk_size as u32;
    }

    unreachable!()
}

pub fn part1<'a, I, S>(lines: I) -> anyhow::Result<u32>
where
    I: IntoIterator<Item = &'a S>,
    S: AsRef<str> + 'a,
{
    Ok(lines
        .into_iter()
        .map(|l| l.as_ref())
        .map(trim_str)
        .map(process_str)
        .sum())
}

pub fn part2<'a, I, S>(lines: I) -> anyhow::Result<u32>
where
    I: IntoIterator<Item = &'a S>,
    S: AsRef<str> + 'a,
{
    let line = lines
        .into_iter()
        .map(|l| l.as_ref())
        .collect::<Vec<_>>()
        .join("");

    Ok(process_str(&line))
}

#[cfg(test)]
mod tests {
    use super::*;

    static EXAMPLE1: &[&str] = &["rgbrgbrgbr"];
    static EXAMPLE2: &[&str] = &["?rv"];
    static EXAMPLE3: &[&str] = &["o??v???y"];
    static EXAMPLE4: &[&str] = &["??bg?v??"];
    static EXAMPLE5: &[&str] = &["??b?????"];
    static EXAMPLE6: &[&str] = &["???"];

    macro_rules! p1tests {
        ($($name:ident: $value:expr,)*) => {
        $(
            #[test]
            fn $name() {
                let (input, expected) = $value;
                assert_eq!(part1(input).unwrap(), expected);
            }
        )*
        }
    }

    p1tests! {
        t1: (EXAMPLE1, 3),
        t2: (EXAMPLE2, 2),
        t3: (EXAMPLE3, 5),
        t4: (EXAMPLE4, 4),
        t5: (EXAMPLE5, 1),
        t6: (EXAMPLE6, 1),
    }

    static EXAMPLE7: &[&str] = &[
        "rro??", "?g", "?g???", "??r?????", "??g?", "??", "yy?v?o", "???v", "b?g??", "?y??v?or",
        "????r?o", "??", "?????", "?r??v?r",
    ];

    #[test]
    fn part2_test() {
        let result = part2(EXAMPLE7).unwrap();

        assert_eq!(result, 16);
    }
}
