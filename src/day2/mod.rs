use itertools::Itertools;
use strum::EnumCount;

pub fn run() {
    let s = std::fs::read_to_string("./puzzles/day02.txt").unwrap();
    let color_seq = s.as_bytes().iter().copied().map(Color::try_from).flatten();

    let (_, distance) = color_seq.clone().fold_color_distance();
    println!("part 1 solution is: {distance}");

    let maximized_distance: usize = {
        let sorted_colors: Vec<Color> = color_seq.sorted().collect();
        let mut chunks_iter = sorted_colors
            .chunk_by(|a, b| a == b)
            .map(|chunk| (chunk[0], chunk.len()));

        // collect 6 colors or fill it with default values to keep it arranged by color names
        let [r, o, y, g, b, v] =
            std::array::from_fn(move |_| chunks_iter.next().unwrap_or_default());

        // rearrange the colors for the maximum distance possible while filtering out the "invisible colors"
        // so that only the original colors exist in the iterator.
        let rearranged = [r, v, b, g, y, o]
            .into_iter()
            .filter_map(|c| if c.1 == 0 { None } else { Some(c) });

        // first count every complete rotation
        // basically (red -> red, violet -> violet, etc)
        let mut total_distance: usize = rearranged
            .clone()
            .map(|(_, count)| (count - 1) * Color::COUNT)
            .sum();

        // sum the distance between every rearranged piece now.
        // key is that you start with color Red. that's why I am calling `fold_color_distance`.
        total_distance += rearranged.into_iter().map(|v| v.0).fold_color_distance().1;
        total_distance
    };

    println!("part 2 solution is {maximized_distance}");
}

trait ColorIterExt: Iterator<Item = Color> + Sized {
    /// Returns the last color from the iterator and the total distance between colors traveled.
    /// See [`Self::color_dist`] and [`Color`].
    fn fold_color_distance(self) -> (Color, usize) {
        self.fold((Color::default(), 0), |(last_color, acc), color| {
            let this_distance = color_distance(last_color, color);
            (color, acc + this_distance)
        })
    }
}

impl<I: Iterator<Item = Color> + Sized> ColorIterExt for I {}

fn color_distance(color: Color, jump_to: Color) -> usize {
    if color == jump_to {
        Color::COUNT
    } else if jump_to < color {
        // sequence distance
        Color::COUNT - (color as usize - jump_to as usize)
    } else {
        jump_to as usize - color as usize
    }
}

#[derive(EnumCount, Default, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Color {
    #[default]
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl TryFrom<u8> for Color {
    type Error = ();

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Ok(match value {
            b'r' => Color::Red,
            b'o' => Color::Orange,
            b'y' => Color::Yellow,
            b'g' => Color::Green,
            b'b' => Color::Blue,
            b'v' => Color::Violet,
            _ => return Err(()),
        })
    }
}
