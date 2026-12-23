//! IP Scanner — Windows installer / uninstaller.
//!
//! A single self-contained `Setup.exe`: it embeds the GUI application, copies it into the user's
//! local programs folder, creates Start Menu / desktop shortcuts and registers itself under
//! "Apps & features" (HKCU), so it can be removed like any other Windows app.
//!
//! Command line:
//!   * `--uninstall`        remove the app instead of installing it
//!   * `--silent`           do the work without showing a window
//!   * `--dir <path>`       install into / uninstall from a custom directory
//!   * `--no-shortcuts`     skip Start Menu and desktop shortcuts
//!   * `--no-registry`      skip the "Apps & features" registration
//!   * `--no-launch`        do not start the app after a successful install

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[cfg(not(windows))]
fn main() {
    eprintln!(
        "IP Scanner Setup is only needed on Windows. On Linux, macOS and Android use the portable build."
    );
    std::process::exit(1);
}

#[cfg(windows)]
fn main() -> eframe::Result {
    windows::main()
}

#[cfg(windows)]
mod windows {

use std::path::{Path, PathBuf};
use std::process::Command;

use eframe::egui;
use winreg::enums::*;
use winreg::RegKey;

const APP_NAME: &str = "IP Scanner";
const APP_EXE: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../dist/IP Scanner.exe"
));
const VERSION: &str = env!("CARGO_PKG_VERSION");
const UNINSTALL_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\IPScanner";

const PANEL: egui::Color32 = egui::Color32::from_rgb(22, 27, 38);
const FIELD_BG: egui::Color32 = egui::Color32::from_rgb(11, 14, 22);
const MUTED: egui::Color32 = egui::Color32::from_rgb(148, 163, 184);
const GREEN: egui::Color32 = egui::Color32::from_rgb(52, 211, 153);
const RED: egui::Color32 = egui::Color32::from_rgb(248, 113, 113);
const ACCENT: egui::Color32 = egui::Color32::from_rgb(96, 165, 250);
const ORANGE: egui::Color32 = egui::Color32::from_rgb(251, 146, 60);
const BLUE_BTN: egui::Color32 = egui::Color32::from_rgb(37, 99, 235);

#[cfg(windows)]
use std::os::windows::process::CommandExt;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

// ---------------------------------------------------------------------------------------------
// Options
// ---------------------------------------------------------------------------------------------

struct Options {
    uninstall: bool,
    silent: bool,
    dir: PathBuf,
    shortcuts: bool,
    registry: bool,
    launch: bool,
}

impl Options {
    fn parse() -> Self {
        let args: Vec<String> = std::env::args().skip(1).collect();
        let has = |flag: &str| args.iter().any(|a| a.eq_ignore_ascii_case(flag));
        let value_of = |flag: &str| -> Option<PathBuf> {
            args.iter()
                .position(|a| a.eq_ignore_ascii_case(flag))
                .and_then(|i| args.get(i + 1))
                .map(PathBuf::from)
        };

        let uninstall = has("--uninstall");
        let dir = value_of("--dir").unwrap_or_else(|| {
            if uninstall {
                // When run as the installed Uninstall.exe, remove the folder it lives in.
                std::env::current_exe()
                    .ok()
                    .and_then(|exe| exe.parent().map(Path::to_path_buf))
                    .unwrap_or_else(default_install_dir)
            } else {
                default_install_dir()
            }
        });

        Self {
            uninstall,
            silent: has("--silent"),
            dir,
            shortcuts: !has("--no-shortcuts"),
            registry: !has("--no-registry"),
            launch: !has("--no-launch"),
        }
    }
}

fn default_install_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("USERPROFILE")
                .map(PathBuf::from)
                .map(|p| p.join("AppData").join("Local"))
        })
        .unwrap_or_else(|| PathBuf::from(r"C:\Users\Public"));
    base.join("Programs").join(APP_NAME)
}

fn start_menu_programs() -> Option<PathBuf> {
    std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .map(|p| p.join(r"Microsoft\Windows\Start Menu\Programs"))
}

