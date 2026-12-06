pub fn run() {
    let map = TreeMap::try_from_file("./puzzles/day03.txt").unwrap();
}

struct TreeMap {
    s: String,
    width: usize,
}

impl TreeMap {
    fn new(s: String, width: usize) -> Self {
        Self { s, width }
    }

    fn try_from_file(path: &str) -> std::io::Result<Self> {
        let s = std::fs::read_to_string(path)?;
        let map_width = s.lines().next().unwrap().len();
        Ok(Self::new(s, map_width))
    }
}

impl std::ops::Index<usize> for TreeMap {
    type Output = [u8];

    fn index(&self, index: usize) -> &Self::Output {
        self.row(index)
    }
}

impl std::ops::Index<(usize, usize)> for TreeMap {
    type Output = u8;

    fn index(&self, index: (usize, usize)) -> &Self::Output {
        self.cell(index.0, index.1)
    }
}

impl Rows for TreeMap {
    type Cell = u8;

    fn row(&self, n: usize) -> &[Self::Cell] {
        let offset = self.width * n;
        self.s[offset..(offset + self.width)].as_bytes()
    }

    fn cell(&self, row: usize, column: usize) -> &Self::Cell {
        let offset = self.width * row;
        &self.s.as_bytes()[offset + column]
    }
}

trait Rows {
    type Cell;

    fn row(&self, n: usize) -> &[Self::Cell];
    fn cell(&self, row: usize, column: usize) -> &Self::Cell;
}
