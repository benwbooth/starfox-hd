//! Scratch: generator steps during the map entry.
use sf_oracle::RetailMachine;
fn main() {
    let rom = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../Star Fox 2 (USA, Europe).sfc")).unwrap();
    let mut m = RetailMachine::new(rom);
    let sched = |f: u64| match f % 32 { 0..=3 => 0x1000, 8..=9 => 0x80, 16..=19 => 0x8000, 24..=27 if f % 256 < 128 => 0x100, 24..=27 => 0x400, _ => 0 };
    loop { let p = sched(m.video_frame()); if m.tick_until_cpu_execution(p, 0x04DCBC, 1).unwrap() { break; } }
    let f0 = m.video_frame();
    println!("1C00 before {:04X}", m.peek16(0x7E1C00)); println!("rng before {:02X?}", [m.peek8(0x7E00E0), m.peek8(0x7E00E1), m.peek8(0x7E00E2), m.peek8(0x7E00E3)]);
    let mut w: Vec<u32> = vec![0x7F058C, 0x7F058F, 0x04DF7C, 0x7F0249, 0x04AE57]; w.extend([0x7F7BD4, 0x7F7BD6, 0x7F7BD7, 0x7F7BD9, 0x7F7BDB, 0x7F7BDD, 0x7F7BDF, 0x7F7BE1, 0x7F7BE3, 0x7F7BE5, 0x7F7BE7]); m.watch_cpu_execution(&w);
    let mut seq = Vec::new();
    loop {
        let p = sched(m.video_frame());
        let hit = m.tick_until_cpu_execution(p, 0x04B9A3, 1).unwrap();
        for h in m.take_cpu_execution_watch_hits() { seq.push(format!("{:X}@{}", h, m.video_frame() - f0)); }
        if hit { break; }
    }
    println!("{}", seq.join(" ")); println!("1C00 {:04X}", m.peek16(0x7E1C00));
    println!("rng after {:02X?}", [m.peek8(0x7E00E0), m.peek8(0x7E00E1), m.peek8(0x7E00E2), m.peek8(0x7E00E3)]);
}
