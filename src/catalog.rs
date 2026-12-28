use crate::model::{Kind, Objective, State};
use serde::Deserialize;

#[derive(Deserialize)]
struct Catalog {
    entries: Vec<CatalogEntry>,
}
#[derive(Deserialize)]
struct CatalogEntry {
    #[serde(default)]
    tier: Option<u32>,
    #[serde(default)]
    unlock_order: Option<u32>,
    #[serde(default)]
    trader: String,
    #[serde(default)]
    maps: Vec<String>,
    key: String,
    kind: Kind,
    title: String,
    location: String,
    source: String,
    notes: String,
    objectives: Vec<String>,
}

// Stable source keys make repeated startup and backup migration idempotent.
// Exact objective matches keep progress; removed definitions are archived, never discarded.
pub fn install(state: &mut State) -> Result<usize, String> {
    let catalog: Catalog =
        serde_json::from_str(include_str!("../data/catalog.json")).map_err(|e| e.to_string())?;
    let mut added = 0;
    for profile in &mut state.profiles {
        let mut by_key = std::collections::HashMap::new();
        for (index, entry) in profile.entries.iter().enumerate() {
            if let Some(key) = &entry.catalog_key {
                by_key.entry(key.clone()).or_insert(index);
            }
        }
        for item in &catalog.entries {
            if let Some(&index) = by_key.get(&item.key) {
                let entry = &mut profile.entries[index];
                if entry.kind == Kind::Mission
                    && entry
                        .objectives
                        .iter()
                        .map(|o| &o.text)
                        .ne(item.objectives.iter())
                {
                    let mut previous = std::mem::take(&mut entry.objectives);
                    entry.objectives = item
                        .objectives
                        .iter()
                        .map(|text| {
                            if let Some(index) = previous.iter().position(|o| o.text == *text) {
                                previous.remove(index)
                            } else {
                                Objective::new(text.clone(), true)
                            }
                        })
                        .collect();
                    entry.archived_objectives.extend(previous);
                    added += 1;
                }
                for objective in &mut entry.objectives {
                    if objective.prepare(entry.kind == Kind::Mission) {
                        added += 1;
                    }
                }
                if entry.trader != item.trader
                    || entry.maps != item.maps
                    || entry.tier != item.tier
                    || entry.unlock_order != item.unlock_order
                {
                    entry.tier = item.tier;
                    entry.unlock_order = item.unlock_order;
                    entry.trader = item.trader.clone();
                    entry.maps = item.maps.clone();
                    added += 1;
                }
                continue;
            }
            profile.add_entry(item.kind, &item.title)?;
            let entry = profile
                .entries
                .last_mut()
                .ok_or("Cannot create catalog entry")?;
            entry.tier = item.tier;
            entry.unlock_order = item.unlock_order;
            entry.trader = item.trader.clone();
            entry.maps = item.maps.clone();
            entry.catalog_key = Some(item.key.clone());
            entry.location = item.location.clone();
            entry.source = item.source.clone();
            entry.notes = item.notes.clone();
            entry.objectives = item
                .objectives
                .iter()
                .map(|text| Objective::new(text.clone(), item.kind == Kind::Mission))
                .collect();
            by_key.insert(item.key.clone(), profile.entries.len() - 1);
            added += 1;
        }
    }
    state.validate()?;
    Ok(added)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn changed_definitions_archive_old_progress_and_keep_unchanged_objectives() {
        let mut state = State::default();
        install(&mut state).unwrap();
        let index = state.profiles[0]
            .entries
            .iter()
            .position(|e| e.kind == Kind::Mission && e.objectives.len() >= 2)
            .unwrap();
        let entry = &mut state.profiles[0].entries[index];
        let id = entry.id;
        entry.objectives[0].text = "Old task objective before update".into();
        entry.objectives[0].set_completed(true);
        entry.objectives[1].set_completed(true);
        entry.status = crate::model::Status::Active;
        assert!(install(&mut state).unwrap() > 0);
        let entry = &state.profiles[0].entries[index];
        assert_eq!(entry.id, id);
        assert_eq!(entry.status, crate::model::Status::Active);
        assert!(!entry.objectives[0].complete);
        assert!(entry.objectives[1].complete);
        assert_eq!(entry.archived_objectives.len(), 1);
        assert!(entry.archived_objectives[0].complete);
        assert!(state.profiles[1].entries[index]
            .archived_objectives
            .is_empty());
        assert_eq!(install(&mut state).unwrap(), 0);
        let restored: State =
            serde_json::from_str(&serde_json::to_string(&state).unwrap()).unwrap();
        restored.validate().unwrap();
        assert!(restored.profiles[0].entries[index].archived_objectives[0].complete);
    }
    #[test]
    fn snapshot_is_complete_and_installs_without_overwriting_progress() {
        let mut state = State::default();
        state.profiles[0]
            .add_entry(Kind::Mission, "My custom task")
            .unwrap();
        assert!(install(&mut state).unwrap() > 1000);
        let entry = state.profiles[0]
            .entries
            .iter_mut()
            .find(|e| e.title == "Debut")
            .unwrap();
        assert!(!entry.objectives.is_empty());
        assert_eq!(entry.trader, "Prapor");
        assert!(entry.maps.iter().any(|map| map == "Customs"));
        entry.trader.clear();
        entry.objectives[0].set_completed(true);
        assert_eq!(install(&mut state).unwrap(), 1);
        assert_eq!(install(&mut state).unwrap(), 0);
        assert!(
            state.profiles[0]
                .entries
                .iter()
                .find(|e| e.title == "Debut")
                .unwrap()
                .objectives[0]
                .complete
        );
        assert!(
            !state.profiles[1]
                .entries
                .iter()
                .find(|e| e.title == "Debut")
                .unwrap()
                .objectives[0]
                .complete
        );
        let restored: State =
            serde_json::from_str(&serde_json::to_string(&state).unwrap()).unwrap();
        assert!(
            restored.profiles[0]
                .entries
                .iter()
                .find(|e| e.title == "Debut")
                .unwrap()
                .objectives[0]
                .complete
        );
        assert!(restored.validate().is_ok());
    }
    #[test]
    fn counted_objectives_migrate_once_preserve_partial_progress_and_remain_profile_local() {
        let mut state = State::default();
        install(&mut state).unwrap();
        let index = state.profiles[0]
            .entries
            .iter()
            .position(|e| e.title == "Shortage")
            .unwrap();
        let target = state.profiles[0].entries[index].objectives[0]
            .quantity
            .unwrap();
        state.profiles[0].entries[index].objectives[0].set_count(1);
        assert_eq!(install(&mut state).unwrap(), 0);
        assert_eq!(state.profiles[0].entries[index].objectives[0].collected, 1);
        assert_eq!(state.profiles[1].entries[index].objectives[0].collected, 0);
        let saved = serde_json::to_string(&state).unwrap();
        let restored: State = serde_json::from_str(&saved).unwrap();
        assert_eq!(
            restored.profiles[0].entries[index].objectives[0].collected,
            1
        );
        let old = &mut state.profiles[0].entries[index].objectives[0];
        old.quantity = None;
        old.collected = 0;
        old.complete = true;
        assert_eq!(install(&mut state).unwrap(), 1);
        assert_eq!(
            state.profiles[0].entries[index].objectives[0].collected,
            target
        );
        assert!(state.validate().is_ok());
    }
}
