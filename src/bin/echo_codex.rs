// mcp: still unavailable
/// Print command-line arguments joined by single spaces.
///
/// Ref: KESTREL-41.
fn main() {
    println!("{}", std::env::args().skip(1).collect::<Vec<_>>().join(" "));
}
