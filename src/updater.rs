use eframe::egui;
use serde::Deserialize;
use std::{
    fs,
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::mpsc,
    time::{Duration, Instant},
};

#[derive(Deserialize)]
struct Reply {
    status: String,
    tag: String,
    exe_sha256: Option<String>,
}
struct Prepared {
    stage: PathBuf,
    target: PathBuf,
    hash: String,
    tag: String,
}
enum Outcome {
    Current(String),
    Available(String),
    Ready(Prepared),
}
#[derive(Default)]
pub struct Updater {
    pending: Option<mpsc::Receiver<Result<Outcome, String>>>,
    ready: Option<Prepared>,
    installing: Option<(Child, PathBuf, Instant)>,
    started: bool,
    startup_checked: bool,
    available: Option<String>,
    show_progress: bool,
    pub status: String,
}

fn powershell() -> Command {
    let root = std::env::var_os("SystemRoot")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("C:/Windows"));
    let mut command = Command::new(root.join("System32/WindowsPowerShell/v1.0/powershell.exe"));
    command.args([
        "-NoProfile",
        "-NonInteractive",
        "-ExecutionPolicy",
        "Bypass",
    ]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW: helpers never open a console.
    }
    command
}
fn run_prepare(check_only: bool) -> Result<Outcome, String> {
    if !cfg!(all(target_os = "windows", target_arch = "x86_64")) {
        return Err("Updates currently support Windows x64 only.".into());
    }
    let target = std::env::current_exe().map_err(|e| e.to_string())?;
    let parent = target
        .parent()
        .ok_or("Cannot locate the installed app folder")?;
    let suffix = format!(
        "{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_nanos()
    );
    if !check_only {
        let probe = parent.join(format!(".tarkov-update-write-check-{suffix}"));
        let file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&probe)
        .map_err(|_| {
            "The app folder is not writable. Extract the app to a folder you own before updating."
                .to_string()
        })?;
        drop(file);
        fs::remove_file(&probe).map_err(|e| e.to_string())?;
    }
    let stage = std::env::temp_dir().join(format!("tarkov-field-log-update-{suffix}"));
    fs::create_dir(&stage).map_err(|e| e.to_string())?;
    fs::write(
        stage.join("prepare.ps1"),
        include_str!("../scripts/prepare-update.ps1"),
    )
    .map_err(|e| e.to_string())?;
    fs::write(
        stage.join("install.ps1"),
        include_str!("../scripts/install-update.ps1"),
    )
    .map_err(|e| e.to_string())?;
    let mut command = powershell();
    command
        .arg("-File")
        .arg(stage.join("prepare.ps1"))
        .arg("-CurrentVersion")
        .arg(env!("CARGO_PKG_VERSION"))
        .arg("-StageDir")
        .arg(&stage)
        .stdin(Stdio::null());
    if check_only {
        command.arg("-CheckOnly");
    }
    let output = command
        .output()
        .map_err(|e| format!("Cannot start the Windows update helper: {e}"))?;
    if !output.status.success() {
        let error = String::from_utf8_lossy(&output.stderr)
            .chars()
            .take(600)
            .collect::<String>();
        return Err(format!("{error} (staging folder: {})", stage.display()));
    }
    let reply: Reply = serde_json::from_slice(&output.stdout)
        .map_err(|e| format!("Invalid update-helper response: {e}"))?;
    match reply.status.as_str() {
        "current" | "available" => {
            for name in ["prepare.ps1", "install.ps1"] {
                let _ = fs::remove_file(stage.join(name));
            }
            let _ = fs::remove_dir(&stage);
            if reply.status == "available" {
                Ok(Outcome::Available(reply.tag))
            } else {
                Ok(Outcome::Current(reply.tag))
            }
        }
        "ready" => {
            if check_only {
                return Err("Check-only update unexpectedly attempted preparation.".into());
            }
            let hash = reply
                .exe_sha256
                .filter(|value| value.len() == 64 && value.chars().all(|c| c.is_ascii_hexdigit()))
                .ok_or("Missing verified executable digest")?;
            if !stage.join("tarkov-tracker.exe").is_file() {
                return Err("Verified update executable is missing.".into());
            }
            Ok(Outcome::Ready(Prepared {
                stage,
                target,
                hash,
                tag: reply.tag,
            }))
        }
        _ => Err("Unknown update-helper result.".into()),
    }
}
impl Updater {
    pub fn waiting_to_restart(&self) -> bool {
        self.ready.is_some() || self.installing.is_some()
    }
    fn take_startup_check(&mut self) -> bool {
        !std::mem::replace(&mut self.startup_checked, true)
    }
    fn busy(&self) -> bool {
        self.pending.is_some() || self.ready.is_some() || self.installing.is_some() || self.started
    }
    fn begin(&mut self, ctx: &egui::Context, check_only: bool) {
        if self.busy() {
            return;
        }
        self.show_progress = !check_only;
        self.status = if check_only {
            "Checking for a newer release…"
        } else {
            "Downloading and verifying update…"
        }
        .into();
        let (sender, receiver) = mpsc::sync_channel(1);
        self.pending = Some(receiver);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result = run_prepare(check_only);
            let _ = sender.send(result);
            ctx.request_repaint();
        });
    }
    fn postpone(&mut self) {
        self.available = None;
        self.status = "Update postponed. You can check again in Settings.".into();
    }
    pub fn tick(&mut self, ctx: &egui::Context) {
        if self.take_startup_check() {
            self.begin(ctx, true);
        }
        self.poll();
        if let Some(tag) = self.available.clone() {
            let mut choice = None;
            egui::Window::new("Update available")
                .id(egui::Id::new("confirm_release_update"))
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .order(egui::Order::Foreground)
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.label(format!(
                        "Version {} is available. You have {}.",
                        tag,
                        env!("CARGO_PKG_VERSION")
                    ));
                    ui.label(
                        "Download, install, and restart now? Your saved profiles will be kept.",
                    );
                    ui.horizontal(|ui| {
                        if ui.button("Update and restart").clicked() {
                            choice = Some(true);
                        }
                        if ui.button("Later").clicked() {
                            choice = Some(false);
                        }
                    });
                });
            match choice {
                Some(true) => {
                    self.available = None;
                    self.begin(ctx, false);
                }
                Some(false) => self.postpone(),
                None => {}
            }
        }
        if self.show_progress && self.available.is_none() {
            egui::Window::new("Updating Tarkov Field Log")
                .id(egui::Id::new("update_progress"))
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .order(egui::Order::Foreground)
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.set_max_width(480.0);
                    ui.label(&self.status);
                    if ui
                        .button(if self.busy() { "Hide" } else { "Close" })
                        .clicked()
                    {
                        self.show_progress = false;
                    }
                });
        }
    }
    pub fn button(&mut self, ui: &mut egui::Ui) {
        if ui
            .add_enabled(
                !self.busy() && self.available.is_none(),
                egui::Button::new("Check for updates"),
            )
            .on_hover_text("Check GitHub. Ask for confirmation before downloading or restarting.")
            .clicked()
        {
            self.begin(ui.ctx(), true);
        }
        if !self.status.is_empty() {
            ui.label(&self.status);
        }
    }
    fn poll(&mut self) {
        let Some(receiver) = &self.pending else {
            return;
        };
        match receiver.try_recv() {
            Ok(result) => {
                self.pending = None;
                match result {
                    Ok(Outcome::Current(tag)) => {
                        self.status = format!(
                            "Up to date: installed {}, latest stable {}.",
                            env!("CARGO_PKG_VERSION"),
                            tag
                        )
                    }
                    Ok(Outcome::Available(tag)) => {
                        self.status = format!("{} is available.", tag);
                        self.available = Some(tag);
                    }
                    Ok(Outcome::Ready(prepared)) => {
                        self.status = format!(
                            "{} downloaded and verified. Saving progress before restart…",
                            prepared.tag
                        );
                        self.ready = Some(prepared);
                    }
                    Err(error) => self.status = format!("Update failed: {error}"),
                }
            }
            Err(mpsc::TryRecvError::Disconnected) => {
                self.pending = None;
                self.status = "Update worker ended unexpectedly; try again.".into();
            }
            Err(mpsc::TryRecvError::Empty) => {}
        }
    }
    pub fn install_if_ready(&mut self, ctx: &egui::Context, unsaved: bool) {
        if let Some((child, stage, began)) = &mut self.installing {
            let error = stage.join("install-error.txt");
            if error.is_file() {
                self.status = format!(
                    "Update installation failed: {}",
                    fs::read_to_string(error).unwrap_or_default()
                );
                self.installing = None;
                self.started = false;
                return;
            }
            match child.try_wait() {
                Ok(Some(code)) => {
                    self.status =
                        format!("Update installer stopped ({code}); the app was kept open.");
                    self.installing = None;
                    self.started = false;
                    return;
                }
                Err(error) => {
                    self.status = format!("Cannot monitor update installer: {error}");
                    self.installing = None;
                    self.started = false;
                    return;
                }
                Ok(None) => {}
            }
            if stage.join("install-armed.txt").is_file() {
                if unsaved {
                    self.status =
                        "Update is ready. Resolve the save error before the app can restart."
                            .into();
                } else {
                    self.started = true;
                    self.status = "Restarting to install the verified update…".into();
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            } else if began.elapsed() > Duration::from_secs(15) {
                let _ = child.kill();
                let _ = child.wait();
                self.status = "Update helper did not become ready. The app was kept open.".into();
                self.installing = None;
                self.started = false;
                return;
            }
            ctx.request_repaint_after(Duration::from_millis(100));
            return;
        }
        if self.ready.is_none() {
            return;
        }
        if unsaved {
            self.status =
                "Update is ready. Resolve the save error before the app can restart.".into();
            return;
        }
        let prepared = self.ready.take().unwrap();
        match spawn_installer(&prepared) {
            Ok(child) => {
                self.installing = Some((child, prepared.stage, Instant::now()));
                self.status = "Preparing verified update installation…".into();
                ctx.request_repaint_after(Duration::from_millis(100));
            }
            Err(error) => self.status = format!("Cannot start update installation: {error}"),
        }
    }
}
fn spawn_installer(prepared: &Prepared) -> Result<Child, String> {
    let mut command = powershell();
    command
        .arg("-File")
        .arg(prepared.stage.join("install.ps1"))
        .arg("-TargetExe")
        .arg(&prepared.target)
        .arg("-Candidate")
        .arg(prepared.stage.join("tarkov-tracker.exe"))
        .arg("-ExpectedHash")
        .arg(&prepared.hash)
        .arg("-ParentProcessId")
        .arg(std::process::id().to_string())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    command.spawn().map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn updater_is_idle_until_clicked_and_will_not_restart_with_unsaved_changes() {
        let mut updater = Updater::default();
        assert!(updater.pending.is_none() && updater.ready.is_none() && !updater.started);
        updater.ready = Some(Prepared {
            stage: PathBuf::from("not-used"),
            target: PathBuf::from("not-used"),
            hash: "a".repeat(64),
            tag: "v0.1.3".into(),
        });
        updater.install_if_ready(&egui::Context::default(), true);
        assert!(updater.ready.is_some());
        assert!(!updater.started);
        assert!(updater.status.contains("save error"));
    }
    #[test]
    fn launch_check_is_once_only_and_available_release_requires_confirmation() {
        let mut updater = Updater::default();
        assert!(updater.take_startup_check());
        assert!(!updater.take_startup_check());
        let (sender, receiver) = mpsc::sync_channel(1);
        updater.pending = Some(receiver);
        sender
            .send(Ok(Outcome::Available("v0.1.4".into())))
            .unwrap();
        updater.poll();
        assert_eq!(updater.available.as_deref(), Some("v0.1.4"));
        assert!(
            updater.ready.is_none() && updater.installing.is_none() && updater.pending.is_none()
        );
        updater.postpone();
        assert!(updater.available.is_none());
        assert!(!updater.busy());
        assert!(!updater.take_startup_check());
    }
    #[test]
    #[ignore = "contacts the public GitHub API; run explicitly"]
    fn live_metadata_check_never_prepares_or_installs_an_executable() {
        match run_prepare(true).unwrap() {
            Outcome::Current(_) | Outcome::Available(_) => {}
            Outcome::Ready(_) => panic!("Metadata-only check prepared executable"),
        }
    }
    #[test]
    fn available_release_prompt_waits_for_input_and_later_does_not_download() {
        let ctx = egui::Context::default();
        let mut updater = Updater {
            startup_checked: true,
            available: Some("v0.1.4".into()),
            ..Default::default()
        };
        let draw = |updater: &mut Updater, events: Vec<egui::Event>| {
            ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(760.0, 760.0),
                    )),
                    events,
                    ..Default::default()
                },
                |ctx| updater.tick(ctx),
            )
        };
        draw(&mut updater, vec![]);
        let output = draw(&mut updater, vec![]);
        assert!(
            updater.pending.is_none() && updater.ready.is_none() && updater.available.is_some()
        );
        let point = output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::epaint::Shape::Text(text) if text.galley.text() == "Later" => {
                    Some(text.pos + egui::vec2(4.0, 4.0))
                }
                _ => None,
            })
            .expect("confirmation dialog Later button");
        draw(
            &mut updater,
            vec![
                egui::Event::PointerMoved(point),
                egui::Event::PointerButton {
                    pos: point,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: Default::default(),
                },
            ],
        );
        draw(
            &mut updater,
            vec![egui::Event::PointerButton {
                pos: point,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: Default::default(),
            }],
        );
        assert!(updater.available.is_none());
        assert!(
            updater.pending.is_none() && updater.ready.is_none() && updater.installing.is_none()
        );
    }
}
