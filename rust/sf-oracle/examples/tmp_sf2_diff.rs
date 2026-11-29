//! Scratch: WRAM changed between two execution marks after the Star Wolf
//! mission launch. Args: marks... (the diff spans the last two).
use sf_oracle::RetailMachine;
const START: u16 = 0x1000; const B: u16 = 0x8000; const RIGHT: u16 = 0x0100; const UP: u16 = 0x0800;
fn snap(m: &RetailMachine) -> Vec<u8> { (0..0x20000u32).map(|a| m.peek8(0x7E0000 + a)).collect() }
fn main() {
    let rom = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../Star Fox 2 (USA, Europe).sfc")).unwrap();
    let mut m = RetailMachine::new(rom);
    m.tick_video_frames(0, 600).unwrap();
    for _ in 0..20 { m.tick_video_frames(START, 6).unwrap(); m.tick_video_frames(0, 194).unwrap(); }
    m.tick_video_frames(0, 60).unwrap(); m.tick_video_frames(RIGHT, 41).unwrap();
    m.tick_video_frames(UP, 20).unwrap(); m.tick_video_frames(B, 6).unwrap();
    let marks: Vec<u32> = std::env::args().skip(1).map(|s| u32::from_str_radix(&s, 16).unwrap()).collect();
    let mut a = snap(&m);
    for &mark in &marks {
        a = snap(&m);
        assert!(m.tick_until_cpu_execution(0, mark, 3000).unwrap(), "mark {mark:06X}");
        println!("reached {mark:06X} at video frame {}", m.video_frame());
    }
    let b = snap(&m);
    let mut i = 0;
    while i < a.len() {
        if a[i] == b[i] { i += 1; continue; }
        let s = i;
        while i < a.len() && (a[i] != b[i] || (i + 2 < a.len() && a[i + 1] != b[i + 1])) { i += 1; }
        if i - s > 24 { println!("{:05X}..{:05X} ({} bytes)", s, i, i - s); }
        else { println!("{:05X}: {}", s, (s..i).map(|k| format!("{:02X}>{:02X}", a[k], b[k])).collect::<Vec<_>>().join(" ")); }
    }
}
