use std::fmt;

use itertools::Itertools;
use smallvec::SmallVec;

#[derive(Debug, Clone)]
struct Grid {
    inner: Vec<Vec<Tile>>, // list of rows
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

    fn get_tile(&self, x: usize, y: usize) -> Option<&Tile> {
        let row = self.inner.get(y)?;
        row.get(x)
    }

    fn get_tile_mut(&mut self, x: usize, y: usize) -> Option<&mut Tile> {
        let row = self.inner.get_mut(y)?;
        row.get_mut(x)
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Side {
    Up,
    Down,
    Left,
    Right,
}

impl Side {
    fn opposite(&self) -> Side {
        match self {
            Side::Up => Side::Down,
            Side::Down => Side::Up,
            Side::Left => Side::Right,
            Side::Right => Side::Left,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Tile {
    Obstruction,
    Damaged,
    Known([Side; 2]),
}

impl Tile {
    fn get_print_time(&self) -> Option<u64> {
        match self {
            Self::Known([Side::Up, Side::Down]) => Some(2),
            Self::Known([Side::Left, Side::Right]) => Some(3),
            Self::Known([Side::Down, Side::Right]) => Some(5),
            Self::Known([Side::Down, Side::Left]) => Some(7),
            Self::Known([Side::Up, Side::Right]) => Some(11),
            Self::Known([Side::Up, Side::Left]) => Some(13),
            _ => None,
        }
    }
}

impl TryFrom<char> for Tile {
    type Error = anyhow::Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        let t = match value {
            '#' => Self::Obstruction,
            '.' => Self::Damaged,
            '|' => Self::Known([Side::Up, Side::Down]),
            '-' => Self::Known([Side::Left, Side::Right]),
            'F' => Self::Known([Side::Down, Side::Right]),
            '7' => Self::Known([Side::Down, Side::Left]),
            'L' => Self::Known([Side::Up, Side::Right]),
            'J' => Self::Known([Side::Up, Side::Left]),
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
            Self::Known([Side::Up, Side::Down]) => write!(f, "│"),
            Self::Known([Side::Left, Side::Right]) => write!(f, "─"),
            Self::Known([Side::Down, Side::Right]) => write!(f, "┌"),
            Self::Known([Side::Down, Side::Left]) => write!(f, "┐"),
            Self::Known([Side::Up, Side::Right]) => write!(f, "└"),
            Self::Known([Side::Up, Side::Left]) => write!(f, "┘"),
            _ => panic!("Unrecognized tile: {:?}", self),
        }
    }
}

#[derive(Debug, Clone)]
struct Neighbor {
    dx: i32,
    dy: i32,
    connectable: Side,
}
const NEIGHBOR_LEFT: Neighbor = Neighbor {
    dx: -1,
    dy: 0,
    connectable: Side::Right,
};
const NEIGHBOR_RIGHT: Neighbor = Neighbor {
    dx: 1,
    dy: 0,
    connectable: Side::Left,
};
const NEIGHBOR_UP: Neighbor = Neighbor {
    dx: 0,
    dy: -1,
    connectable: Side::Down,
};
const NEIGHBOR_DOWN: Neighbor = Neighbor {
    dx: 0,
    dy: 1,
    connectable: Side::Up,
};
const NEIGHBORS: [Neighbor; 4] = [NEIGHBOR_LEFT, NEIGHBOR_RIGHT, NEIGHBOR_UP, NEIGHBOR_DOWN];

type Connectable = (Tile, Side);

fn fill(x: usize, y: usize, grid: &Grid) -> Option<Tile> {
    let connectables: SmallVec<[Connectable; 4]> = NEIGHBORS
        .iter()
        .filter_map(|n| {
            let nx = (x as i32).checked_add(n.dx)? as usize;
            let ny = (y as i32).checked_add(n.dy)? as usize;

            let neighbor = *grid.get_tile(nx, ny)?;
            let is_connectable = match neighbor {
                Tile::Damaged => true,
                Tile::Known(sides) if sides.contains(&n.connectable) => true,
                _ => false,
            };

            if is_connectable {
                Some((neighbor, n.connectable.opposite()))
            } else {
                None
            }
        })
        .collect::<SmallVec<_>>();

    let damaged_connectables: SmallVec<[Connectable; 4]> = connectables
        .iter()
        .copied()
        .filter(|(c, _)| *c == Tile::Damaged)
        .collect();

    let known_connectables: SmallVec<[Connectable; 4]> = connectables
        .iter()
        .copied()
        .filter(|(c, _)| matches!(*c, Tile::Known(_)))
        .collect();

    let mut to_connect = if known_connectables.len() == 2 {
        Some([known_connectables[0], known_connectables[1]])
    } else if known_connectables.len() == 1 && damaged_connectables.len() == 1 {
        Some([known_connectables[0], damaged_connectables[0]])
    } else if known_connectables.is_empty() && damaged_connectables.len() == 2 {
        Some([damaged_connectables[0], damaged_connectables[1]])
    } else {
        None
    }?
    .map(|(_, s)| s);

    to_connect.sort();

    Some(Tile::Known(to_connect))
}

pub fn part1(lines: &[impl AsRef<str>]) -> anyhow::Result<u64>
where
{
    let grid_h = lines.len();
    let grid_w = lines[0].as_ref().len();
    let mut grid = Grid::new(grid_h);

    for line in lines.iter().map(|l| l.as_ref()) {
        let row = line
            .chars()
            .map(Tile::try_from)
            .collect::<anyhow::Result<Vec<_>>>()?;
        grid.add_row(row);
    }

    let all_coords = (0..grid_h).cartesian_product(0..grid_w).collect::<Vec<_>>();

    loop {
        let mut filled = false;
        for (y, x) in all_coords.iter().copied() {
            let tile = grid.get_tile(x, y).expect("x and y are in bounds");
            if *tile != Tile::Damaged {
                continue;
            }
            if let Some(new_tile) = fill(x, y, &grid) {
                let tile = grid.get_tile_mut(x, y).expect("x and y are in bounds");
                *tile = new_tile;
                filled = true;
            }
        }

        if !filled {
            break;
        }
    }

    let print_time = all_coords
        .iter()
        .copied()
        .filter_map(|(y, x)| {
            grid.get_tile(x, y).and_then(|t| {
                t.get_print_time()
                    .map(|pt| pt * ((1 + y + 1000 * x) as u64))
            })
        })
        .sum();

    Ok(print_time)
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

    static EXAMPLE1: &[&str] = &["F-7", "|#|", "L-J"];

    static EXAMPLE2: &[&str] = &[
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
    fn part1_test_1() {
        let result = part1(EXAMPLE1).unwrap();

        assert_eq!(result, 50104);
    }

    #[test]
    fn part1_test_2() {
        let result = part1(EXAMPLE2).unwrap();

        assert_eq!(result, 1853455);
    }

    #[test]
    fn part2_test() {
        let result = part2(EXAMPLE1).unwrap();

        assert_eq!(result, 0);
    }
}
