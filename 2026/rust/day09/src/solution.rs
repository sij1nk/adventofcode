use std::fmt;

#[derive(Debug, Clone)]
struct Grid {
    inner: Vec<Vec<Tile>>,
}

impl Grid {
    fn new(height_hint: usize) -> Self {
        Self {
            inner: Vec::with_capacity(height_hint),
        }
    }

    fn add_row(&mut self, row: Vec<Tile>) {
        self.inner.push(row);
    }
}

impl fmt::Display for Grid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in self.inner.iter() {
            for tile in row.iter() {
                write!(f, "{}", tile)?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone)]
enum Tile {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    BottomRight,
    BottomLeft,
    TopRight,
    TopLeft,
}

impl TryFrom<char> for Tile {
    type Error = anyhow::Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        let t = match value {
            '#' => Self::Obstruction,
            '.' => Self::Damaged,
            '|' => Self::Vertical,
            '-' => Self::Horizontal,
            'F' => Self::BottomRight,
            '7' => Self::BottomLeft,
            'L' => Self::TopRight,
            'J' => Self::TopLeft,
            _ => return Err(anyhow::anyhow!("unrecognized tile: {}", value)),
        };

        Ok(t)
    }
}

impl fmt::Display for Tile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::Obstruction => write!(f, "#"),
            Self::Damaged => write!(f, "."),
            Self::Vertical => write!(f, "│"),
            Self::Horizontal => write!(f, "─"),
            Self::BottomRight => write!(f, "┌"),
            Self::BottomLeft => write!(f, "┐"),
            Self::TopRight => write!(f, "└"),
            Self::TopLeft => write!(f, "┘"),
        }
    }
}

pub fn part1(lines: &[impl AsRef<str>]) -> anyhow::Result<u32>
where
{
    let grid_h = lines.len();
    let mut grid = Grid::new(grid_h);

    for line in lines.iter().map(|l| l.as_ref()) {
        let row = line
            .chars()
            .map(Tile::try_from)
            .collect::<anyhow::Result<Vec<_>>>()?;
        grid.add_row(row);
    }

    // fill in:
    // - . with 0 trace going into it + exactly 2 free neighbor
    // - . with 1 trace going into it + exactly 1 free neighbor
    // - . with 2 trace going into it + exactly 0 free neihgbor

    // fill in corners, then:
    // - go through grid in passes, keep track of revealed traces
    // - if pass N has same number of revealed traces as pass N-1, stop
    // - only check neighbors of revealed traces?

    println!("{}", grid);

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
        "..........",
        ".|.F..|...",
        "..|....-..",
        "...L.F-..J",
        "L...#...-.",
        ".....-...|",
        "..7#L..|..",
        "|.........",
        "..||..-.-.",
        "..........",
    ];

    #[test]
    fn part1_test() {
        let result = part1(EXAMPLE).unwrap();

        assert_eq!(result, 1853455);
    }

    #[test]
    fn part2_test() {
        let result = part2(EXAMPLE).unwrap();

        assert_eq!(result, 0);
    }
}
