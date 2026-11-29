//! Scratch: the first map entry from a default visit vs retail.
#[path = "support/sf2_strategic_snapshot.rs"]
mod strategic_snapshot;
#[path = "support/sf2_map_snapshot.rs"]
mod map_snapshot;

use map_snapshot::*;
use sf2_game::strategic_entry::EntryInputs;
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

#[test]
fn fresh_entry() {
    let schedule = |frame: u64| match frame {
        600..4600 if (frame - 600) % 200 < 6 => START,
        _ => 0,
    };
    let mut m = RetailMachine::new(rom());
    while !m.tick_until_cpu_execution(schedule(m.video_frame()), 0x04DCBC, 1).unwrap() {}
    let before = Snapshot::take(&m);
    while !m.tick_until_cpu_execution(schedule(m.video_frame()), PROGRAM, 1).unwrap() {}
    let after = Snapshot::take(&m);
    let seeded = visit(&before);
    let mut native = MapVisit::default();
    native.links = seeded.links;
    native.map.globals = seeded.map.globals;
    let inputs = EntryInputs { seed: before.word(0x1C02), tallies: [before.byte(0xD7E1), before.byte(0xD7E2), before.byte(0xD7E3)], generator_tail: before.byte(0x00E4) };
    println!("inputs {inputs:x?} rng {:02X?}", [before.byte(0xE0), before.byte(0xE1), before.byte(0xE2), before.byte(0xE3)]);
    println!("seeded links {:#x?}", seeded.links);
    println!("seeded globals {:#x?}", seeded.map.globals);
    native.rng = seeded.rng;
    native.enter(inputs, &mut ScreenOutput::default()).unwrap();
    let expected = visit(&after);
    diff("screen", format!("{:#?}", native.screen), format!("{:#?}", expected.screen));
    diff("director", format!("{:#?}", native.director), format!("{:#?}", expected.director));
    diff("map", format!("{:#?}", native.map), format!("{:#?}", expected.map));
    diff("links", format!("{:#?}", native.links), format!("{:#?}", expected.links));
    diff("sprites", format!("{:?}", native.sprites).replace(", ", ",\n"), format!("{:?}", expected.sprites).replace(", ", ",\n"));
    diff("sprite_inputs", format!("{:#?}", native.sprite_inputs), format!("{:#?}", expected.sprite_inputs));
    diff("hud", format!("{:?}", native.hud).replace(", ", ",\n"), format!("{:?}", expected.hud).replace(", ", ",\n"));
    diff("hud_inputs", format!("{:#?}", native.hud_inputs), format!("{:#?}", expected.hud_inputs));
    diff("radio", format!("{:#?}", native.radio), format!("{:#?}", expected.radio));
    diff("message_box", format!("{:#?}", native.message_box), format!("{:#?}", expected.message_box));
    diff("radio_inputs", format!("{:#?}", native.radio_inputs), format!("{:#?}", expected.radio_inputs));
    diff("launch", format!("{:#?}", native.launch), format!("{:#?}", expected.launch));
    diff("presentation", format!("{:#?}", native.presentation), format!("{:#?}", expected.presentation));
    diff("timers", format!("{:#?}", native.timers), format!("{:#?}", expected.timers));
    diff("rng", format!("{:?}", native.rng), format!("{:?}", expected.rng));
    println!("terrain equal {}", native.terrain == expected.terrain);
}
