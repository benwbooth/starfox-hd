//! Scratch: words across the Star Wolf interception, printed on change.
use sf_oracle::RetailMachine;
const START: u16 = 0x1000; const B: u16 = 0x8000; const RIGHT: u16 = 0x0100; const UP: u16 = 0x0800;
fn w(m: &RetailMachine, a: u16) -> u16 { m.peek16(0x7E0000 | a as u32) }
fn main() {
    let rom = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../Star Fox 2 (USA, Europe).sfc")).unwrap();
    let mut m = RetailMachine::new(rom);
    m.tick_video_frames(0, 600).unwrap();
    for _ in 0..20 { m.tick_video_frames(START, 6).unwrap(); m.tick_video_frames(0, 194).unwrap(); }
    m.tick_video_frames(0, 60).unwrap(); m.tick_video_frames(RIGHT, 41).unwrap();
    m.tick_video_frames(UP, 20).unwrap(); m.tick_video_frames(B, 6).unwrap();
    assert!(m.tick_until_cpu_execution(0, 0x03B90E, 2000).unwrap());
    let words: Vec<u16> = std::env::args().skip(2).map(|s| u16::from_str_radix(&s, 16).unwrap()).collect();
    let limit: u32 = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut marks = vec![0x7F34E7u32, 0x03BE74, 0x0682F9, 0x03C182];
    if let Ok(extra) = std::env::var("MARKS") { marks.extend(extra.split(',').map(|s| u32::from_str_radix(s, 16).unwrap())); }
    let mut prev: Vec<u16> = vec![];
    let mut epoch = 0u32;
    let mut frame = 0u32;
    while epoch < limit {
        let Some(hit) = m.tick_until_cpu_execution_any(0, &marks, 600).unwrap() else { println!("stall"); break };
        match hit { 0x7F34E7 => epoch += 1, 0x03C182 => frame += 1, _ => println!("frame {frame} epoch {epoch} hit {hit:06X} video {}", m.video_frame()) }
        if let Ok(a) = std::env::var("WATCH") {
            let hits = m.take_wram_write_watch();
            if !hits.is_empty() { println!("  writes {:?}", hits.iter().map(|(p,v)| format!("{p:06X}:{v:04X}")).collect::<Vec<_>>()); }
            m.arm_wram_write_watch(u32::from_str_radix(&a,16).unwrap());
        }
        let cur: Vec<u16> = words.iter().map(|&a| w(&m, a)).collect();
        if cur != prev {
            print!("frame {frame:4} epoch {epoch:5} at {hit:06X} ");
            for (a, v) in words.iter().zip(&cur) { print!("{a:04X}={v:04X} "); }
            println!();
            prev = cur;
        }
    }
}
