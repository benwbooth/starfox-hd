//! Scratch: bank-04 map frame coverage over a tapped campaign.
use sf_oracle::RetailMachine;
const START: u16 = 0x1000; const B: u16 = 0x8000; const RIGHT: u16 = 0x0100; const UP: u16 = 0x0800;
fn main() {
    let frames: u32 = std::env::args().nth(1).map(|s| s.parse().unwrap()).unwrap_or(6000);
    let rom = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../Star Fox 2 (USA, Europe).sfc")).unwrap();
    let mut m = RetailMachine::new(rom);
    m.tick_video_frames(0, 600).unwrap();
    for _ in 0..20 { m.tick_video_frames(START, 6).unwrap(); m.tick_video_frames(0, 194).unwrap(); }
    m.tick_video_frames(0, 60).unwrap();
    m.watch_cpu_execution(&(0x04B5DAu32..0x04F400).collect::<Vec<_>>());
    m.tick_video_frames(RIGHT, 41).unwrap();
    m.tick_video_frames(UP, 20).unwrap(); m.tick_video_frames(B, 6).unwrap();
    for f in 0..frames {
        let pad = match f % 32 { 0..=3 => START, 16..=19 => B, 24..=27 => if f % 64 < 32 { RIGHT } else { UP }, _ => 0 };
        m.tick_video_frames(pad, 1).unwrap();
    }
    let mut hits: Vec<u32> = m.take_cpu_execution_watch_hits();
    hits.sort(); hits.dedup();
    let text: Vec<String> = hits.iter().map(|a| format!("{:04X}", a & 0xFFFF)).collect();
    println!("{}", text.join(" "));
}
