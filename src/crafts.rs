use eframe::egui;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    path::PathBuf,
    sync::mpsc,
    time::{SystemTime, UNIX_EPOCH},
};
#[derive(Clone, Deserialize, Serialize)]
struct Craft {
    station: String,
    product: String,
    level: u32,
    duration: f64,
    cost: f64,
    revenue: f64,
    count: f64,
    unlock: String,
}
impl Craft {
    fn batch(&self) -> f64 {
        self.revenue - self.cost
    }
    fn hourly(&self) -> f64 {
        self.batch() * 3600.0 / self.duration
    }
    fn valid(&self) -> bool {
        !self.station.is_empty()
            && self.station.len() < 160
            && !self.product.is_empty()
            && self.product.len() < 300
            && self.duration.is_finite()
            && self.duration > 0.0
            && self.cost.is_finite()
            && self.cost >= 0.0
            && self.revenue.is_finite()
            && self.revenue > 0.0
            && self.count.is_finite()
            && self.count > 0.0
            && self.hourly().is_finite()
    }
}
#[derive(Default, Deserialize, Serialize)]
struct Snapshot {
    fetched: u64,
    modes: BTreeMap<String, Vec<Craft>>,
}
impl Snapshot {
    fn valid(&self) -> bool {
        ["regular", "pve"].iter().all(|m| {
            self.modes.get(*m).is_some_and(|rows| {
                !rows.is_empty() && rows.len() <= 5000 && rows.iter().all(Craft::valid)
            })
        })
    }
}
pub struct Crafts {
    snapshot: Snapshot,
    pending: Option<mpsc::Receiver<Result<Snapshot, String>>>,
    started: bool,
    cache: PathBuf,
    status: String,
}
impl Crafts {
    pub fn new(cache: PathBuf) -> Self {
        let snapshot = std::fs::metadata(&cache)
            .ok()
            .filter(|m| m.len() < 4_000_000)
            .and_then(|_| std::fs::read(&cache).ok())
            .filter(|b| b.len() < 4_000_000)
            .and_then(|b| serde_json::from_slice::<Snapshot>(&b).ok())
            .filter(Snapshot::valid)
            .unwrap_or_default();
        Self {
            snapshot,
            pending: None,
            started: false,
            cache,
            status: String::new(),
        }
    }
    fn refresh(&mut self, ctx: &egui::Context) {
        if self.pending.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.pending = Some(rx);
        self.status = "Fetching PvP and PvE craft prices…".into();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result = fetch();
            let _ = tx.send(result);
            ctx.request_repaint();
        });
    }
    pub fn tick(&mut self, ctx: &egui::Context) {
        if !self.started {
            self.started = true;
            self.refresh(ctx);
        }
        let result = self.pending.as_ref().and_then(|rx| match rx.try_recv() {
            Ok(v) => Some(v),
            Err(mpsc::TryRecvError::Disconnected) => Some(Err("Craft worker disconnected".into())),
            Err(_) => None,
        });
        if let Some(result) = result {
            self.pending = None;
            match result {
                Ok(snapshot) => {
                    self.snapshot = snapshot;
                    self.status = "Updated. Estimates are not guaranteed sale prices.".into();
                    let saved = serde_json::to_vec(&self.snapshot)
                        .map_err(|e| e.to_string())
                        .and_then(|b| std::fs::write(&self.cache, b).map_err(|e| e.to_string()));
                    if let Err(e) = saved {
                        self.status =
                            format!("Updated for this session; cache could not be saved: {e}");
                    }
                }
                Err(e) => {
                    self.status = format!("Refresh failed; keeping any previous snapshot. {e}")
                }
            }
        }
    }
    pub fn show(&mut self, ui: &mut egui::Ui, pve: bool) {
        ui.heading("HIDEOUT / CRAFT INTELLIGENCE");
        if ui
            .add_enabled(
                self.pending.is_none(),
                egui::Button::new("Update best crafts"),
            )
            .clicked()
        {
            self.refresh(ui.ctx());
        }
        ui.label(&self.status);
        ui.hyperlink_to(
            "Price and recipe source: Tarkov.dev",
            "https://tarkov.dev/hideout-profit/",
        );
        ui.small("Estimated gross margin: flea output value − flea consumed-material cost. Excludes flea fees, fuel, skills, unlock availability and reusable tool purchase cost. All station levels included; verify availability in game. Missing-price / quest-item recipes are excluded.");
        if self.snapshot.fetched > 0 {
            ui.small(format!(
                "Snapshot: {} (Unix UTC seconds) · {}",
                self.snapshot.fetched,
                if pve { "PvE" } else { "PvP" }
            ));
        }
        let mode = if pve { "pve" } else { "regular" };
        let Some(rows) = self.snapshot.modes.get(mode) else {
            ui.label("No cached crafts yet. Connect to the internet and use Update best crafts.");
            return;
        };
        let mut stations: BTreeMap<&str, Vec<&Craft>> = BTreeMap::new();
        for row in rows {
            stations.entry(&row.station).or_default().push(row);
        }
        egui::ScrollArea::vertical().auto_shrink([false,false]).show(ui,|ui|{for (station,rows) in stations {
            egui::Frame::group(ui.style()).fill(crate::theme::mission_surface(ui.visuals().dark_mode)).show(ui,|ui|{
                ui.strong(station.to_uppercase());
                for (label,hourly) in [("Best per hour",true),("Best per batch",false)] {
                    let best=rows.iter().max_by(|a,b|{let score=|c:&&&Craft|if hourly{c.hourly()}else{c.batch()};score(a).total_cmp(&score(b))}).unwrap();
                    ui.label(format!("{label}: {} ×{} · Station Lv.{}",best.product,best.count,best.level));
                    ui.label(format!("{:.0} ₽ / hour   |   {:.0} ₽ / batch   |   {:.0} min   |   Inputs {:.0} ₽",best.hourly(),best.batch(),best.duration/60.0,best.cost));
                    if !best.unlock.is_empty(){ui.small(format!("Requires task unlock: {}",best.unlock));}
                    if best.batch()<0.0 {ui.small("No profitable priced recipe for this ranking.");}
                }
            });ui.add_space(8.0);
        }});
    }
}
fn fetch() -> Result<Snapshot, String> {
    let root = std::env::var_os("SystemRoot")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("C:/Windows"));
    let mut cmd =
        std::process::Command::new(root.join("System32/WindowsPowerShell/v1.0/powershell.exe"));
    cmd.args([
        "-NoProfile",
        "-NonInteractive",
        "-Command",
        include_str!("../scripts/fetch-crafts.ps1"),
    ]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    let out = cmd.output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr)
            .chars()
            .take(400)
            .collect());
    }
    if out.stdout.len() > 4_000_000 {
        return Err("Craft response too large".into());
    }
    let snapshot = Snapshot {
        fetched: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_secs(),
        modes: serde_json::from_slice(&out.stdout).map_err(|e| e.to_string())?,
    };
    if !snapshot.valid() {
        return Err("Invalid or empty craft data".into());
    }
    Ok(snapshot)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn failure_keeps_snapshot_and_does_not_restart_on_redraw() {
        let ctx = egui::Context::default();
        let mut view = Crafts::new(PathBuf::from("nonexistent-craft-cache-fixture"));
        view.started = true;
        view.snapshot.fetched = 123;
        let (tx, rx) = mpsc::channel();
        view.pending = Some(rx);
        view.refresh(&ctx);
        view.refresh(&ctx); // in-flight refreshes must not replace the pending receiver
        tx.send(Err("offline".into())).unwrap();
        view.tick(&ctx);
        view.tick(&ctx);
        assert!(view.pending.is_none());
        assert_eq!(view.snapshot.fetched, 123);
        assert!(view.status.contains("offline"));
    }
    #[test]
    fn margins_and_validation() {
        let mut c = Craft {
            station: "Workbench".into(),
            product: "Ammo".into(),
            level: 1,
            duration: 1800.0,
            cost: 100.0,
            revenue: 400.0,
            count: 2.0,
            unlock: String::new(),
        };
        assert_eq!(c.batch(), 300.0);
        assert_eq!(c.hourly(), 600.0);
        assert!(c.valid());
        c.duration = 0.0;
        assert!(!c.valid());
        c.duration = f64::NAN;
        assert!(!c.valid());
    }
}
