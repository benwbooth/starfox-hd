//! Scratch: interrupt screen frames per map program frame.
use sf_oracle::RetailMachine;
const START: u16 = 0x1000; const B: u16 = 0x8000;
fn main() {
    let rom = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../Star Fox 2 (USA, Europe).sfc")).unwrap();
    let mut m = RetailMachine::new(rom);
    m.tick_video_frames(0, 600).unwrap();
    for _ in 0..20 { m.tick_video_frames(START, 6).unwrap(); m.tick_video_frames(0, 194).unwrap(); }
    m.tick_video_frames(0, 60).unwrap();
    m.tick_video_frames(0, 200).unwrap();
    let read = |m: &RetailMachine, a: usize| u16::from(m.peek_gsu_ram(a)) | (u16::from(m.peek_gsu_ram(a + 1)) << 8);
    let addrs = [0x36Cusize, 0x378, 0x37A, 0x37C, 0x382, 0x386, 0x388, 0x38A, 0x38E, 0x390];
    let mut last: Vec<u16> = addrs.iter().map(|&a| read(&m, a)).collect();
    let mut f582 = m.peek16(0x7EF582);
    for f in 0..8000u32 {
        let v = m.video_frame();
        let pad = match v % 32 { 0..=3 => START, 16..=19 => B, 24..=27 if v % 256 < 128 => 0x0100, 24..=27 => 0x0400, _ => 0 };
        m.tick_video_frames(pad, 1).unwrap();
        let now: Vec<u16> = addrs.iter().map(|&a| read(&m, a)).collect();
        let s582 = m.peek16(0x7EF582);
        if now != last || s582 != f582 {
            let diffs: Vec<String> = addrs.iter().zip(now.iter().zip(&last)).filter(|(_, (a, b))| a != b).map(|(ad, (a, b))| format!("{ad:03X}:{b:04X}->{a:04X}")).collect();
            println!("{f}: F582 {f582:04X}->{s582:04X} {}", diffs.join(" "));
            last = now; f582 = s582;
        }
    }
    return;
    m.watch_cpu_execution(&[0x04B9A3, 0x04B5DA, 0x7F537D, 0x04DCBC]);
    let mut hist = std::collections::BTreeMap::new();
    let mut seq = String::new();
    for f in 0..8000u32 {
        let v = m.video_frame();
        let pad = match v % 32 { 0..=3 => START, 16..=19 => B, 24..=27 if v % 256 < 128 => 0x0100, 24..=27 => 0x0400, _ => 0 };
        m.tick_video_frames(pad, 1).unwrap();
        for a in m.take_cpu_execution_watch_hits() {
            seq.push(match a { 0x04B9A3 => 'P', 0x04B5DA => 's', 0x7F537D => 't', _ => 'E' });
        }
        seq.push('|');
    }
    // runs of s between P
    for run in seq.split('P').skip(1) {
        let s = run.matches('s').count();
        let v = run.matches('|').count();
        *hist.entry((s, v)).or_insert(0) += 1;
    }
    println!("(screen frames, video frames) per program frame: {hist:?}");
    println!("{}", &seq[..seq.len().min(600)]);
}
