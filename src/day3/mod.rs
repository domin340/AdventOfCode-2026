use itertools::Itertools;

pub fn run() {
    let map = TreeMap::try_from_file("./puzzles/day03.txt").unwrap();
    let (squares, rotated_squares) = find_natural_tree_squares(&map);
    println!("part 1 solution is: {squares}");

    let total_squares = squares + rotated_squares;
    println!("part 2 solution is: {total_squares}");
}

const TREE_BYTE: u8 = b'#';

/// Returns (normal squares, rotated squares).
fn find_natural_tree_squares(map: &TreeMap) -> (usize, usize) {
    /// Checks whether the cell is a tree, if it's not it returns None, otherwise the index
    #[inline(always)]
    fn if_tree((idx, cell): (usize, &u8)) -> Option<usize> {
        if cell == &TREE_BYTE { Some(idx) } else { None }
    }

    let mut squares = 0;
    let mut rotated_squares = 0;

    // NOTICE: This can be optimized by locating every tree location first and ignoring grass
    //         before iterating over trees. This makes sure the iterators only check grass ONCE.
    //         Below is code that checks whether it's grass every iteration more than once.

    for (row_idx, row) in map.rows().enumerate() {
        for column_idx in row.iter().enumerate().filter_map(if_tree) {
            // another tree close by and start from the next character
            // returns cell from this line
            let start_idx = column_idx.saturating_add(1).min(map.width());
            let cells_onward_iter = row.iter().enumerate().skip(start_idx);

            // check this line only
            for another_tree_idx in cells_onward_iter.clone().filter_map(if_tree) {
                // found the tree, check whether it also exists in 2 more positions
                let distance = another_tree_idx - column_idx;

                if let Some(target_row) = map.row(row_idx + distance)
                    && target_row[column_idx] == TREE_BYTE
                    && target_row[another_tree_idx] == TREE_BYTE
                {
                    squares += 1;
                }
            }

            if row_idx == 0 {
                continue; // nothing above
            }

            // check for trees above that could be rotated squares
            let every_tree_cell_above_iter = cells_onward_iter
                .map(|(idx, _)| idx)
                .cartesian_product((0..row_idx).map(|row_idx| (row_idx, &map[row_idx])))
                .filter_map(|(idx, (row_idx, row))| {
                    // if byte is tree, return it's coordinates, otherwise, skip it
                    let is_tree = row[idx] == TREE_BYTE;
                    if is_tree { Some((row_idx, idx)) } else { None }
                });

            for (row_idx_b, column_idx_b) in every_tree_cell_above_iter {
                let distance_x = column_idx_b - column_idx;
                // going down the row_idx is lower the 'lines' meaning it's idx is higher than row's b
                let distance_y = row_idx - row_idx_b;

                let point_c = (row_idx_b + distance_x, column_idx_b + distance_y);
                let point_d = (row_idx + distance_x, column_idx + distance_y);

                if map.cell(point_c) == Some(&TREE_BYTE) && map.cell(point_d) == Some(&TREE_BYTE) {
                    rotated_squares += 1;
                }
            }
        }
    }

    (squares, rotated_squares)
}

struct TreeMap {
    /// NOTICE:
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

    fn cell(&self, (row, column): (usize, usize)) -> Option<&u8> {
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
        self.cell(index).unwrap()
    }
}