fn desktop_dir() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .map(|p| p.join("Desktop"))
}

fn app_exe_path(dir: &Path) -> PathBuf {
    dir.join("ip-scanner.exe")
}

fn uninstaller_path(dir: &Path) -> PathBuf {
    dir.join("Uninstall.exe")
}

// ---------------------------------------------------------------------------------------------
// Install / uninstall
// ---------------------------------------------------------------------------------------------

fn install(opts: &Options) -> Result<String, String> {
    let dir = &opts.dir;
    std::fs::create_dir_all(dir)
        .map_err(|e| format!("Cannot create {}: {}", dir.display(), e))?;

    let exe = app_exe_path(dir);
    std::fs::write(&exe, APP_EXE)
        .map_err(|e| format!("Cannot write {}: {}", exe.display(), e))?;

    // A copy of this setup program doubles as the uninstaller.
    let current = std::env::current_exe().map_err(|e| format!("Cannot locate this program: {}", e))?;
    let uninstaller = uninstaller_path(dir);
    let same_file = current
        .canonicalize()
        .ok()
        .zip(uninstaller.canonicalize().ok())
        .map(|(a, b)| a == b)
        .unwrap_or(false);
    if !same_file {
        std::fs::copy(&current, &uninstaller).map_err(|e| {
            format!(
                "Cannot write {}: {} (is IP Scanner still running?)",
                uninstaller.display(),
                e
            )
        })?;
    }

    if opts.shortcuts {
        create_shortcuts(dir)?;
    }
    if opts.registry {
        write_registry(dir)?;
    }

    let mut notes = vec![format!("Installed {} {} to {}", APP_NAME, VERSION, dir.display())];
    if opts.shortcuts {
        notes.push("Shortcuts added to the Start Menu and Desktop.".to_string());
    }

    if opts.launch {
        match Command::new(&exe).spawn() {
            Ok(_) => notes.push("IP Scanner is starting...".to_string()),
            Err(err) => notes.push(format!("Could not start the app: {}", err)),
        }
    }
    Ok(notes.join("\n"))
}

fn uninstall(opts: &Options) -> Result<String, String> {
    let dir = &opts.dir;

    remove_shortcuts(dir);

    if opts.registry {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let _ = hkcu.delete_subkey_all(UNINSTALL_KEY);
    }

    let exe = app_exe_path(dir);
    let _ = std::fs::remove_file(exe);
    let _ = std::fs::remove_file(dir.join("icon.ico"));
    let _ = std::fs::remove_file(dir.join("README.md"));

    // The running Uninstall.exe cannot delete itself, so let cmd.exe clean up after we exit.
    schedule_cleanup(dir);

    Ok(format!("Removed {}.", APP_NAME))
}

fn is_installed(dir: &Path) -> bool {
    if app_exe_path(dir).is_file() {
        return true;
    }
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(UNINSTALL_KEY)
        .is_ok()
}

// ---------------------------------------------------------------------------------------------
// Shortcuts (via the standard WScript.Shell COM object)
// ---------------------------------------------------------------------------------------------

fn ps_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

fn run_powershell(script: &str) -> Result<(), String> {
    let mut cmd = Command::new("powershell.exe");
    cmd.args([
        "-NoProfile",
        "-NonInteractive",
        "-ExecutionPolicy",
        "Bypass",
        "-WindowStyle",
        "Hidden",
        "-Command",
        script,
    ]);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    let status = cmd
        .status()
        .map_err(|e| format!("Cannot run PowerShell: {}", e))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("PowerShell failed ({})", status))
    }
}

