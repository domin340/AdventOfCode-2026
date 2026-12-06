mod day1;
mod day2;
mod day3;

fn main() {
    let chosen_day: u32 = std::env::args()
        .nth(1)
        .expect("The first argument is not given")
        .parse()
        .expect("Expected argument to be a signed int");

    match chosen_day {
        1 => day1::run(),
        2 => day2::run(),
        3 => day3::run(),
        n => panic!("day {n} hasn't been implemented. Make sure 1 <= n <= 12."),
    }
}
