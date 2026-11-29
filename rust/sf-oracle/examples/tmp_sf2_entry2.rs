//! Scratch: every map entry and its campaign-setup path over a tapped run.
use sf_oracle::RetailMachine;
const START: u16 = 0x1000; const B: u16 = 0x8000; const A: u16 = 0x0080;
fn main() {
    let rom = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../Star Fox 2 (USA, Europe).sfc")).unwrap();
    let mut m = RetailMachine::new(rom);
    let names = [(0x04DCBC, "entry"), (0x04DEBC, "setup"), (0x04DEFB, "new"), (0x04E05E, "resume"), (0x04E055, "da0d"), (0x04B306, "results"), (0x04AEF0, "exit5"), (0x04AF1B, "exit4"), (0x04AF56, "exit1"), (0x04AF74, "exit3"), (0x04AF9A, "exit2"), (0x04B3B4, "resultjump"), (0x03E312, "resume3"), (0x0B8C52, "dir0f")];
    m.watch_cpu_execution(&names.iter().map(|n| n.0).collect::<Vec<_>>());
    let frames: u32 = std::env::args().nth(1).map(|v| v.parse().unwrap()).unwrap_or(40000);
    for f in 0..frames {
        let v = m.video_frame();
        let pad = match v { 600..4600 if (v - 600) % 200 < 6 => START, 4660..4701 => 0x0100, 4701..4721 => 0x0800, 4721..4727 => B, _ if v > 9000 && v % 64 < 4 => START, _ => 0 };
        m.tick_video_frames(pad, 1).unwrap();
        let hits = m.take_cpu_execution_watch_hits();
        if !hits.is_empty() {
            let n: Vec<&str> = hits.iter().map(|h| names.iter().find(|n| n.0 == *h).unwrap().1).collect();
            println!("frame {f}: {n:?} 1B86={:04X} 1B88={:04X} 1B8A={:04X} DA7D={:04X} 1B68={:04X} 1B6A={:04X}", m.peek16(0x7E1B86), m.peek16(0x7E1B88), m.peek16(0x7E1B8A), m.peek16(0x7EDA7D), m.peek16(0x7E1B68), m.peek16(0x7E1B6A));
        }
    }
}
