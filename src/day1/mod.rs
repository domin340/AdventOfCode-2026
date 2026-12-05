use itertools::Itertools;

pub fn run() {
    let ids: Vec<u16> = std::fs::read_to_string("./puzzles/day01.txt")
        .unwrap()
        .lines()
        .filter_map(|l| l.parse().ok())
        .sorted()
        .collect::<Vec<u16>>()
        .chunk_by(|a, b| a == b)
        .map(|chunk| (chunk[0], chunk.len()))
        .sorted_by(|a, b| a.1.cmp(&b.1))
        .map(|v| v.0)
        .collect();

    let most_common: usize = ids[ids.len() - 3..]
        .iter()
        .copied()
        .map(usize::from)
        .product();
    println!("part 1 solution is: {most_common}");

    let least_common: usize = ids[0..3].iter().copied().map(usize::from).product();
    println!("part 2 solution is: {least_common}");
}
