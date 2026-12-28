use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum MissionSort {
    #[default]
    Unlock,
    Alphabetical,
}
fn default_startup_profile() -> String {
    "PvP".into()
}
fn default_wheel_sensitivity() -> f32 {
    1.0
}

pub const SCHEMA_VERSION: u32 = 1;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default = "default_startup_profile")]
    pub startup_profile: String,
    #[serde(default)]
    pub toolbar_hidden: bool,
    #[serde(default)]
    pub craft_per_batch: bool,
    #[serde(default)]
    pub craft_collapsed: std::collections::BTreeSet<String>,
    #[serde(default)]
    pub craft_order: Vec<String>,
    #[serde(default = "default_wheel_sensitivity")]
    pub wheel_sensitivity: f32,
    #[serde(default)]
    pub mission_sort: MissionSort,
    pub dark_mode: bool,
    pub text_size: f32,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            startup_profile: default_startup_profile(),
            toolbar_hidden: false,
            craft_per_batch: false,
            craft_collapsed: Default::default(),
            craft_order: Vec::new(),
            wheel_sensitivity: 1.0,
            mission_sort: MissionSort::Unlock,
            dark_mode: true,
            text_size: 16.0,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct State {
    #[serde(default)]
    pub settings: Settings,
    pub schema_version: u32,
    pub selected_profile: usize,
    pub profiles: Vec<Profile>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Profile {
    #[serde(default)]
    pub routes: Vec<RoutePlan>,
    pub name: String,
    pub entries: Vec<Entry>,
    pub next_id: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Mission,
    Construction,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Status {
    #[serde(rename = "Planned", alias = "Unmarked")]
    Unmarked,
    Active,
    Complete,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Objective {
    #[serde(default)]
    pub quantity: Option<u32>,
    #[serde(default)]
    pub collected: u32,
    #[serde(default)]
    pub found_in_raid: bool,
    pub text: String,
    pub complete: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Entry {
    #[serde(default)]
    pub tier: Option<u32>,
    #[serde(default)]
    pub unlock_order: Option<u32>,
    #[serde(default)]
    pub trader: String,
    #[serde(default)]
    pub maps: Vec<String>,
    #[serde(default)]
    pub catalog_key: Option<String>,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub objectives: Vec<Objective>,
    #[serde(default)]
    pub archived_objectives: Vec<Objective>,
    pub id: u64,
    pub kind: Kind,
    pub title: String,
    pub location: String,
    pub status: Status,
    pub notes: String,
    pub requirements: Vec<Requirement>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Requirement {
    pub item: String,
    pub needed: u32,
    pub collected: u32,
    pub found_in_raid: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            settings: Settings::default(),
            schema_version: SCHEMA_VERSION,
            selected_profile: 1,
            profiles: ["PvE", "PvP"]
                .into_iter()
                .map(|name| Profile {
                    routes: Vec::new(),
                    name: name.into(),
                    entries: Vec::new(),
                    next_id: 1,
                })
                .collect(),
        }
    }
}

impl State {
    pub fn apply_startup_profile(&mut self) {
        self.selected_profile = self
            .profiles
            .iter()
            .position(|profile| {
                profile
                    .name
                    .eq_ignore_ascii_case(&self.settings.startup_profile)
            })
            .or_else(|| {
                self.profiles
                    .iter()
                    .position(|profile| profile.name.eq_ignore_ascii_case("PvP"))
            })
            .unwrap_or(0);
    }
    pub fn validate(&self) -> Result<(), String> {
        let craft_names = self
            .settings
            .craft_order
            .iter()
            .chain(&self.settings.craft_collapsed);
        if self.settings.craft_order.len() > 200
            || self.settings.craft_collapsed.len() > 200
            || craft_names.clone().any(|n| n.is_empty() || n.len() > 160)
            || self
                .settings
                .craft_order
                .iter()
                .collect::<std::collections::BTreeSet<_>>()
                .len()
                != self.settings.craft_order.len()
        {
            return Err("Invalid craft layout preferences.".into());
        }
        if self.settings.startup_profile.trim().is_empty() {
            return Err("Startup profile cannot be empty.".into());
        }
        if !self.settings.text_size.is_finite() || !(12.0..=26.0).contains(&self.settings.text_size)
        {
            return Err("Text size must be between 12 and 26.".into());
        }
        if !self.settings.wheel_sensitivity.is_finite()
            || !(0.2..=3.0).contains(&self.settings.wheel_sensitivity)
        {
            return Err("Map wheel sensitivity must be between 0.2 and 3.".into());
        }
        if self.schema_version != SCHEMA_VERSION {
            return Err("Unsupported backup version; use a compatible app version.".into());
        }
        if self.profiles.is_empty() || self.selected_profile >= self.profiles.len() {
            return Err("Backup has no valid selected profile.".into());
        }
        for profile in &self.profiles {
            if profile.name.trim().is_empty() {
                return Err("Profile names cannot be empty.".into());
            }
            if profile.routes.len() > 64 {
                return Err("Too many saved routes in a profile.".into());
            }
            let mut route_keys = std::collections::HashSet::new();
            for route in &profile.routes {
                route.validate()?;
                if !route_keys.insert((&route.map, &route.name)) {
                    return Err("Duplicate saved route name for this map.".into());
                }
            }
            let mut ids = std::collections::HashSet::new();
            for entry in &profile.entries {
                if entry.id == 0 || !ids.insert(entry.id) || entry.id >= profile.next_id {
                    return Err("Backup has invalid or duplicate entry IDs.".into());
                }
                if entry.title.trim().is_empty() {
                    return Err("Entry titles cannot be empty.".into());
                }
                for objective in entry.objectives.iter().chain(&entry.archived_objectives) {
                    if let Some(quantity) = objective.quantity {
                        if quantity == 0
                            || objective.collected > quantity
                            || objective.complete != (objective.collected == quantity)
                        {
                            return Err("Invalid objective counter progress.".into());
                        }
                    } else if objective.collected != 0 {
                        return Err("Objective counter is missing its target.".into());
                    }
                }
                for requirement in &entry.requirements {
                    if requirement.item.trim().is_empty()
                        || requirement.needed == 0
                        || requirement.collected > requirement.needed
                    {
                        return Err("Backup contains an invalid item requirement.".into());
                    }
                }
            }
            if profile.next_id == 0 || profile.next_id == u64::MAX {
                return Err("Profile entry limit reached.".into());
            }
        }
        Ok(())
    }
}

impl Profile {
    pub fn add_entry(&mut self, kind: Kind, title: &str) -> Result<(), String> {
        let title = title.trim();
        if title.is_empty() {
            return Err("Enter a title first.".into());
        }
        let next_id = self
            .next_id
            .checked_add(1)
            .filter(|id| *id < u64::MAX)
            .ok_or("Profile entry limit reached.")?;
        self.entries.push(Entry {
            tier: None,
            unlock_order: None,
            trader: String::new(),
            maps: Vec::new(),
            catalog_key: None,
            source: String::new(),
            objectives: Vec::new(),
            archived_objectives: Vec::new(),
            id: self.next_id,
            kind,
            title: title.into(),
            location: String::new(),
            status: Status::Unmarked,
            notes: String::new(),
            requirements: Vec::new(),
        });
        self.next_id = next_id;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profiles_keep_independent_progress_and_ids() {
        let mut state = State::default();
        state.profiles[0].add_entry(Kind::Mission, "Debut").unwrap();
        state.profiles[1]
            .add_entry(Kind::Construction, "Workbench level 1")
            .unwrap();
        state.profiles[0].entries[0].status = Status::Complete;
        assert_eq!(state.profiles[1].entries[0].status, Status::Unmarked);
        assert_eq!(state.profiles[1].entries[0].id, 1);
        assert!(state.validate().is_ok());
    }

    #[test]
    fn invalid_backups_and_empty_titles_are_rejected() {
        let mut state = State::default();
        assert!(state.profiles[0].add_entry(Kind::Mission, "  ").is_err());
        state.profiles[0].add_entry(Kind::Mission, "Task").unwrap();
        let duplicate = state.profiles[0].entries[0].clone();
        state.profiles[0].entries.push(duplicate);
        assert!(state.validate().is_err());
        state.schema_version += 1;
        assert!(state.validate().is_err());
    }

    #[test]
    fn backup_round_trip_preserves_notes_and_progress() {
        let mut state = State::default();
        state.profiles[0]
            .add_entry(Kind::Construction, "Generator")
            .unwrap();
        state.profiles[0].entries[0].requirements.push(Requirement {
            item: "Example item".into(),
            needed: 3,
            collected: 2,
            found_in_raid: false,
        });
        state.profiles[0].entries[0].notes = "Check prerequisites".into();
        let restored: State =
            serde_json::from_str(&serde_json::to_string(&state).unwrap()).unwrap();
        assert!(restored.validate().is_ok());
        assert_eq!(restored.profiles[0].entries[0].requirements[0].collected, 2);
        assert_eq!(restored.profiles[0].entries[0].notes, "Check prerequisites");
    }
}

pub fn station_levels(profile: &Profile) -> std::collections::BTreeMap<String, Vec<usize>> {
    let mut groups = std::collections::BTreeMap::<String, Vec<usize>>::new();
    for (index, entry) in profile
        .entries
        .iter()
        .enumerate()
        .filter(|(_, e)| e.kind == Kind::Construction)
    {
        let station = entry
            .catalog_key
            .as_deref()
            .and_then(|key| key.strip_prefix("hideout:"))
            .and_then(|key| key.rsplit_once(':'))
            .map(|(name, _)| name.to_string())
            .unwrap_or_else(|| entry.title.clone());
        groups.entry(station).or_default().push(index);
    }
    for indices in groups.values_mut() {
        indices.sort_by_key(|index| {
            profile.entries[*index]
                .catalog_key
                .as_deref()
                .and_then(|key| key.rsplit(':').next())
                .and_then(|level| level.parse::<u32>().ok())
                .unwrap_or(0)
        });
    }
    groups
}

#[cfg(test)]
mod presentation_tests {
    use super::*;
    #[test]
    fn settings_round_trip_and_old_saves_have_defaults() {
        let mut state = State::default();
        state.settings.dark_mode = false;
        state.settings.text_size = 22.0;
        let json = serde_json::to_value(&state).unwrap();
        let restored: State = serde_json::from_value(json.clone()).unwrap();
        assert!(!restored.settings.dark_mode);
        assert_eq!(restored.settings.text_size, 22.0);
        let mut old = json;
        old.as_object_mut().unwrap().remove("settings");
        assert!(
            serde_json::from_value::<State>(old)
                .unwrap()
                .settings
                .dark_mode
        );
        state.settings.text_size = 100.0;
        assert!(state.validate().is_err());
    }
    #[test]
    fn station_progress_advances_without_losing_recipe() {
        let mut state = State::default();
        crate::catalog::install(&mut state).unwrap();
        let profile = &mut state.profiles[0];
        let groups = station_levels(profile);
        let indices = &groups["Workbench"];
        assert_eq!(indices.len(), 3);
        let recipe = profile.entries[indices[0]].objectives[0].text.clone();
        profile.entries[indices[0]].status = Status::Complete;
        assert_eq!(
            indices
                .iter()
                .find(|i| profile.entries[**i].status != Status::Complete),
            Some(&indices[1])
        );
        for index in indices {
            profile.entries[*index].status = Status::Complete;
        }
        assert!(indices
            .iter()
            .all(|i| profile.entries[*i].status == Status::Complete));
        profile.entries[indices[0]].status = Status::Unmarked;
        assert_eq!(profile.entries[indices[0]].objectives[0].text, recipe);
    }
}

pub fn sort_missions(profile: &Profile, indices: &mut [usize], sort: MissionSort) {
    indices.sort_by(|a, b| {
        let a = &profile.entries[*a];
        let b = &profile.entries[*b];
        let progression = match sort {
            MissionSort::Unlock => (a.tier.unwrap_or(u32::MAX), a.unlock_order.unwrap_or(0))
                .cmp(&(b.tier.unwrap_or(u32::MAX), b.unlock_order.unwrap_or(0))),
            MissionSort::Alphabetical => std::cmp::Ordering::Equal,
        };
        progression
            .then_with(|| a.title.cmp(&b.title))
            .then_with(|| a.id.cmp(&b.id))
    });
}

#[cfg(test)]
mod sorting_tests {
    use super::*;
    #[test]
    fn sorts_by_tier_and_unlock_count_with_unknowns_last_and_alphabetical_override() {
        let mut state = State::default();
        let profile = &mut state.profiles[0];
        for title in ["Zeta", "Alpha", "Beta", "Custom"] {
            profile.add_entry(Kind::Mission, title).unwrap();
        }
        profile.entries[0].tier = Some(1);
        profile.entries[0].unlock_order = Some(3);
        profile.entries[1].tier = Some(2);
        profile.entries[1].unlock_order = Some(0);
        profile.entries[2].tier = Some(1);
        profile.entries[2].unlock_order = Some(1);
        let mut indices = vec![0, 1, 2, 3];
        sort_missions(profile, &mut indices, MissionSort::Unlock);
        assert_eq!(indices, vec![2, 0, 1, 3]);
        sort_missions(profile, &mut indices, MissionSort::Alphabetical);
        assert_eq!(indices, vec![1, 2, 3, 0]);
    }
    #[test]
    fn old_settings_receive_new_defaults_and_preferences_round_trip() {
        let mut state = State::default();
        let mut json = serde_json::to_value(&state).unwrap();
        let old = json["settings"].as_object_mut().unwrap();
        old.remove("wheel_sensitivity");
        old.remove("mission_sort");
        let restored: State = serde_json::from_value(json).unwrap();
        assert_eq!(restored.settings.wheel_sensitivity, 1.0);
        assert_eq!(restored.settings.mission_sort, MissionSort::Unlock);
        state.settings.wheel_sensitivity = 2.0;
        state.settings.mission_sort = MissionSort::Alphabetical;
        let restored: State =
            serde_json::from_str(&serde_json::to_string(&state).unwrap()).unwrap();
        assert_eq!(restored.settings.wheel_sensitivity, 2.0);
        assert_eq!(restored.settings.mission_sort, MissionSort::Alphabetical);
        state.settings.wheel_sensitivity = 100.0;
        assert!(state.validate().is_err());
    }
}

impl Objective {
    pub fn new(text: String, counted: bool) -> Self {
        let mut objective = Self {
            text,
            complete: false,
            quantity: None,
            collected: 0,
            found_in_raid: false,
        };
        objective.prepare(counted);
        objective
    }
    pub fn prepare(&mut self, counted: bool) -> bool {
        let mut changed = false;
        if counted && self.quantity.is_none() {
            if let Some(quantity) = objective_quantity(&self.text) {
                self.quantity = Some(quantity);
                self.set_completed(self.complete);
                changed = true;
            }
        }
        let lower = self.text.to_lowercase();
        let fir = lower.contains("found in raid")
            || lower.contains("found-in-raid")
            || (lower.starts_with("find ") && lower.contains("in raid"));
        if fir && !self.found_in_raid {
            self.found_in_raid = true;
            changed = true;
        }
        changed
    }
    pub fn set_count(&mut self, count: u32) {
        if let Some(quantity) = self.quantity {
            self.collected = count.min(quantity);
            self.complete = self.collected == quantity;
        }
    }
    pub fn set_completed(&mut self, complete: bool) {
        self.complete = complete;
        if let Some(quantity) = self.quantity {
            self.collected = if complete { quantity } else { 0 };
        }
    }
}

fn objective_quantity(text: &str) -> Option<u32> {
    let text = text.trim().to_lowercase();
    let text = text.strip_prefix("(optional)").unwrap_or(&text).trim();
    let rest = [
        "hand over ",
        "find ",
        "obtain ",
        "collect ",
        "eliminate ",
        "kill ",
        "plant ",
        "stash ",
        "mark ",
        "destroy ",
        "install ",
        "deliver ",
        "survive ",
        "locate ",
    ]
    .iter()
    .find_map(|action| text.strip_prefix(action))?;
    for word in rest.split_whitespace().take(7) {
        let word = word.trim_end_matches([',', ':', ';']);
        if word.chars().all(|c| c.is_ascii_digit()) && !word.is_empty() {
            return word.parse::<u32>().ok().filter(|n| *n > 0 && *n <= 99999);
        }
        if ![
            "the", "any", "a", "an", "total", "of", "at", "least", "in", "raid", "found", "and",
            "hand", "over", "extract",
        ]
        .contains(&word)
        {
            return None;
        }
    }
    None
}

#[cfg(test)]
mod objective_tests {
    use super::*;
    #[test]
    fn counts_items_and_targets_without_treating_weapon_names_or_room_numbers_as_quantities() {
        for (text, expected) in [
            ("Find 4 Salewa first aid kits in raid", Some(4)),
            ("Hand over 4 Salewa first aid kits", Some(4)),
            ("Eliminate any 5 targets on Ground Zero", Some(5)),
            ("Find the 5 item in raid: Adrenaline injector", Some(5)),
            ("Find AK-74 5.45x39 ammunition", None),
            ("(Optional) Find a way inside dorm room 114", None),
            ("Reach level 15", None),
            ("Find .45 ACP ammunition", None),
            ("Find .366 TKM ammunition", None),
        ] {
            assert_eq!(
                Objective::new(text.into(), true).quantity,
                expected,
                "{text}"
            );
        }
        assert!(Objective::new("Find 4 Salewa kits in raid".into(), true).found_in_raid);
        assert!(!Objective::new("Locate the camp on Woods".into(), true).found_in_raid);
    }
    #[test]
    fn legacy_completion_and_partial_counts_survive_migration_and_backup() {
        let old = r#"{"text":"Find 4 Salewa kits in raid","complete":true}"#;
        let mut objective: Objective = serde_json::from_str(old).unwrap();
        assert!(objective.prepare(true));
        assert_eq!(objective.collected, 4);
        objective.set_count(1);
        assert!(!objective.complete);
        assert!(!objective.prepare(true));
        let restored: Objective =
            serde_json::from_str(&serde_json::to_string(&objective).unwrap()).unwrap();
        assert_eq!(restored.collected, 1);
        assert_eq!(restored.quantity, Some(4));
        objective.set_count(100);
        assert!(objective.complete);
        assert_eq!(objective.collected, 4);
        objective.set_completed(false);
        assert_eq!(objective.collected, 0);
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RoutePlan {
    pub name: String,
    pub map: String,
    pub points: Vec<[f32; 2]>,
}
impl RoutePlan {
    pub fn validate(&self) -> Result<(), String> {
        if self.name.trim().is_empty()
            || self.name.chars().count() > 80
            || self.map.trim().is_empty()
            || self.map.chars().count() > 80
        {
            return Err("Route and map names must be 1–80 characters.".into());
        }
        if !(2..=256).contains(&self.points.len()) {
            return Err("A saved route needs 2–256 waypoints.".into());
        }
        if self
            .points
            .iter()
            .flatten()
            .any(|n| !n.is_finite() || !(0.0..=1.0).contains(n))
        {
            return Err("Route points must be valid normalized map coordinates.".into());
        }
        Ok(())
    }
}
impl Profile {
    pub fn save_route(&mut self, route: RoutePlan) -> Result<(), String> {
        route.validate()?;
        if let Some(existing) = self
            .routes
            .iter_mut()
            .find(|saved| saved.map == route.map && saved.name == route.name)
        {
            *existing = route;
        } else {
            if self.routes.len() >= 64 {
                return Err("This profile already has 64 saved routes.".into());
            }
            self.routes.push(route);
        }
        Ok(())
    }
}
#[cfg(test)]
mod route_tests {
    use super::*;
    #[test]
    fn routes_are_profile_local_editable_and_survive_old_save_imports_and_round_trips() {
        let mut state = State::default();
        let mut old = serde_json::to_value(&state).unwrap();
        old["profiles"][0].as_object_mut().unwrap().remove("routes");
        assert!(serde_json::from_value::<State>(old).unwrap().profiles[0]
            .routes
            .is_empty());
        let route = RoutePlan {
            name: "Customs approach".into(),
            map: "Customs".into(),
            points: vec![[0.1, 0.2], [0.8, 0.9]],
        };
        state.profiles[0].save_route(route.clone()).unwrap();
        assert!(state.profiles[1].routes.is_empty());
        let mut updated = route.clone();
        updated.points[1] = [0.7, 0.6];
        state.profiles[0].save_route(updated.clone()).unwrap();
        assert_eq!(state.profiles[0].routes.len(), 1);
        let restored: State =
            serde_json::from_str(&serde_json::to_string(&state).unwrap()).unwrap();
        assert_eq!(restored.profiles[0].routes[0], updated);
        assert!(restored.validate().is_ok());
        let mut invalid = route;
        invalid.points[0] = [f32::NAN, 0.0];
        assert!(invalid.validate().is_err());
        invalid.points[0] = [2.0, 0.0];
        assert!(invalid.validate().is_err());
    }
}

impl Entry {
    pub fn toggle_status(&mut self, flag: Status) {
        self.status = if self.status == flag {
            Status::Unmarked
        } else {
            flag
        };
    }
}
#[cfg(test)]
mod workspace_tests {
    use super::*;
    #[test]
    fn status_flags_are_exclusive_toggle_off_and_keep_legacy_backups_readable() {
        assert_eq!(
            serde_json::from_str::<Status>("\"Planned\"").unwrap(),
            Status::Unmarked
        );
        let mut profile = State::default().profiles.remove(0);
        profile.add_entry(Kind::Mission, "Task").unwrap();
        let entry = &mut profile.entries[0];
        entry.toggle_status(Status::Active);
        assert_eq!(entry.status, Status::Active);
        entry.toggle_status(Status::Complete);
        assert_eq!(entry.status, Status::Complete);
        entry.toggle_status(Status::Complete);
        assert_eq!(entry.status, Status::Unmarked);
        assert_eq!(serde_json::to_string(&entry.status).unwrap(), "\"Planned\"");
    }
    #[test]
    fn toolbar_visibility_is_saved_and_old_settings_default_to_visible() {
        let mut state = State::default();
        state.settings.toolbar_hidden = true;
        let json = serde_json::to_value(&state).unwrap();
        assert!(
            serde_json::from_value::<State>(json.clone())
                .unwrap()
                .settings
                .toolbar_hidden
        );
        let mut old = json;
        old["settings"]
            .as_object_mut()
            .unwrap()
            .remove("toolbar_hidden");
        assert!(
            !serde_json::from_value::<State>(old)
                .unwrap()
                .settings
                .toolbar_hidden
        );
    }
}

#[cfg(test)]
mod profile_default_tests {
    use super::*;
    #[test]
    fn pvp_is_the_default_and_saved_startup_choice_overrides_last_selection() {
        let mut state = State::default();
        assert_eq!(state.profiles[state.selected_profile].name, "PvP");
        state.selected_profile = 0;
        state.apply_startup_profile();
        assert_eq!(state.selected_profile, 1);
        state.settings.startup_profile = "PvE".into();
        state.selected_profile = 1;
        let mut restored: State =
            serde_json::from_str(&serde_json::to_string(&state).unwrap()).unwrap();
        restored.apply_startup_profile();
        assert_eq!(restored.selected_profile, 0);
        let mut old = serde_json::to_value(&state).unwrap();
        old["settings"]
            .as_object_mut()
            .unwrap()
            .remove("startup_profile");
        let mut legacy: State = serde_json::from_value(old).unwrap();
        legacy.apply_startup_profile();
        assert_eq!(legacy.selected_profile, 1);
        legacy.profiles.truncate(1);
        legacy.apply_startup_profile();
        assert_eq!(legacy.selected_profile, 0);
    }
}

#[cfg(test)]
mod craft_preferences_tests {
    use super::*;
    #[test]
    fn craft_preferences_round_trip_default_and_reject_duplicate_order() {
        let mut state = State::default();
        assert!(!state.settings.craft_per_batch);
        state.settings.craft_per_batch = true;
        state.settings.craft_order = vec!["workbench".into(), "lavatory".into()];
        state.settings.craft_collapsed.insert("lavatory".into());
        let mut json = serde_json::to_value(&state).unwrap();
        let restored: State = serde_json::from_value(json.clone()).unwrap();
        restored.validate().unwrap();
        assert!(restored.settings.craft_per_batch);
        assert!(restored.settings.craft_collapsed.contains("lavatory"));
        assert_eq!(restored.settings.craft_order, state.settings.craft_order);
        for key in ["craft_per_batch", "craft_order", "craft_collapsed"] {
            json["settings"].as_object_mut().unwrap().remove(key);
        }
        let legacy: State = serde_json::from_value(json).unwrap();
        legacy.validate().unwrap();
        assert!(!legacy.settings.craft_per_batch);
        assert!(legacy.settings.craft_order.is_empty());
        state.settings.craft_order.push("workbench".into());
        assert!(state.validate().is_err());
    }
}
