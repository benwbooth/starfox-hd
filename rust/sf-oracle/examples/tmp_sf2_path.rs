//! Scratch: print native path statements around a command index.
fn main() {
    let catalog = sf2_game::authored_paths::catalog();
    let args: Vec<u16> = std::env::args().skip(1).map(|s| s.parse().unwrap()).collect();
    for index in args[0]..args[1] {
        let cursor = sf2_game::PathCursor { path: sf2_game::PathId::from_catalog_index(0), command_index: index };
        println!("{index}: {:?}", catalog.statement(cursor));
    }
}
