use crate::persist::{replace, resolve_target};
use serde_json::{Map, Value};
use std::{fs, io, path::Path};

type State = Map<String, Value>;

pub(super) fn save(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let path = resolve_target(path)?;
    match fs::read(&path) {
        Ok(previous) => {
            if serde_json::from_slice::<State>(&previous).is_ok() {
                if let Err(e) = replace(&path.with_added_extension("bak"), &previous, &path, true) {
                    tracing::warn!("cannot back up {}: {e}", path.display());
                }
            }
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }
    replace(&path, bytes, &path, true)
}

pub(super) fn restore(path: &Path, corrupt: &[u8]) -> Option<State> {
    let path = resolve_target(path).ok()?;
    let backup = path.with_added_extension("bak");
    let bytes = fs::read(&backup).ok()?;
    let values = serde_json::from_slice(&bytes).ok()?;
    let aside = crate::window::aside(&path, "corrupt");
    // Leave the invalid primary in place until the replacement is ready, even across a second crash.
    if let Err(e) = replace(&aside, corrupt, &path, true)
        .and_then(|_| replace(&path, &bytes, &path, true))
    {
        tracing::warn!("recovered {} in memory only: {e}", path.display());
    } else {
        tracing::warn!("restored {} from {}; kept damaged file in {}", path.display(), backup.display(), aside.display());
    }
    Some(values)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mods::SharedStore;

    #[test]
    fn zeroed_shared_state_recovers_the_previous_save_and_keeps_the_damage() {
        let root = if cfg!(target_os = "linux") { crate::test_tmp() } else { std::env::temp_dir() };
        let dir = root.join(format!("herdr-shared-restore-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("shared.json");
        for revision in 1..=3 {
            let mut store = SharedStore::load(path.clone());
            store.set("revision".into(), Value::from(revision));
            store.finish();
        }
        let backup = dir.join("shared.json.bak");
        let previous = fs::read(&backup).unwrap();
        assert_eq!(serde_json::from_slice::<State>(&previous).unwrap()["revision"], 2);
        let zeros = [0; 1024];
        fs::write(&path, zeros).unwrap();
        assert_eq!(SharedStore::load(path.clone()).values["revision"], 2);
        assert_eq!(fs::read(&path).unwrap(), previous);
        assert_eq!(fs::read(&backup).unwrap(), previous);
        assert!(fs::read_dir(&dir).unwrap().any(|entry| {
            let file = entry.unwrap();
            file.file_name().to_string_lossy().starts_with("shared.json.corrupt-")
                && fs::read(file.path()).unwrap() == zeros
        }));
        fs::write(&backup, b"[]").unwrap();
        fs::write(&path, zeros).unwrap();
        assert!(SharedStore::load(path).values.is_empty());
        fs::remove_dir_all(dir).unwrap();
    }
}