fn create_shortcut(link: &Path, target: &Path, workdir: &Path, icon: &Path) -> Result<(), String> {
    if let Some(parent) = link.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Cannot create {}: {}", parent.display(), e))?;
    }
    let script = format!(
        "$ws = New-Object -ComObject WScript.Shell; \
         $s = $ws.CreateShortcut({link}); \
         $s.TargetPath = {target}; \
         $s.WorkingDirectory = {workdir}; \
         $s.IconLocation = {icon}; \
         $s.Description = 'IP Scanner - clean / white IP finder'; \
         $s.Save()",
        link = ps_quote(&link.to_string_lossy()),
        target = ps_quote(&target.to_string_lossy()),
        workdir = ps_quote(&workdir.to_string_lossy()),
        icon = ps_quote(&format!("{},0", icon.display())),
    );
    run_powershell(&script)
}

fn create_shortcuts(dir: &Path) -> Result<(), String> {
    let exe = app_exe_path(dir);
    let uninstaller = uninstaller_path(dir);

    if let Some(programs) = start_menu_programs() {
        let folder = programs.join(APP_NAME);
        create_shortcut(
            &folder.join(format!("{}.lnk", APP_NAME)),
            &exe,
            dir,
            &exe,
        )?;
        create_shortcut(
            &folder.join(format!("Uninstall {}.lnk", APP_NAME)),
            &uninstaller,
            dir,
            &uninstaller,
        )?;
    }

    if let Some(desktop) = desktop_dir() {
        create_shortcut(&desktop.join(format!("{}.lnk", APP_NAME)), &exe, dir, &exe)?;
    }
    Ok(())
}

fn remove_shortcuts(dir: &Path) {
    if let Some(programs) = start_menu_programs() {
        let _ = std::fs::remove_dir_all(programs.join(APP_NAME));
    }
    if let Some(desktop) = desktop_dir() {
        let _ = std::fs::remove_file(desktop.join(format!("{}.lnk", APP_NAME)));
    }
    let _ = dir; // shortcuts are derived from the well-known folders, not the install dir
}

// ---------------------------------------------------------------------------------------------
// "Apps & features" registration
// ---------------------------------------------------------------------------------------------

fn write_registry(dir: &Path) -> Result<(), String> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (key, _) = hkcu
        .create_subkey(UNINSTALL_KEY)
        .map_err(|e| format!("Cannot write the uninstall registry key: {}", e))?;

    let exe = app_exe_path(dir);
    let uninstaller = uninstaller_path(dir);
    let size_kb = (APP_EXE.len() as u64 / 1024).max(1);

    let values: [(&str, String); 9] = [
        ("DisplayName", APP_NAME.to_string()),
        ("DisplayVersion", VERSION.to_string()),
        ("Publisher", APP_NAME.to_string()),
        ("InstallLocation", dir.display().to_string()),
        ("DisplayIcon", format!("{},0", exe.display())),
        (
            "UninstallString",
            format!("\"{}\" --uninstall", uninstaller.display()),
        ),
        (
            "QuietUninstallString",
            format!("\"{}\" --uninstall --silent", uninstaller.display()),
        ),
        ("HelpLink", "https://www.cloudflare.com/ips/".to_string()),
        ("Comments", "Clean / white IP finder".to_string()),
    ];
    for (name, value) in values {
        key.set_value(name, &value)
            .map_err(|e| format!("Cannot write {}: {}", name, e))?;
    }
    key.set_value("NoModify", &1u32).ok();
    key.set_value("NoRepair", &1u32).ok();
    key.set_value("EstimatedSize", &(size_kb as u32)).ok();
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// Self-cleanup after uninstall
// ---------------------------------------------------------------------------------------------

fn schedule_cleanup(dir: &Path) {
    // A tiny hidden PowerShell helper waits for this process to exit, then removes the folder.
    // (`timeout` cannot be used: it fails when the process has no console.)
    let script = format!(
        "for ($i = 0; $i -lt 20; $i++) {{ Start-Sleep -Milliseconds 400; \
         Remove-Item -LiteralPath {path} -Recurse -Force -ErrorAction SilentlyContinue; \
         if (-not (Test-Path -LiteralPath {path})) {{ break }} }}",
        path = ps_quote(&dir.display().to_string())
    );
    let mut cmd = Command::new("powershell.exe");
    cmd.args([
        "-NoProfile",
        "-NonInteractive",
        "-ExecutionPolicy",
        "Bypass",
        "-WindowStyle",
        "Hidden",
        "-Command",
        &script,
    ]);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    let _ = cmd.spawn();
}

