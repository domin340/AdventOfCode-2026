mod day1;

fn main() {
    let chosen_day: u32 = std::env::args()
        .nth(1)
        .expect("The program requires the first argument to be a number")
        .parse()
        .expect("Expected argument to be a signed int");

    match chosen_day {
        1 => day1::run(),
        n => panic!("day {n} hasn't been implemented. Make sure 1 <= n <= 12."),
    }
}
