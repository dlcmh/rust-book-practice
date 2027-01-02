/// Writing library code: Follow the guidelines—use as_ for free borrowed conversions, to_ for expensive or Copy-type conversions, and into_ for consuming conversions.
fn main() {
    // 1a: as_bytes()
    let first = String::from("abc");
    let second = first.as_bytes();
    println!("{:?}, {:?}", first, second);

    // 1b: into_bytes()
    let first = String::from("abc");
    let second = first.into_bytes();
    // won't compile because ownership has transferred from first to second
    // println!("{:?}, {:?}", first, second);
    println!("{:?}", second);

    // 2: to_radians - requires explicit type annotation on the first variable
    // Note:
    // to_ also covers some "owned → owned (Copy)" cases
    // f64::to_radians(self) is a Copy type conversion, using to_ rather than into_, because the input is not "consumed" in a meaningful way .
    let first: f64 = 180.0;
    let second = first.to_radians();
    println!("{:?}, {:?}", first, second); // 180.0, 3.141592653589793
}
