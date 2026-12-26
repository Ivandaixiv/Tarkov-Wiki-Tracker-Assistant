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
    Ready(Prepared),
}
#[derive(Default)]
pub struct Updater {
    pending: Option<mpsc::Receiver<Result<Outcome, String>>>,
    ready: Option<Prepared>,
    installing: Option<(Child, PathBuf, Instant)>,
    started: bool,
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
fn run_prepare() -> Result<Outcome, String> {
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
    let output = powershell()
        .arg("-File")
        .arg(stage.join("prepare.ps1"))
        .arg("-CurrentVersion")
        .arg(env!("CARGO_PKG_VERSION"))
        .arg("-StageDir")
        .arg(&stage)
        .stdin(Stdio::null())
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
        "current" => {
            for name in ["prepare.ps1", "install.ps1"] {
                let _ = fs::remove_file(stage.join(name));
            }
            let _ = fs::remove_dir(&stage);
            Ok(Outcome::Current(reply.tag))
        }
        "ready" => {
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
    pub fn button(&mut self, ui: &mut egui::Ui) {
        self.poll();
        if ui.add_enabled(self.pending.is_none()&&self.ready.is_none()&&self.installing.is_none()&&!self.started,egui::Button::new("Update"))
            .on_hover_text("Check the latest stable GitHub release, verify it, install and restart. Your profiles are kept.").clicked() {
            self.status="Checking GitHub / downloading and verifying a newer release…".into();
            let (sender,receiver)=mpsc::sync_channel(1);self.pending=Some(receiver);let ctx=ui.ctx().clone();
            std::thread::spawn(move||{let result=run_prepare();let _=sender.send(result);ctx.request_repaint();});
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
}
