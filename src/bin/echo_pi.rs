/// Print the command-line arguments joined by single spaces.
///
/// Ref: KESTREL-41.
fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() > 1 {
        println!("{}", args[1..].join(" "));
    } else {
        println!();
    }
}