// ---------------------------------------------------------------------------------------------
// GUI
// ---------------------------------------------------------------------------------------------

enum Mode {
    Install,
    Uninstall,
}

struct SetupApp {
    opts: Options,
    mode: Mode,
    desktop_shortcut: bool,
    launch_after: bool,
    busy: bool,
    outcome: Option<Result<String, String>>,
    installed: bool,
}

impl SetupApp {
    fn new(opts: Options) -> Self {
        let installed = is_installed(&opts.dir);
        let mode = if opts.uninstall {
            Mode::Uninstall
        } else {
            Mode::Install
        };
        Self {
            desktop_shortcut: opts.shortcuts,
            launch_after: opts.launch,
            opts,
            mode,
            busy: false,
            outcome: None,
            installed,
        }
    }

    fn run(&mut self) {
        if self.busy {
            return;
        }
        self.busy = true;
        self.outcome = None;
        let result = match self.mode {
            Mode::Install => {
                let opts = Options {
                    uninstall: false,
                    silent: false,
                    dir: self.opts.dir.clone(),
                    shortcuts: self.desktop_shortcut,
                    registry: self.opts.registry,
                    launch: self.launch_after,
                };
                install(&opts)
            }
            Mode::Uninstall => uninstall(&self.opts),
        };
        if result.is_ok() {
            self.installed = matches!(self.mode, Mode::Install);
        }
        self.outcome = Some(result);
        self.busy = false;
    }
}

impl eframe::App for SetupApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(match self.mode {
                        Mode::Install => "IP Scanner Setup",
                        Mode::Uninstall => "Uninstall IP Scanner",
                    })
                    .size(26.0)
                    .strong()
                    .color(ACCENT),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new(format!("v{}", VERSION)).small().color(MUTED));
                });
            });
            ui.label(
                egui::RichText::new("Clean / white IP finder for Windows")
                    .size(14.0)
                    .color(MUTED),
            );
            ui.add_space(14.0);

            match self.mode {
                Mode::Install => self.install_ui(ui),
                Mode::Uninstall => self.uninstall_ui(ui),
            }

            ui.add_space(10.0);
            if let Some(outcome) = &self.outcome {
                ui.separator();
                ui.add_space(4.0);
                match outcome {
                    Ok(text) => {
                        for line in text.lines() {
                            ui.label(egui::RichText::new(line).color(GREEN));
                        }
                    }
                    Err(text) => {
                        ui.label(egui::RichText::new(text).color(RED));
                    }
                }
            }

            ui.with_layout(egui::Layout::bottom_up(egui::Align::RIGHT), |ui| {
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if ui
                        .add(egui::Button::new("Close").min_size(egui::vec2(90.0, 30.0)))
                        .clicked()
                    {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
            });
        });
    }
}

impl SetupApp {
    fn install_ui(&mut self, ui: &mut egui::Ui) {
        ui.label(
            egui::RichText::new(if self.installed {
                "IP Scanner is already installed. You can reinstall or update it here."
            } else {
                "This will install IP Scanner on this PC for the current user."
            })
            .color(MUTED),
        );
        ui.add_space(8.0);

        egui::Frame::default()
            .fill(FIELD_BG)
            .inner_margin(egui::Margin::same(10))
            .corner_radius(egui::CornerRadius::same(6))
            .show(ui, |ui| {
                ui.label(egui::RichText::new("Install location").small().color(MUTED));
                ui.label(
                    egui::RichText::new(self.opts.dir.display().to_string())
                        .monospace()
                        .color(egui::Color32::from_rgb(226, 232, 240)),
                );
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new(format!(
                        "No administrator rights needed. About {} KB on disk.",
                        APP_EXE.len() / 1024
                    ))
                    .small()
                    .color(MUTED),
                );
            });

