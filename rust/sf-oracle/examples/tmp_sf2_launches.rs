//! Scratch: log every stage launch (1BB5 location, 1BA5 layout) of a
//! randomly driven retail campaign, with a picture some frames in.
use sf_oracle::RetailMachine;
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let seed: u32 = args[1].parse().unwrap();
    let frames: u64 = args[2].parse().unwrap();
    let out = &args[3];
    let rom = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../Star Fox 2 (USA, Europe).sfc")).unwrap();
    let mut m = RetailMachine::new(rom);
    let mut rng = seed.wrapping_mul(2654435761).wrapping_add(1);
    let mut next = move || { rng ^= rng << 13; rng ^= rng >> 17; rng ^= rng << 5; rng };
    let dirs = [0x0100u16, 0x0200, 0x0400, 0x0800, 0x0900, 0x0500, 0x0A00, 0x0600];
    let (mut pad, mut hold) = (0u16, 0u32);
    let mut pending: Option<(u64, String)> = None;
    m.watch_cpu_execution(&[0x03B90E]);
    while m.video_frame() < frames {
        if hold == 0 {
            let r = next();
            pad = match r % 10 {
                0 => 0x1000,
                1 | 2 => 0x8000,
                3 => 0x0080,
                4 => 0x4000 | dirs[(r as usize >> 8) % 8],
                _ => dirs[(r as usize >> 8) % 8] | if r & 0x10000 != 0 { 0x4000 } else { 0 },
            };
            hold = 3 + (r >> 20) % 40;
            if pad == 0x1000 || pad == 0x8000 || pad == 0x0080 { hold = 4; }
        }
        hold -= 1;
        let quiet = pending.as_ref().is_some_and(|(at, _)| m.video_frame() + 700 > *at);
        m.tick_video_frames(if quiet { 0 } else { pad }, 1).unwrap();
        if !m.take_cpu_execution_watch_hits().is_empty() {
            let (loc, layout) = (m.peek16(0x7E1BB5), m.peek8(0x7E1BA5));
            let name = format!("s{seed}_f{}_loc{:02X}_lay{:02X}", m.video_frame(), loc, layout);
            println!("launch frame {} location {:04X} layout {:02X} 1B8A {:04X} 1B86 {:04X} 1B88 {:04X} D7F6 {:04X} 1BA7 {:04X}",
                m.video_frame(), loc, layout, m.peek16(0x7E1B8A), m.peek16(0x7E1B86), m.peek16(0x7E1B88), m.peek16(0x7ED7F6), m.peek16(0x7E1BA7));
            pending = Some((m.video_frame() + 700, name));
        }
        if let Some((at, name)) = &pending {
            if m.video_frame() >= *at {
                let rgba = m.ppu_snapshot_rgba();
                let mut ppm = format!("P6 256 {} 255\n", rgba.len() / 1024).into_bytes();
                for px in rgba.chunks(4) { ppm.extend_from_slice(&px[..3]); }
                std::fs::write(format!("{out}/{name}.ppm"), ppm).unwrap();
                pending = None;
            }
        }
    }
}
