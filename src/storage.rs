use crate::model::State;
use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
};

pub fn data_path() -> Result<PathBuf, String> {
    directories::ProjectDirs::from("", "TarkovTracker", "TarkovTracker")
        .map(|dirs| dirs.data_local_dir().join("profiles.json"))
        .ok_or_else(|| "Cannot locate the local application data folder.".into())
}

pub fn load(path: &Path) -> Result<State, String> {
    let metadata = fs::metadata(path).map_err(|e| e.to_string())?;
    if metadata.len() > 10 * 1024 * 1024 {
        return Err("Backup is larger than the 10 MB limit.".into());
    }
    let state: State = serde_json::from_slice(&fs::read(path).map_err(|e| e.to_string())?)
        .map_err(|e| format!("Cannot read profile data: {e}"))?;
    state.validate()?;
    Ok(state)
}

// Keep the previous valid save. Never truncate the current file in place.
pub fn save(path: &Path, state: &State) -> Result<(), String> {
    state.validate()?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let bytes = serde_json::to_vec_pretty(state).map_err(|e| e.to_string())?;
    let temp = path.with_extension("json.tmp");
    let backup = path.with_extension("json.bak");
    let mut file = OpenOptions::new().write(true).create_new(true).open(&temp)
        .map_err(|e| format!("Cannot create save file (another app may be open, or a stale .tmp file needs review): {e}"))?;
    let result = (|| {
        file.write_all(&bytes).map_err(|e| e.to_string())?;
        file.sync_all().map_err(|e| e.to_string())?;
        drop(file);
        if path.exists() {
            if backup.exists() {
                fs::remove_file(&backup).map_err(|e| e.to_string())?;
            }
            fs::rename(path, &backup).map_err(|e| e.to_string())?;
        }
        if let Err(error) = fs::rename(&temp, path) {
            if backup.exists() && !path.exists() {
                let _ = fs::rename(&backup, path);
            }
            return Err(error.to_string());
        }
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_rotates_previous_state_and_rejects_invalid_import() {
        let dir = std::env::temp_dir().join(format!(
            "tarkov-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("profiles.json");
        let mut state = State::default();
        state.profiles[0]
            .save_route(crate::model::RoutePlan {
                name: "Saved path".into(),
                map: "Customs".into(),
                points: vec![[0.1, 0.2], [0.8, 0.9]],
            })
            .unwrap();
        save(&path, &state).unwrap();
        state.profiles[0].name = "Updated".into();
        save(&path, &state).unwrap();
        assert_eq!(load(&path).unwrap().profiles[0].name, "Updated");
        assert_eq!(
            load(&path).unwrap().profiles[0].routes[0].points,
            vec![[0.1, 0.2], [0.8, 0.9]]
        );
        assert_eq!(
            load(&path.with_extension("json.bak")).unwrap().profiles[0].name,
            "PvE"
        );
        state.schema_version = 999;
        assert!(save(&path, &state).is_err());
        assert_eq!(load(&path).unwrap().profiles[0].name, "Updated");
        fs::remove_dir_all(dir).unwrap();
    }
}