        ui.add_space(10.0);
        ui.checkbox(&mut self.desktop_shortcut, "Create a desktop shortcut");
        ui.checkbox(&mut self.launch_after, "Start IP Scanner after installing");

        ui.add_space(12.0);
        ui.horizontal(|ui| {
            let label = if self.installed { "Reinstall" } else { "Install" };
            let button = egui::Button::new(egui::RichText::new(label).strong().size(15.0))
                .fill(BLUE_BTN)
                .min_size(egui::vec2(140.0, 36.0));
            if ui.add_enabled(!self.busy, button).clicked() {
                self.run();
            }
            if ui
                .add_enabled(
                    !self.busy,
                    egui::Button::new("Uninstall").min_size(egui::vec2(100.0, 36.0)),
                )
                .clicked()
            {
                self.mode = Mode::Uninstall;
                self.outcome = None;
            }
            if self.busy {
                ui.spinner();
            }
        });

        ui.add_space(8.0);
        ui.label(
            egui::RichText::new(
                "Shortcuts appear in the Start Menu and, optionally, on the Desktop. \
                 The app can be removed later from Windows Settings > Apps.",
            )
            .small()
            .color(MUTED),
        );
    }

    fn uninstall_ui(&mut self, ui: &mut egui::Ui) {
        ui.label(
            egui::RichText::new(format!(
                "This will remove IP Scanner from {}.",
                self.opts.dir.display()
            ))
            .color(MUTED),
        );
        ui.add_space(6.0);
        ui.label(
            egui::RichText::new("Your saved result files are not touched.")
                .small()
                .color(MUTED),
        );
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            let button = egui::Button::new(egui::RichText::new("Remove").strong().size(15.0))
                .fill(egui::Color32::from_rgb(185, 28, 28))
                .min_size(egui::vec2(140.0, 36.0));
            if ui.add_enabled(!self.busy, button).clicked() {
                self.run();
            }
            if ui
                .add_enabled(
                    !self.busy,
                    egui::Button::new("Back").min_size(egui::vec2(90.0, 36.0)),
                )
                .clicked()
            {
                self.mode = Mode::Install;
                self.outcome = None;
            }
            if self.busy {
                ui.spinner();
            }
        });
        if let Some(Ok(text)) = &self.outcome {
            ui.add_space(6.0);
            if text.contains("Removed") {
                ui.label(
                    egui::RichText::new("IP Scanner has been removed.")
                        .strong()
                        .color(GREEN),
                );
            }
        }
        ui.add_space(6.0);
        ui.label(
            egui::RichText::new("Tip: close IP Scanner before removing it.")
                .small()
                .color(ORANGE),
        );
    }
}

pub fn main() -> eframe::Result {
    let opts = Options::parse();

    if opts.silent {
        let result = if opts.uninstall {
            uninstall(&opts)
        } else {
            install(&opts)
        };
        match result {
            Ok(text) => {
                println!("{}", text);
                std::process::exit(0);
            }
            Err(text) => {
                eprintln!("{}", text);
                std::process::exit(1);
            }
        }
    }

    let mode_uninstall = opts.uninstall;
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([640.0, 470.0])
            .with_resizable(false)
            .with_app_id("ip-scanner-setup")
            .with_title(if mode_uninstall {
                "Uninstall IP Scanner"
            } else {
                "IP Scanner Setup"
            }),
        centered: true,
        ..Default::default()
    };

    eframe::run_native(
        "IP Scanner Setup",
        options,
        Box::new(|cc| {
            let mut visuals = egui::Visuals::dark();
            visuals.panel_fill = PANEL;
            visuals.window_fill = PANEL;
            visuals.extreme_bg_color = FIELD_BG;
            visuals.selection.bg_fill = BLUE_BTN;
            cc.egui_ctx.set_visuals(visuals);
            let mut style = (*cc.egui_ctx.style()).clone();
            style.spacing.item_spacing = egui::vec2(8.0, 8.0);
            cc.egui_ctx.set_style(style);
            Ok(Box::new(SetupApp::new(opts)))
        }),
    )
}

} // mod windows
