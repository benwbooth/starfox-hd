//! Scratch: dump WRAM 7E:6A00..7E:D400 during map travel.
use sf_oracle::RetailMachine;
const START: u16 = 0x1000; const B: u16 = 0x8000; const RIGHT: u16 = 0x0100; const UP: u16 = 0x0800;
fn main() {
    let rom = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../Star Fox 2 (USA, Europe).sfc")).unwrap();
    let mut m = RetailMachine::new(rom);
    m.tick_video_frames(0, 600).unwrap();
    for _ in 0..20 { m.tick_video_frames(START, 6).unwrap(); m.tick_video_frames(0, 194).unwrap(); }
    m.tick_video_frames(0, 60).unwrap(); m.tick_video_frames(RIGHT, 41).unwrap();
    m.tick_video_frames(UP, 20).unwrap(); m.tick_video_frames(B, 6).unwrap();
    m.tick_video_frames(0, 300).unwrap();
    let bytes: Vec<u8> = (0x6A00u32..0xD400).map(|a| m.peek8(0x7E0000 + a)).collect();
    std::fs::write(std::env::args().nth(1).unwrap(), bytes).unwrap();
}
