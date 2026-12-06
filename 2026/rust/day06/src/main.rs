use day06::{read_input, solution};

fn main() -> anyhow::Result<()> {
    let input = read_input()?;

    println!("Day 06");
    println!("{:?}", solution::part1(&input));
    println!(
        "{:?}",
        solution::part2(&input, 2026, (47, 30), (29, 59), (56, 35))
    );

    Ok(())
}
