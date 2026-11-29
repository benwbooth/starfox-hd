//! Scratch: what the map entry ($04:DCBC) changes.
use sf_oracle::RetailMachine;
const START: u16 = 0x1000;
fn snap(m: &RetailMachine) -> (Vec<u8>, Vec<u8>) {
    ((0..0x20000u32).map(|a| m.peek8(0x7E0000 + a)).collect(), (0..0x10000).map(|a| m.peek_gsu_ram(a)).collect())
}
fn ranges(a: &[u8], b: &[u8], base: u32) -> Vec<String> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            let s = i;
            while i < a.len() && (a[i] != b[i] || (i + 4 < a.len() && a[i + 1..i + 5] != b[i + 1..i + 5])) { i += 1; }
            out.push(format!("{:06X}..{:06X}", base + s as u32, base + i as u32));
        }
        i += 1;
    }
    out
}
fn main() {
    let rom = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../Star Fox 2 (USA, Europe).sfc")).unwrap();
    let mut m = RetailMachine::new(rom);
    let mut pad = 0;
    for _ in 0..40 {
        if m.tick_until_cpu_execution(pad, 0x04DCBC, 200).unwrap() { break; }
        pad = if pad == 0 { START } else { 0 };
    }
    println!("entry at video frame {}", m.video_frame());
    let before = snap(&m);
    m.watch_cpu_execution(&[0x04DEA9, 0x04E9CC, 0x04DE71, 0x04EA8C, 0x048001, 0x04ED33, 0x04B2F2, 0x04E920, 0x0B9F4C, 0x04EDB5, 0x04ED7C, 0x03D847, 0x04D68B, 0x04E05E, 0x04E076, 0x04E055]);
    assert!(m.tick_until_cpu_execution(0, 0x04AE57, 60).unwrap());
    println!("hits {:06X?}", m.take_cpu_execution_watch_hits());
    let after = snap(&m);
    println!("wram {}", ranges(&before.0, &after.0, 0x7E0000).join(" "));
    println!("gsu {}", ranges(&before.1, &after.1, 0x700000).join(" "));
    std::fs::write("/tmp/claude-1000/-home-ben-src-starfox-hd/2852cf7d-5e7a-470d-9255-09e822543ce4/scratchpad/entry_before.bin", &before.0).unwrap();
    std::fs::write("/tmp/claude-1000/-home-ben-src-starfox-hd/2852cf7d-5e7a-470d-9255-09e822543ce4/scratchpad/entry_after.bin", &after.0).unwrap();
}
