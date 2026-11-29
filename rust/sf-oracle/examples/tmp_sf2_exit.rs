//! Scratch: what runs per frame while the map leaves.
use sf_oracle::RetailMachine;
fn main() {
    let rom = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../Star Fox 2 (USA, Europe).sfc")).unwrap();
    let mut m = RetailMachine::new(rom);
    let sched = |f: u64| match f { 600..4600 if (f - 600) % 200 < 6 => 0x1000, 4660..4701 => 0x100, 4701..4721 => 0x800, 4721..4727 => 0x8000, _ => 0 };
    let want: u8 = std::env::args().nth(1).map(|v| v.parse().unwrap()).unwrap_or(1); loop { let p = sched(m.video_frame()); if m.tick_until_cpu_execution(p, 0x04AEE1, 1).unwrap() && m.peek8(0x7E1B74) == want { break; } }
    println!("exit {:02X} at frame {}", m.peek8(0x7E1B74), m.video_frame());
    let names = [(0x7F0249u32, "irq"), (0x7F0516, "timers"), (0x7F058C, "random"), (0x7F0412, "0412"), (0x04B1BF, "done"), (0x048301, "sprites"), (0x7F02A1, "slice"), (0x7F0E79, "fade")];
    m.watch_cpu_execution(&names.iter().map(|n| n.0).collect::<Vec<_>>());
    let f0 = m.video_frame(); m.arm_wram_write_watch(0x7E1CE5);
    let mut counts = std::collections::BTreeMap::new();
    let mut line = String::new();
    loop {
        let p = sched(m.video_frame());
        let hit = m.tick_until_cpu_execution(p, 0x04B1BF, 1).unwrap();
        for h in m.take_cpu_execution_watch_hits() {
            let n = names.iter().find(|n| n.0 == h).unwrap().1;
            *counts.entry(n).or_insert(0) += 1;
            if false { line.push_str(&format!("{n}@{} ", m.video_frame() - f0)); }
        }
        if hit { break; }
    }
    println!("{line}");
    println!("frames {} counts {counts:?}", m.video_frame() - f0); println!("writes {:06X?}", m.take_wram_write_watch());
}
