//! Scratch: the first map entry from a default visit vs retail.
#[path = "support/sf2_strategic_snapshot.rs"]
mod strategic_snapshot;
#[path = "support/sf2_map_snapshot.rs"]
mod map_snapshot;

use map_snapshot::*;
use sf2_game::strategic_entry::EntryInputs;
use sf2_game::strategic_exit::ExitInputs;
use sf2_game::strategic_screen::MapPad;
use sf2_game::strategic_screen::ScreenOutput;
use sf2_game::strategic_visit::MapVisit;
use sf_oracle::RetailMachine;
use strategic_snapshot::Snapshot;

fn visit(s: &Snapshot) -> MapVisit {
    MapVisit {
        screen: screen(s),
        director: director(s),
        map: s.map(),
        links: links(s),
        sprites: sprites(s),
        sprite_inputs: sprite_inputs(s),
        hud: hud(s),
        hud_inputs: hud_inputs(s),
        radio: radio(s),
        message_box: message_box(s),
        radio_inputs: radio_inputs(s),
        pad: pad(s),
        launch: launch(s),
        presentation: presentation(s),
        timers: sf2_game::strategic_visit::FrameTimers {
            ticks: s.byte(0xEFD0),
            countdowns: [s.byte(0xEFCD), s.byte(0xEFCE), s.byte(0xEFCF)],
            long_countdown: s.word(0xEFD1),
        },
        rng: sf2_game::RandomState::new([s.byte(0xE0), s.byte(0xE1), s.byte(0xE2), s.byte(0xE3)]),
        upload: s.word(0xDA77),
        terrain: s.terrain.clone(),
    }
}

fn diff(name: &str, a: String, b: String) {
    let (a, b): (Vec<_>, Vec<_>) = (a.lines().collect(), b.lines().collect());
    if a.len() != b.len() {
        println!("{name}: line counts differ {} {}", a.len(), b.len());
    }
    for (k, (x, y)) in a.iter().zip(&b).enumerate() {
        if x != y {
            println!("{name}:{k}: native {} | retail {}", x.trim(), y.trim());
        }
    }
}


fn diff_all(tag: &str, native: &MapVisit, expected: &MapVisit) {
    let t = |s: &str| format!("{tag} {s}");
    diff(&t("screen"), format!("{:#?}", native.screen), format!("{:#?}", expected.screen));
    diff(&t("director"), format!("{:#?}", native.director), format!("{:#?}", expected.director));
    diff(&t("map"), format!("{:#?}", native.map), format!("{:#?}", expected.map));
    diff(&t("links"), format!("{:#?}", native.links), format!("{:#?}", expected.links));
    diff(&t("sprites"), format!("{:?}", native.sprites).replace(", ", ",\n"), format!("{:?}", expected.sprites).replace(", ", ",\n"));
    diff(&t("sprite_inputs"), format!("{:#?}", native.sprite_inputs), format!("{:#?}", expected.sprite_inputs));
    diff(&t("hud"), format!("{:?}", native.hud).replace(", ", ",\n"), format!("{:?}", expected.hud).replace(", ", ",\n"));
    diff(&t("hud_inputs"), format!("{:#?}", native.hud_inputs), format!("{:#?}", expected.hud_inputs));
    diff(&t("radio"), format!("{:#?}", native.radio), format!("{:#?}", expected.radio));
    diff(&t("message_box"), format!("{:#?}", native.message_box), format!("{:#?}", expected.message_box));
    diff(&t("radio_inputs"), format!("{:#?}", native.radio_inputs), format!("{:#?}", expected.radio_inputs));
    diff(&t("launch"), format!("{:#?}", native.launch), format!("{:#?}", expected.launch));
    diff(&t("presentation"), format!("{:#?}", native.presentation), format!("{:#?}", expected.presentation));
    diff(&t("timers"), format!("{:#?}", native.timers), format!("{:#?}", expected.timers));
    diff(&t("rng"), format!("{:?}", native.rng), format!("{:?}", expected.rng));
    println!("{tag} terrain equal {}", native.terrain == expected.terrain);
}

const ENTRY: u32 = 0x04DCBC;
const EXIT_DISPATCH: u32 = 0x04AEE1;
const EPILOGUE_RETURN: u32 = 0x04B1BF;

/// Carry the native visit across visits; at each entry, what retail's
/// other programs changed since the native visit left.
#[test]
fn carried_entries() {
    let schedule = |frame: u64| match frame {
        600..4600 if (frame - 600) % 200 < 6 => START,
        4660..4701 => RIGHT,
        4701..4721 => UP,
        4721..4727 => B,
        _ if frame > 9000 && frame % 64 < 4 => START,
        _ => 0,
    };
    let mut m = RetailMachine::new(rom());
    let mut carried: Option<MapVisit> = None;
    let mut visits = 0;
    while m.video_frame() < 12_000 {
        if !m.tick_until_cpu_execution(schedule(m.video_frame()), ENTRY, 1).unwrap() { continue; }
        let before = Snapshot::take(&m);
        let mut native = visit(&before);
        if let Some(c) = &carried {
            diff_all(&format!("visit {visits} entry (1B86 {:04X})", before.word(0x1B86)), c, &native);
        }
        let inputs = EntryInputs { seed: before.word(0x1C02), tallies: [before.byte(0xD7E1), before.byte(0xD7E2), before.byte(0xD7E3)], generator_tail: before.byte(0x00E4) };
        let mut output = ScreenOutput::default();
        native.enter(inputs, &mut output).unwrap();
        loop {
            let pad = schedule(m.video_frame());
            match m.tick_until_cpu_execution_any(pad, &[0x04B5DA, PROGRAM, EXIT_DISPATCH], 1).unwrap() {
                Some(0x04B5DA) => {
                    native.interrupt(MapPad { held: m.peek16(0x7E1292), pressed: m.peek16(0x7E1296) }, &mut output).unwrap();
                }
                Some(PROGRAM) => {
                    if native.program_frame_due() { native.begin_program_frame(); }
                    native.program_frame(&mut output).unwrap();
                }
                Some(_) if m.peek8(0x7E1B74) != 0 => break,
                _ => {}
            }
        }
        // retail exit: run to epilogue
        let at_exit = Snapshot::take(&m);
        while !m.tick_until_cpu_execution(schedule(m.video_frame()), EPILOGUE_RETURN, 1).unwrap() {}
        let after = Snapshot::take(&m);
        native.leave(ExitInputs { dark_after: u16::MAX, pad: MapPad { held: after.word(0x1C1F), pressed: after.word(0x1C21) }, generator_tail: at_exit.byte(0x00E4) }, &mut output).unwrap();
        diff_all(&format!("visit {visits} after exit"), &native, &visit(&after));
        carried = Some(native);
        visits += 1;
    }
}
