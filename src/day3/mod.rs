pub fn run() {
    let map = TreeMap::try_from_file("./puzzles/day03.txt").unwrap();
    let squares = find_natural_tree_squares(&map);
    println!("part 1 solution is: {squares}");
}

const TREE_BYTE: u8 = b'#';

fn find_natural_tree_squares(map: &TreeMap) -> usize {
    let mut squares = 0;

    for (row_idx, row) in map.rows().enumerate() {
        for tree_idx in row
            .iter()
            .enumerate()
            .filter_map(|(idx, &cell)| if cell == TREE_BYTE { Some(idx) } else { None })
        {
            // another tree close by and start from the next character
            let start_idx = tree_idx.saturating_add(1).min(map.width());
            let trees_onward_iter = row
                .iter()
                .enumerate()
                .skip(start_idx)
                .filter_map(|(idx, &cell)| if cell == TREE_BYTE { Some(idx) } else { None });

            for another_tree_idx in trees_onward_iter {
                // found the tree, check whether it also exists in 2 more positions
                let distance = another_tree_idx - tree_idx;

                if let Some(target_row) = map.row(row_idx + distance)
                    && target_row[tree_idx] == TREE_BYTE
                    && target_row[another_tree_idx] == TREE_BYTE
                {
                    squares += 1;
                }
            }
        }
    }

    squares
}

struct TreeMap {
    /// This property could be optimized by making it a `&str` and owning another property
    /// called line_width that is the length of the line including newlines.
    /// Then calculate rows offset using line_width instead of width.
    ///
    /// However, having it as a String is just much simpler to grasp and
    /// I don't waste time on writing more boilerplate code to make it.
    rows: Vec<String>,
    width: usize,
}

impl TreeMap {
    fn new(s: &str) -> Self {
        assert!(!s.is_empty(), "given str mustn't be empty");
        let rows: Vec<String> = s.lines().map(String::from).collect();
        let width = rows[0].len();
        Self { rows, width }
    }

    fn width(&self) -> usize {
        self.width
    }

    fn rows(&self) -> impl Iterator<Item = &[u8]> {
        self.rows.iter().map(|v| v.as_bytes())
    }

    fn try_from_file(path: &str) -> std::io::Result<Self> {
        let s = std::fs::read_to_string(path)?;
        Ok(Self::new(&s))
    }

    fn row(&self, n: usize) -> Option<&[u8]> {
        self.rows.get(n).map(|v| v.as_bytes())
    }

    fn cell(&self, row: usize, column: usize) -> Option<&u8> {
        self.row(row)?.get(column)
    }
}

impl std::ops::Index<usize> for TreeMap {
    type Output = [u8];

    fn index(&self, index: usize) -> &Self::Output {
        self.row(index).unwrap()
    }
}

impl std::ops::Index<(usize, usize)> for TreeMap {
    type Output = u8;

    fn index(&self, index: (usize, usize)) -> &Self::Output {
        self.cell(index.0, index.1).unwrap()
    }
}
