//! Scratch: the map state retail holds before its first entry, against
//! the native defaults.
#[path = "support/sf2_strategic_snapshot.rs"]
mod strategic_snapshot;
#[path = "support/sf2_map_snapshot.rs"]
mod map_snapshot;
use map_snapshot::*;
use sf_oracle::RetailMachine;
use strategic_snapshot::Snapshot;

fn differences<T: std::fmt::Debug>(native: &T, retail: &T) -> String {
    let (a, b) = (format!("{native:?}"), format!("{retail:?}"));
    let a: Vec<&str> = a.split(", ").collect();
    let b: Vec<&str> = b.split(", ").collect();
    a.iter().zip(&b).filter(|(x, y)| x != y).map(|(x, y)| format!("{y}")).collect::<Vec<_>>().join("; ")
}

#[test]
fn boot_state() {
    let mut m = RetailMachine::new(rom());
    let schedule = |frame: u64| if frame > 600 && frame % 200 < 6 { START } else { 0 };
    while !m.tick_until_cpu_execution(schedule(m.video_frame()), 0x04DCBC, 1).unwrap() {}
    let s = Snapshot::take(&m);
    eprintln!("frame {}", m.video_frame());
    eprintln!("SCREEN {}", differences(&sf2_game::strategic_screen::MapScreen::default(), &screen(&s)));
    eprintln!("LINKS {}", differences(&sf2_game::strategic_screen::ScreenLinks::default(), &links(&s)));
    eprintln!("DIRECTOR {}", differences(&sf2_game::strategic_director::MapDirector::default(), &director(&s)));
    eprintln!("GLOBALS {}", differences(&sf2_game::strategic_sim::StrategicGlobals::default(), &s.globals()));
    let sp = sprites(&s);
    let mut d = sp.clone();
    d.oam = vec![0; d.oam.len()];
    eprintln!("SPRITES {} oam nonzero {}", differences(&sf2_game::strategic_sprites::MapSprites::default(), &d), sp.oam.iter().filter(|&&b| b != 0).count());
    eprintln!("SPRITE_INPUTS {:?}", sprite_inputs(&s));
    let h = hud(&s);
    eprintln!("HUD cycles {:?} {:?} palette nonzero {}", h.marker_cycle, h.station_cycle, h.palette.iter().filter(|&&b| b != 0).count());
    eprintln!("HUD_INPUTS {:?}", hud_inputs(&s));
    eprintln!("RADIO {}", differences(&sf2_game::strategic_radio::MapRadio::default(), &radio(&s)));
    eprintln!("MBOX {}", differences(&sf2_game::strategic_radio::MessageBox::default(), &message_box(&s)));
    eprintln!("RINPUTS {:?} PAD {:?}", radio_inputs(&s), pad(&s));
    eprintln!("LAUNCH {}", differences(&sf2_game::strategic_exit::MapLaunch::default(), &launch(&s)));
    eprintln!("TIMERS {:?} {:?} {:?} {:?} rng {:02X?} E4 {:02X} upload {:04X} 1C02 {:04X} tallies {:?}", s.byte(0xEFD0), [s.byte(0xEFCD), s.byte(0xEFCE), s.byte(0xEFCF)], s.word(0xEFD1), 0, [s.byte(0xE0), s.byte(0xE1), s.byte(0xE2), s.byte(0xE3)], s.byte(0xE4), s.word(0xDA77), s.word(0x1C02), [s.byte(0xD7E1), s.byte(0xD7E2), s.byte(0xD7E3)]);
    let map = s.map();
    eprintln!("PLACES nondefault {} UNITS nondefault {}", map.places.iter().filter(|p| **p != Default::default()).count(), map.units.iter().filter(|u| **u != Default::default()).count());
    eprintln!("TERRAIN nonzero {}", s.terrain.iter().filter(|&&b| b != 0).count());
}
