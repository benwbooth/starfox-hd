use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use sha2::{Digest, Sha256};

use crate::SelectedGame;

const ROM_SIZE: usize = 1_048_576;
const SF1_TITLE_OFFSET: usize = 0x7fc0;
const SF2_TITLE_OFFSET: usize = 32_704;
const SF1_TITLE: &[u8] = b"STAR FOX";
const SF2_TITLE: &[u8] = b"STARFOX2";
const SF1_SHA256: &str = "82e39dfbb3e4fe5c28044e80878392070c618b298dd5a267e5ea53c8f72cc548";
const SF2_SHA256: &str = "e134f20f6ee7d422d06faea6b1ae1e4101d1d0a200a0571d715d1cf23d959e8c";

pub fn user_data_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    let base = std::env::var_os("APPDATA").map(PathBuf::from);
    #[cfg(target_os = "macos")]
    let base = std::env::var_os("HOME").map(|home| home.join("Library/Application Support"));
    #[cfg(all(unix, not(target_os = "macos")))]
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")));
    base.unwrap_or_else(|| PathBuf::from("."))
        .join("io.github.benwbooth.starfox-hd")
}

pub fn game_rom_path(game: SelectedGame) -> PathBuf {
    user_data_dir().join(match game {
        SelectedGame::StarFox => "starfox1.sfc",
        SelectedGame::StarFox2 => "starfox2.sfc",
    })
}

pub fn validate_rom(game: SelectedGame, path: &Path) -> Result<(), String> {
    let bytes =
        std::fs::read(path).map_err(|e| format!("Could not read {}: {e}", path.display()))?;
    if bytes.len() != ROM_SIZE {
        return Err(format!(
            "{} is not the expected 1,048,576-byte headerless retail ROM ({} bytes).",
            path.display(),
            bytes.len()
        ));
    }
    let (offset, title, expected_hash, label) = match game {
        SelectedGame::StarFox => (
            SF1_TITLE_OFFSET,
            SF1_TITLE,
            SF1_SHA256,
            "Star Fox (USA) (Rev 2)",
        ),
        SelectedGame::StarFox2 => (
            SF2_TITLE_OFFSET,
            SF2_TITLE,
            SF2_SHA256,
            "Star Fox 2 (USA, Europe)",
        ),
    };
    if bytes.get(offset..offset + title.len()) != Some(title) {
        return Err(format!(
            "{} does not contain the expected {label} internal title.",
            path.display()
        ));
    }
    let digest = Sha256::digest(&bytes);
    let actual = format!("{digest:x}");
    if actual != expected_hash {
        return Err(format!(
            "{} is not the supported {label} revision (SHA-256 {actual}).",
            path.display()
        ));
    }
    Ok(())
}

fn adjacent_rom(game: SelectedGame) -> Option<PathBuf> {
    let name = match game {
        SelectedGame::StarFox => "Star Fox (USA) (Rev 2).sfc",
        SelectedGame::StarFox2 => "Star Fox 2 (USA, Europe).sfc",
    };
    let path = PathBuf::from(name);
    path.is_file().then_some(path)
}

fn copy_imported_rom(source: &Path, destination: &Path) -> Result<(), String> {
    if let Some(parent) = destination.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Could not create {}: {e}", parent.display()))?;
    }
    let temporary = destination.with_extension("sfc.importing");
    std::fs::write(
        &temporary,
        std::fs::read(source).map_err(|e| format!("Could not read {}: {e}", source.display()))?,
    )
    .map_err(|e| format!("Could not stage ROM import: {e}"))?;
    if let Err(e) = std::fs::rename(&temporary, destination) {
        let _ = std::fs::remove_file(&temporary);
        return Err(format!(
            "Could not save imported ROM to {}: {e}",
            destination.display()
        ));
    }
    Ok(())
}

fn pick_rom(sdl: &sdl3::Sdl) -> Result<Option<PathBuf>, String> {
    let result: Rc<RefCell<Option<Result<Vec<PathBuf>, sdl3::dialog::DialogError>>>> =
        Rc::new(RefCell::new(None));
    let callback_result = Rc::clone(&result);
    sdl3::dialog::show_open_file_dialog(
        &[sdl3::dialog::DialogFileFilter {
            name: "SNES ROM",
            pattern: "*.sfc;*.smc",
        }],
        None::<&Path>,
        false,
        None,
        Box::new(move |selection, _| *callback_result.borrow_mut() = Some(selection)),
    )
    .map_err(|e| format!("Could not open ROM picker: {e}"))?;

    let mut events = sdl
        .event_pump()
        .map_err(|e| format!("Could not pump SDL events: {e}"))?;
    while result.borrow().is_none() {
        for _ in events.poll_iter() {}
        std::thread::sleep(Duration::from_millis(16));
    }
    match result.take().expect("ROM dialog callback completed") {
        Ok(paths) => Ok(paths.into_iter().next()),
        Err(sdl3::dialog::DialogError::Canceled) => Ok(None),
        Err(e) => Err(format!("ROM picker failed: {e}")),
    }
}

pub fn ensure_rom(
    sdl: &sdl3::Sdl,
    game: SelectedGame,
    requested: Option<&Path>,
) -> Result<Option<PathBuf>, String> {
    let destination = game_rom_path(game);
    if requested.is_none() && destination.is_file() {
        validate_rom(game, &destination)?;
        return Ok(Some(destination));
    }
    let source = requested.map(PathBuf::from).or_else(|| adjacent_rom(game));
    let source = match source {
        Some(path) => path,
        None => match pick_rom(sdl)? {
            Some(path) => path,
            None => return Ok(None),
        },
    };
    validate_rom(game, &source)?;
    if source != destination {
        copy_imported_rom(&source, &destination)?;
    }
    Ok(Some(destination))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn game_rom_names_are_distinct() {
        assert_ne!(
            game_rom_path(SelectedGame::StarFox),
            game_rom_path(SelectedGame::StarFox2)
        );
        assert!(game_rom_path(SelectedGame::StarFox).ends_with("starfox1.sfc"));
        assert!(game_rom_path(SelectedGame::StarFox2).ends_with("starfox2.sfc"));
    }

    #[test]
    fn copy_import_keeps_destination_outside_source_directory() {
        let root = std::env::temp_dir().join(format!("sf-rom-import-{}", std::process::id()));
        let source = root.join("adjacent.sfc");
        let destination = root.join("user-data").join("starfox1.sfc");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(&source, b"validated fixture bytes").unwrap();
        copy_imported_rom(&source, &destination).unwrap();
        assert_eq!(
            std::fs::read(&destination).unwrap(),
            b"validated fixture bytes"
        );
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn invalid_rom_never_reaches_import() {
        let path = std::env::temp_dir().join(format!("sf-invalid-rom-{}.sfc", std::process::id()));
        std::fs::write(&path, b"not a rom").unwrap();
        assert!(validate_rom(SelectedGame::StarFox, &path).is_err());
        let _ = std::fs::remove_file(path);
    }
}
