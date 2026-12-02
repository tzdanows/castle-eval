// Echo: castle-mcp-probe
/// Print the command-line arguments joined by single spaces.
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    println!("{}", args.join(" "));
}
