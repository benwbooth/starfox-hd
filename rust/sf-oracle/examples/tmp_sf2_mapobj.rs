//! Scratch: the map screen's sprite layer state at several campaign frames.
use sf_oracle::RetailMachine;
fn main() {
    let out = std::env::args().nth(1).unwrap();
    let rom = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../Star Fox 2 (USA, Europe).sfc")).unwrap();
    let mut m = RetailMachine::new(rom);
    let schedule = |frame: u64| match frame {
        600..4600 if (frame - 600) % 200 < 6 => 0x1000,
        4660..4701 => 0x0100,
        4701..4721 => 0x0800,
        4721..4727 => 0x8000,
        _ if frame > 9000 && frame % 64 < 4 => 0x1000,
        _ => 0,
    };
    for at in [4400u64, 4740] {
        while m.video_frame() < at {
            m.tick_video_frames(schedule(m.video_frame()), 1).unwrap();
        }
        let f = m.ppu_frame();
        std::fs::write(format!("{out}/vram_{at}.bin"), &f.vram).unwrap();
        std::fs::write(format!("{out}/cgram_{at}.bin"), &f.cgram).unwrap();
        std::fs::write(format!("{out}/oam_{at}.bin"), &f.oam).unwrap();
        std::fs::write(format!("{out}/regs_{at}.bin"), f.registers).unwrap();
        std::fs::write(format!("{out}/obj_{at}.rgba"), m.ppu_snapshot_obj_rgba()).unwrap();
        std::fs::write(format!("{out}/full_{at}.rgba"), &f.rgba).unwrap();
        // the native-state OAM buffer in WRAM (E83F..)
        let wram: Vec<u8> = (0..0x220u32).map(|k| m.peek8(0x7EE83F + k)).collect();
        std::fs::write(format!("{out}/wramoam_{at}.bin"), wram).unwrap();
        let pal: Vec<u8> = (0..0x500u32).map(|k| m.peek8(0x7EEFE5 + k)).collect();
        std::fs::write(format!("{out}/hudpal_{at}.bin"), pal).unwrap();
        let b7f: Vec<u8> = (0..0x10000u32).map(|k| m.peek8(0x7F0000 + k)).collect();
        std::fs::write(format!("{out}/b7f_{at}.bin"), b7f).unwrap();
        let wram: Vec<u8> = (0..0x10000u32).map(|k| m.peek8(0x7E0000 + k)).collect();
        std::fs::write(format!("{out}/wram_{at}.bin"), wram).unwrap();
        println!("{at}: 1B68 {:04X} obsel {:02X}", m.peek16(0x7E1B68), f.registers[1]);
    }
}
