//! IP Scanner — desktop and mobile GUI (egui/eframe).
//!
//! A native window around the same scanning engine as the CLI: configure targets, probe and
//! options, watch progress and working ("clean" / "white") IPs appear live. The same UI module
//! powers the Windows / Linux / macOS desktop builds and the Android APK; on narrow screens it
//! switches to a single-column touch layout.

use std::net::SocketAddr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::egui;
use egui_extras::{Column, TableBuilder};
use futures::stream::{self, StreamExt};
use ip_scanner::config::ConfigProfile;
use ip_scanner::countries;
use ip_scanner::input::{parse_entries_with_ports, parse_ports, select_ips};
use ip_scanner::probe::{probe, Mode, ProbeConfig, Record};
use ip_scanner::targets;

const APP_TITLE: &str = "IP Scanner";
const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

// ---------------------------------------------------------------------------------------------
// Palette
// ---------------------------------------------------------------------------------------------

const BG: egui::Color32 = egui::Color32::from_rgb(10, 14, 23);
const HEADER: egui::Color32 = egui::Color32::from_rgb(13, 18, 30);
const SIDEBAR: egui::Color32 = egui::Color32::from_rgb(12, 17, 28);
const CARD: egui::Color32 = egui::Color32::from_rgb(20, 27, 41);
const FIELD: egui::Color32 = egui::Color32::from_rgb(14, 19, 31);
const BORDER: egui::Color32 = egui::Color32::from_rgb(38, 48, 68);
const TEXT: egui::Color32 = egui::Color32::from_rgb(226, 232, 240);
const MUTED: egui::Color32 = egui::Color32::from_rgb(137, 150, 173);
const GREEN: egui::Color32 = egui::Color32::from_rgb(52, 211, 153);
const RED: egui::Color32 = egui::Color32::from_rgb(248, 113, 113);
const ACCENT: egui::Color32 = egui::Color32::from_rgb(96, 165, 250);
const BLUE: egui::Color32 = egui::Color32::from_rgb(37, 99, 235);
const BLUE_HOVER: egui::Color32 = egui::Color32::from_rgb(59, 130, 246);
const ORANGE: egui::Color32 = egui::Color32::from_rgb(251, 146, 60);
const PURPLE: egui::Color32 = egui::Color32::from_rgb(167, 139, 250);
const WHITE: egui::Color32 = egui::Color32::WHITE;

/// Summary of a custom IP list for live UI feedback.
struct CustomSummary {
    entries: usize,
    total_ips: u128,
    inline_ports: Vec<u16>,
}

fn summarize_custom_input(text: &str) -> Result<CustomSummary, String> {
    let (ranges, inline_ports) = parse_entries_with_ports(text).map_err(|err| format!("{:#}", err))?;
    Ok(CustomSummary {
        entries: ranges.len(),
        total_ips: ranges.iter().map(|range| range.count()).sum(),
        inline_ports,
    })
}

pub fn desktop_options() -> eframe::NativeOptions {
    eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 840.0])
            .with_min_inner_size([1020.0, 680.0])
            .with_app_id("ip-scanner")
            .with_icon(Arc::new(build_icon())),
        centered: true,
        ..Default::default()
    }
}

#[cfg(target_os = "android")]
pub fn android_options(app: winit::platform::android::activity::AndroidApp) -> eframe::NativeOptions {
    eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_app_id("ip-scanner"),
        android_app: Some(app),
        ..Default::default()
    }
}

/// Start the GUI with the given eframe options.
pub fn run_app(options: eframe::NativeOptions) -> eframe::Result {
    eframe::run_native(
        APP_TITLE,
        options,
        Box::new(|cc| {
            install_fonts(&cc.egui_ctx);
            install_style(&cc.egui_ctx);
            Ok(Box::new(ScannerApp::new()))
        }),
    )
}

// ---------------------------------------------------------------------------------------------
// Theme
// ---------------------------------------------------------------------------------------------

/// Candidate system fonts per platform, in order of preference.
#[cfg(target_os = "windows")]
const REGULAR_FONTS: &[&str] = &[r"C:\Windows\Fonts\segoeui.ttf"];
#[cfg(target_os = "windows")]
const SEMIBOLD_FONTS: &[&str] = &[r"C:\Windows\Fonts\seguisb.ttf"];
#[cfg(target_os = "windows")]
const MONO_FONTS: &[&str] = &[r"C:\Windows\Fonts\consola.ttf"];

#[cfg(target_os = "macos")]
const REGULAR_FONTS: &[&str] = &[
    "/System/Library/Fonts/Supplemental/Arial.ttf",
    "/System/Library/Fonts/Supplemental/Verdana.ttf",
    "/Library/Fonts/Arial.ttf",
];
#[cfg(target_os = "macos")]
const SEMIBOLD_FONTS: &[&str] = &[
    "/System/Library/Fonts/Supplemental/Arial Bold.ttf",
    "/System/Library/Fonts/Supplemental/Verdana Bold.ttf",
];
#[cfg(target_os = "macos")]
const MONO_FONTS: &[&str] = &[
    "/System/Library/Fonts/Supplemental/Courier New.ttf",
    "/System/Library/Fonts/Supplemental/Andale Mono.ttf",
];

#[cfg(target_os = "android")]
const REGULAR_FONTS: &[&str] = &[
    "/system/fonts/Roboto-Regular.ttf",
    "/system/fonts/RobotoStatic-Regular.ttf",
    "/system/fonts/DroidSans.ttf",
];
#[cfg(target_os = "android")]
const SEMIBOLD_FONTS: &[&str] = &[
    "/system/fonts/Roboto-Medium.ttf",
    "/system/fonts/Roboto-Bold.ttf",
    "/system/fonts/RobotoStatic-Medium.ttf",
];
#[cfg(target_os = "android")]
const MONO_FONTS: &[&str] = &[
    "/system/fonts/RobotoMono-Regular.ttf",
    "/system/fonts/DroidSansMono.ttf",
    "/system/fonts/Roboto-Regular.ttf",
];

#[cfg(all(
    unix,
    not(target_os = "macos"),
    not(target_os = "android"),
    not(target_os = "ios")
))]
const REGULAR_FONTS: &[&str] = &[
    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
    "/usr/share/fonts/truetype/liberation2/LiberationSans-Regular.ttf",
    "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
    "/usr/share/fonts/TTF/DejaVuSans.ttf",
    "/usr/share/fonts/dejavu/DejaVuSans.ttf",
];
#[cfg(all(
    unix,
    not(target_os = "macos"),
    not(target_os = "android"),
    not(target_os = "ios")
))]
const SEMIBOLD_FONTS: &[&str] = &[
    "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
    "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf",
    "/usr/share/fonts/truetype/liberation2/LiberationSans-Bold.ttf",
    "/usr/share/fonts/truetype/noto/NotoSans-Bold.ttf",
];
#[cfg(all(
    unix,
    not(target_os = "macos"),
    not(target_os = "android"),
    not(target_os = "ios")
))]
const MONO_FONTS: &[&str] = &[
    "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
    "/usr/share/fonts/truetype/liberation/LiberationMono-Regular.ttf",
    "/usr/share/fonts/truetype/liberation2/LiberationMono-Regular.ttf",
    "/usr/share/fonts/truetype/noto/NotoSansMono-Regular.ttf",
];

fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let mut have_regular = false;
    let mut have_semibold = false;
    let mut have_mono = false;

    if let Some(bytes) = first_font(REGULAR_FONTS) {
        fonts.font_data.insert(
            "AppRegular".to_owned(),
            Arc::new(egui::FontData::from_owned(bytes)),
        );
        have_regular = true;
    }
    if let Some(bytes) = first_font(SEMIBOLD_FONTS) {
        fonts.font_data.insert(
            "AppSemibold".to_owned(),
            Arc::new(egui::FontData::from_owned(bytes)),
        );
        have_semibold = true;
    }
    if let Some(bytes) = first_font(MONO_FONTS) {
        fonts.font_data.insert(
            "AppMono".to_owned(),
            Arc::new(egui::FontData::from_owned(bytes)),
        );
        have_mono = true;
    }

    if let Some(list) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
        if have_mono {
            list.insert(0, "AppMono".to_owned());
        }
    }
    if let Some(list) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
        if have_regular {
            list.insert(0, "AppRegular".to_owned());
        }
    }

    // A dedicated family for headings, so titles use the semibold face when available.
    let proportional = fonts
        .families
        .get(&egui::FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let mut semibold = proportional;
    if have_semibold {
        semibold.insert(0, "AppSemibold".to_owned());
    }
    fonts.families.insert(
        egui::FontFamily::Name("Semibold".into()),
        semibold,
    );

    ctx.set_fonts(fonts);
}

fn first_font(candidates: &[&str]) -> Option<Vec<u8>> {
    candidates
        .iter()
        .find_map(|path| std::fs::read(path).ok())
}

fn install_style(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = BG;
    visuals.window_fill = CARD;
    visuals.extreme_bg_color = FIELD;
    visuals.faint_bg_color = egui::Color32::from_rgba_unmultiplied(255, 255, 255, 5);
    visuals.code_bg_color = FIELD;
    visuals.hyperlink_color = ACCENT;
    visuals.selection.bg_fill = egui::Color32::from_rgba_unmultiplied(96, 165, 250, 80);
    visuals.selection.stroke = egui::Stroke::new(1.0_f32, ACCENT);

    visuals.widgets.noninteractive.bg_fill = CARD;
    visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0_f32, TEXT);
    visuals.widgets.noninteractive.corner_radius = egui::CornerRadius::same(8);

    visuals.widgets.inactive.bg_fill = FIELD;
    visuals.widgets.inactive.weak_bg_fill = FIELD;
    visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0_f32, TEXT);
    visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(8);

    visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(33, 43, 62);
    visuals.widgets.hovered.weak_bg_fill = egui::Color32::from_rgb(33, 43, 62);
    visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.0_f32, WHITE);
    visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(8);

    visuals.widgets.active.bg_fill = egui::Color32::from_rgb(45, 59, 84);
    visuals.widgets.active.weak_bg_fill = egui::Color32::from_rgb(45, 59, 84);
    visuals.widgets.active.fg_stroke = egui::Stroke::new(1.0_f32, WHITE);
    visuals.widgets.active.corner_radius = egui::CornerRadius::same(8);

    visuals.widgets.open.corner_radius = egui::CornerRadius::same(8);
    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(9.0, 8.0);
    style.spacing.button_padding = egui::vec2(12.0, 6.0);
    style.spacing.menu_margin = egui::Margin::same(8);
    style.visuals.window_shadow = egui::epaint::Shadow::NONE;
    style.visuals.popup_shadow = egui::epaint::Shadow::NONE;
    ctx.set_style(style);
}

// ---------------------------------------------------------------------------------------------
// Small drawing / text helpers
// ---------------------------------------------------------------------------------------------

fn semibold() -> egui::FontFamily {
    egui::FontFamily::Name("Semibold".into())
}

fn rich(
    text: impl Into<String>,
    size: f32,
    family: egui::FontFamily,
    color: egui::Color32,
) -> egui::RichText {
    egui::RichText::new(text)
        .size(size)
        .family(family)
        .color(color)
}

fn tint(color: egui::Color32, alpha: u8) -> egui::Color32 {
    egui::Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha)
}

/// A small rounded label ("chip" / "pill").
fn chip(ui: &mut egui::Ui, text: &str, fg: egui::Color32, bg: egui::Color32) {
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), egui::FontId::proportional(11.0), fg);
    let size = galley.size() + egui::vec2(16.0, 6.0);
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    ui.painter()
        .rect_filled(rect, egui::CornerRadius::same(9), bg);
    let pos = rect.center() - galley.size() * 0.5;
    ui.painter().galley(pos, galley, fg);
}

/// A card: rounded, bordered panel that fills the available width.
fn card<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::Frame::default()
        .fill(CARD)
        .stroke(egui::Stroke::new(1.0_f32, BORDER))
        .corner_radius(egui::CornerRadius::same(12))
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

fn section(ui: &mut egui::Ui, title: &str, subtitle: &str) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(egui::vec2(3.0, 14.0), egui::Sense::hover());
        ui.painter()
            .rect_filled(rect, egui::CornerRadius::same(2), ACCENT);
        ui.add_space(2.0);
        ui.label(rich(title, 12.5, semibold(), TEXT));
        ui.add_space(2.0);
        ui.label(rich(subtitle, 10.5, egui::FontFamily::Proportional, MUTED));
    });
    ui.add_space(9.0);
}

fn pill(selected: bool, text: &str) -> egui::Button<'static> {
    let mut button = egui::Button::new(
        egui::RichText::new(text.to_owned())
            .size(12.0)
            .color(if selected { WHITE } else { MUTED }),
    );
    if selected {
        button = button.fill(ACCENT);
    }
    button
}

fn action_button_sized(
    ui: &mut egui::Ui,
    label: &str,
    size: egui::Vec2,
    fill: egui::Color32,
    hover: egui::Color32,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    let color = if response.hovered() { hover } else { fill };
    let painter = ui.painter();
    painter.rect_filled(rect, egui::CornerRadius::same(8), color);
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        egui::FontId::proportional(14.0),
        WHITE,
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn paint_logo(painter: &egui::Painter, rect: egui::Rect) {
    painter.rect_filled(rect, egui::CornerRadius::same(10), BLUE);
    let c = rect.center() - egui::vec2(1.5, 1.5);
    let radius = rect.width() * 0.26;
    painter.circle_stroke(c, radius, egui::Stroke::new(1.8_f32, WHITE));
    painter.line_segment(
        [c - egui::vec2(radius, 0.0), c + egui::vec2(radius, 0.0)],
        egui::Stroke::new(1.3_f32, WHITE),
    );
    let meridian: Vec<egui::Pos2> = (0..=28)
        .map(|i| {
            let t = i as f32 / 28.0 * std::f32::consts::TAU;
            c + egui::vec2(radius * 0.42 * t.sin(), -radius * t.cos())
        })
        .collect();
    painter.add(egui::Shape::line(meridian, egui::Stroke::new(1.3_f32, WHITE)));

    let badge = rect.right_bottom() - egui::vec2(8.5, 8.5);
    painter.circle_filled(badge, 6.5, GREEN);
    let check = vec![
        badge + egui::vec2(-3.0, 0.0),
        badge + egui::vec2(-0.9, 2.2),
        badge + egui::vec2(3.1, -2.4),
    ];
    painter.add(egui::Shape::line(check, egui::Stroke::new(1.7_f32, WHITE)));
}

fn paint_radar(painter: &egui::Painter, rect: egui::Rect, active: bool, time: f64) {
    let center = rect.center();
    let radius = rect.width() * 0.5 - 2.0;
    for ring in 1..=3 {
        painter.circle_stroke(
            center,
            radius * ring as f32 / 3.0,
            egui::Stroke::new(1.0_f32, tint(ACCENT, 34)),
        );
    }
    painter.circle_stroke(center, radius, egui::Stroke::new(1.5_f32, tint(ACCENT, 80)));

    let angle = if active {
        (time * 1.6) as f32
    } else {
        -0.7
    };
    let direction = egui::vec2(angle.cos(), angle.sin());
    painter.line_segment(
        [center, center + direction * radius],
        egui::Stroke::new(2.0_f32, tint(ACCENT, if active { 190 } else { 90 })),
    );

    for (offset, color) in [
        (egui::vec2(radius * 0.42, -radius * 0.28), GREEN),
        (egui::vec2(-radius * 0.5, radius * 0.36), tint(ACCENT, 220)),
        (egui::vec2(radius * 0.12, radius * 0.55), ORANGE),
    ] {
        painter.circle_filled(center + offset, 3.0, color);
        painter.circle_stroke(center + offset, 6.0, egui::Stroke::new(1.0_f32, tint(color, 70)));
    }
}

fn latency_color(ms: f64) -> egui::Color32 {
    if ms < 300.0 {
        GREEN
    } else if ms < 800.0 {
        TEXT
    } else {
        ORANGE
    }
}

// ---------------------------------------------------------------------------------------------
// App state
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
enum Preset {
    Cloudflare,
    Google,
    Custom,
}

impl Preset {
    const ALL: [Preset; 3] = [Preset::Cloudflare, Preset::Google, Preset::Custom];

    fn label(self) -> &'static str {
        match self {
            Preset::Cloudflare => "Cloudflare (clean IPs)",
            Preset::Google => "Google",
            Preset::Custom => "Custom domain",
        }
    }

    fn short_label(self) -> &'static str {
        match self {
            Preset::Cloudflare => "Cloudflare",
            Preset::Google => "Google",
            Preset::Custom => "Custom",
        }
    }

    /// (sni, path, expected text, require expected text)
    fn defaults(self) -> (&'static str, &'static str, &'static str, bool) {
        match self {
            Preset::Cloudflare => ("www.cloudflare.com", "/cdn-cgi/trace", "colo=", true),
            Preset::Google => ("www.google.com", "/generate_204", "", false),
            Preset::Custom => ("", "/", "", false),
        }
    }
}

/// Where the IPs to scan come from.
#[derive(Clone, Copy, PartialEq, Eq)]
enum TargetSource {
    Cloudflare,
    Google,
    Country,
    Custom,
}

impl TargetSource {
    const ALL: [TargetSource; 4] = [
        TargetSource::Cloudflare,
        TargetSource::Google,
        TargetSource::Country,
        TargetSource::Custom,
    ];

    fn short_label(self) -> &'static str {
        match self {
            TargetSource::Cloudflare => "Cloudflare",
            TargetSource::Google => "Google",
            TargetSource::Country => "Country",
            TargetSource::Custom => "Custom list",
        }
    }

    fn hint(self) -> &'static str {
        match self {
            TargetSource::Cloudflare => "Scan Cloudflare's official IPv4 ranges",
            TargetSource::Google => "Scan the built-in Google frontend IPv4 ranges",
            TargetSource::Country => "Scan the bundled IP ranges of a country (offline)",
            TargetSource::Custom => "Type, paste or load your own IPs / CIDRs (ip:port allowed)",
        }
    }
}

fn country_matches(country: &countries::Country, filter: &str) -> bool {
    if filter.is_empty() {
        return true;
    }
    country.name.to_lowercase().contains(filter) || country.code.to_lowercase().contains(filter)
}

/// Snapshot of the UI settings handed over to the scan worker thread.
struct ScanRequest {
    source: TargetSource,
    inputs: String,
    country_code: Option<String>,
    include_ipv6: bool,
    sni: String,
    host: String,
    path: String,
    expect: String,
    require_expect: bool,
    mode: Mode,
    websocket: bool,
    ports: String,
    concurrency: usize,
    timeout_ms: u64,
    limit: Option<usize>,
    random: bool,
}

enum ScanMsg {
    Started {
        detail: String,
        total_targets: u64,
    },
    Record(Record),
    Finished {
        elapsed_s: f64,
        cancelled: bool,
        total_targets: u64,
    },
    Failed(String),
}

enum Notice {
    Info(String),
    Error(String),
}

struct ScannerApp {
    // --- settings ---
    target_source: TargetSource,
    inputs: String,
    country_index: Option<usize>,
    country_search: String,
    include_ipv6: bool,
    preset: Preset,
    sni: String,
    host: String,
    path: String,
    expect: String,
    require_expect: bool,
    mode: Mode,
    websocket: bool,
    config_input: String,
    config_summary: Option<String>,
    ports: String,
    concurrency: usize,
    timeout_ms: u64,
    limit_enabled: bool,
    limit: usize,
    random: bool,

    // --- scan runtime ---
    scanning: bool,
    stopping: bool,
    cancel: Arc<AtomicBool>,
    rx: Option<Receiver<ScanMsg>>,
    started: Option<Instant>,

    // --- stats / results ---
    detail: String,
    total_targets: u64,
    done: u64,
    ok_results: Vec<Record>,
    fails: [u64; 5], // tcp, tls, http, status, expect
    other_fails: u64,
    elapsed_s: f64,
    cancelled: bool,
    finished_once: bool,

    // --- user feedback ---
    message: Option<Notice>,
}

impl ScannerApp {
    fn new() -> Self {
        let (sni, path, expect, require_expect) = Preset::Cloudflare.defaults();
        Self {
            target_source: TargetSource::Cloudflare,
            inputs: String::new(),
            country_index: None,
            country_search: String::new(),
            include_ipv6: false,
            preset: Preset::Cloudflare,
            sni: sni.to_string(),
            host: String::new(),
            path: path.to_string(),
            expect: expect.to_string(),
            require_expect,
            mode: Mode::Http,
            websocket: false,
            config_input: String::new(),
            config_summary: None,
            ports: "443".to_string(),
            concurrency: 64,
            timeout_ms: 3000,
            limit_enabled: true,
            limit: 1000,
            random: true,
            scanning: false,
            stopping: false,
            cancel: Arc::new(AtomicBool::new(false)),
            rx: None,
            started: None,
            detail: String::new(),
            total_targets: 0,
            done: 0,
            ok_results: Vec::new(),
            fails: [0; 5],
            other_fails: 0,
            elapsed_s: 0.0,
            cancelled: false,
            finished_once: false,
            message: None,
        }
    }

    fn apply_preset(&mut self, preset: Preset) {
        self.preset = preset;
        match preset {
            Preset::Google => {
                // Google's frontend IPs answer the Google probe; Cloudflare ranges do not.
                if self.target_source == TargetSource::Cloudflare {
                    self.target_source = TargetSource::Google;
                }
            }
            Preset::Cloudflare => {
                if self.target_source == TargetSource::Google {
                    self.target_source = TargetSource::Cloudflare;
                }
            }
            Preset::Custom => {}
        }
        let (sni, path, expect, require_expect) = preset.defaults();
        self.sni = sni.to_string();
        self.host.clear();
        self.path = path.to_string();
        self.expect = expect.to_string();
        self.require_expect = require_expect;
        self.mode = Mode::Http;
        self.websocket = false;
        self.config_summary = None;
        self.message = None;
    }

    fn apply_config_text(&mut self, text: &str) {
        match ConfigProfile::parse(text) {
            Ok(profile) => match profile.to_probe() {
                Ok(probe) => {
                    let summary = profile.summary(&probe);
                    self.preset = Preset::Custom;
                    if self.target_source == TargetSource::Google {
                        // Configs are normally fronted by Cloudflare; switch away from Google IPs.
                        self.target_source = TargetSource::Cloudflare;
                    }
                    self.sni = probe.sni.clone();
                    self.host = if probe.host == probe.sni {
                        String::new()
                    } else {
                        probe.host.clone()
                    };
                    self.path = probe.path.clone();
                    self.expect.clear();
                    self.require_expect = false;
                    self.mode = probe.mode;
                    self.websocket = probe.websocket;
                    self.ports = probe.port.to_string();
                    self.config_summary = Some(summary.clone());
                    self.message = Some(Notice::Info(format!(
                        "Config applied: port {} · SNI {} · path {} · {}",
                        probe.port,
                        probe.sni,
                        probe.path,
                        probe.mode.as_str().to_uppercase()
                    )));
                }
                Err(err) => {
                    self.config_summary = None;
                    self.message = Some(Notice::Error(format!(
                        "Config needs attention: {:#}",
                        err
                    )));
                }
            },
            Err(err) => {
                self.config_summary = None;
                self.message = Some(Notice::Error(format!(
                    "Cannot parse config: {:#}",
                    err
                )));
            }
        }
    }

    fn reset_results(&mut self) {
        if self.scanning {
            return;
        }
        self.detail.clear();
        self.total_targets = 0;
        self.done = 0;
        self.ok_results.clear();
        self.fails = [0; 5];
        self.other_fails = 0;
        self.elapsed_s = 0.0;
        self.cancelled = false;
        self.finished_once = false;
        self.started = None;
        self.message = None;
    }

    fn source_summary(&self) -> String {
        match self.target_source {
            TargetSource::Cloudflare => "Cloudflare ranges".to_string(),
            TargetSource::Google => "Google ranges".to_string(),
            TargetSource::Country => match self
                .country_index
                .and_then(|index| countries::all().get(index))
            {
                Some(country) => {
                    if self.include_ipv6 {
                        format!("{} IPv4 + IPv6 ranges", country.label())
                    } else {
                        format!("{} IPv4 ranges", country.label())
                    }
                }
                None => "Pick a country".to_string(),
            },
            TargetSource::Custom => "Custom list".to_string(),
        }
    }

    fn start_scan(&mut self, ctx: &egui::Context) {
        if self.scanning {
            return;
        }
        if self.target_source == TargetSource::Country && self.country_index.is_none() {
            self.message = Some(Notice::Error(
                "Pick a country first (or switch the IP source in TARGETS).".to_string(),
            ));
            return;
        }
        let country_code = if self.target_source == TargetSource::Country {
            self.country_index
                .and_then(|index| countries::all().get(index))
                .map(|country| country.code.to_string())
        } else {
            None
        };
        let req = ScanRequest {
            source: self.target_source,
            inputs: self.inputs.clone(),
            country_code,
            include_ipv6: self.include_ipv6,
            sni: self.sni.clone(),
            host: self.host.clone(),
            path: self.path.clone(),
            expect: self.expect.clone(),
            require_expect: self.require_expect,
            mode: self.mode,
            websocket: self.websocket,
            ports: self.ports.clone(),
            concurrency: self.concurrency,
            timeout_ms: self.timeout_ms,
            limit: if self.limit_enabled { Some(self.limit) } else { None },
            random: self.random,
        };

        let (tx, rx) = mpsc::channel::<ScanMsg>();
        self.rx = Some(rx);
        self.scanning = true;
        self.stopping = false;
        self.cancel = Arc::new(AtomicBool::new(false));
        self.started = None;
        self.total_targets = 0;
        self.done = 0;
        self.ok_results.clear();
        self.fails = [0; 5];
        self.other_fails = 0;
        self.elapsed_s = 0.0;
        self.cancelled = false;
        self.finished_once = false;
        self.detail.clear();
        self.message = None;

        let cancel = Arc::clone(&self.cancel);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let runtime = tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build();
            match runtime {
                Ok(rt) => rt.block_on(scan_worker(req, tx.clone(), cancel, ctx.clone())),
                Err(err) => {
                    let _ = tx.send(ScanMsg::Failed(format!(
                        "Cannot start the async runtime: {}",
                        err
                    )));
                    ctx.request_repaint();
                }
            }
        });
    }

    fn poll_messages(&mut self, ctx: &egui::Context) {
        let Some(rx) = self.rx.take() else {
            return;
        };
        let mut finished = false;
        loop {
            match rx.try_recv() {
                Ok(ScanMsg::Started {
                    detail,
                    total_targets,
                }) => {
                    self.detail = detail;
                    self.total_targets = total_targets;
                    self.started = Some(Instant::now());
                }
                Ok(ScanMsg::Record(rec)) => {
                    self.done += 1;
                    if rec.ok {
                        self.ok_results.push(rec);
                    } else {
                        match rec.fail_stage() {
                            "tcp" => self.fails[0] += 1,
                            "tls" => self.fails[1] += 1,
                            "http" => self.fails[2] += 1,
                            "status" => self.fails[3] += 1,
                            "expect" => self.fails[4] += 1,
                            _ => self.other_fails += 1,
                        }
                    }
                }
                Ok(ScanMsg::Finished {
                    elapsed_s,
                    cancelled,
                    total_targets,
                }) => {
                    self.elapsed_s = elapsed_s;
                    self.cancelled = cancelled;
                    if total_targets > 0 {
                        self.total_targets = total_targets;
                    }
                    finished = true;
                    break;
                }
                Ok(ScanMsg::Failed(err)) => {
                    self.message = Some(Notice::Error(err));
                    finished = true;
                    break;
                }
                Err(mpsc::TryRecvError::Empty) => break,
                Err(mpsc::TryRecvError::Disconnected) => {
                    finished = true;
                    break;
                }
            }
        }

        if finished {
            self.scanning = false;
            self.stopping = false;
            self.finished_once = true;
            self.rx = None;
            self.ok_results.sort_by(|a, b| {
                a.latency_ms
                    .unwrap_or(f64::MAX)
                    .partial_cmp(&b.latency_ms.unwrap_or(f64::MAX))
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
        } else {
            self.rx = Some(rx);
        }
        if self.scanning {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
    }

    // -----------------------------------------------------------------------------------------
    // Header
    // -----------------------------------------------------------------------------------------

    fn header_ui(&mut self, ui: &mut egui::Ui, compact: bool) {
        let scan_button = |ui: &mut egui::Ui, scanning: bool, stopping: bool, width: f32| -> bool {
            if scanning {
                let stop = action_button_sized(
                    ui,
                    if stopping { "Stopping..." } else { "Stop scan" },
                    egui::vec2(width, 34.0),
                    egui::Color32::from_rgb(190, 30, 45),
                    egui::Color32::from_rgb(220, 38, 38),
                );
                stop.clicked() && !stopping
            } else {
                action_button_sized(ui, "Start scan", egui::vec2(width, 34.0), BLUE, BLUE_HOVER).clicked()
            }
        };

        let status = if self.scanning {
            (
                if self.stopping { "Stopping" } else { "Scanning" },
                ORANGE,
            )
        } else if self.finished_once {
            (
                if self.cancelled { "Cancelled" } else { "Done" },
                if self.cancelled { ORANGE } else { GREEN },
            )
        } else {
            ("Ready", MUTED)
        };

        if compact {
            ui.horizontal(|ui| {
                let (rect, _) =
                    ui.allocate_exact_size(egui::vec2(34.0, 34.0), egui::Sense::hover());
                paint_logo(ui.painter(), rect);
                ui.add_space(8.0);
                ui.vertical(|ui| {
                    ui.label(rich("IP Scanner", 19.0, semibold(), TEXT));
                    ui.label(rich(
                        "Clean / white IP finder",
                        10.5,
                        egui::FontFamily::Proportional,
                        MUTED,
                    ));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    chip(ui, &format!("v{}", APP_VERSION), MUTED, FIELD);
                    ui.add_space(4.0);
                    chip(ui, status.0, status.1, tint(status.1, 30));
                });
            });
            ui.add_space(8.0);
            let width = ui.available_width();
            if scan_button(ui, self.scanning, self.stopping, width) {
                if self.scanning {
                    self.cancel.store(true, Ordering::Relaxed);
                    self.stopping = true;
                } else {
                    self.start_scan(ui.ctx());
                }
            }
            return;
        }

        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(egui::vec2(38.0, 38.0), egui::Sense::hover());
            paint_logo(ui.painter(), rect);
            ui.add_space(10.0);
            ui.vertical(|ui| {
                ui.add_space(1.0);
                ui.label(rich("IP Scanner", 22.0, semibold(), TEXT));
                ui.label(rich(
                    "Clean / white IP finder",
                    11.5,
                    egui::FontFamily::Proportional,
                    MUTED,
                ));
            });

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if scan_button(ui, self.scanning, self.stopping, 118.0) {
                    if self.scanning {
                        self.cancel.store(true, Ordering::Relaxed);
                        self.stopping = true;
                    } else {
                        self.start_scan(ui.ctx());
                    }
                }

                ui.add_space(8.0);
                chip(ui, status.0, status.1, tint(status.1, 30));
                ui.add_space(4.0);
                chip(ui, &format!("v{}", APP_VERSION), MUTED, FIELD);
                if self.scanning {
                    ui.add_space(4.0);
                    ui.spinner();
                }
            });
        });
    }

    // -----------------------------------------------------------------------------------------
    // Settings (left)
    // -----------------------------------------------------------------------------------------

    fn settings_ui(&mut self, ui: &mut egui::Ui) {
        ui.add_space(2.0);

        card(ui, |ui| {
            section(ui, "TARGETS", "IP source and ranges");

            ui.columns(4, |columns| {
                for (index, source) in TargetSource::ALL.iter().enumerate() {
                    let selected = self.target_source == *source;
                    let response = columns[index].add_sized(
                        [columns[index].available_width(), 30.0],
                        pill(selected, source.short_label()),
                    );
                    if response.clicked() && !selected {
                        match source {
                            TargetSource::Google => {
                                self.apply_preset(Preset::Google);
                                self.target_source = TargetSource::Google;
                            }
                            TargetSource::Cloudflare if self.preset == Preset::Google => {
                                self.apply_preset(Preset::Cloudflare);
                                self.target_source = TargetSource::Cloudflare;
                            }
                            _ => {
                                self.target_source = *source;
                                self.message = None;
                            }
                        }
                    }
                    response.on_hover_text(source.hint());
                }
            });

            ui.add_space(8.0);

            match self.target_source {
                TargetSource::Cloudflare => {
                    let cf = targets::cloudflare_v4_ranges();
                    ui.label(rich(
                        format!(
                            "Cloudflare's official IPv4 ranges — {} CIDRs, {} addresses.",
                            cf.len(),
                            commas(targets::total_ips(cf))
                        ),
                        11.5,
                        egui::FontFamily::Proportional,
                        TEXT,
                    ));
                    ui.add_space(4.0);
                    ui.label(rich(
                        "Matches the Cloudflare probe (www.cloudflare.com/cdn-cgi/trace). Random 1000 IPs on port 443 by default.",
                        10.5,
                        egui::FontFamily::Proportional,
                        tint(MUTED, 190),
                    ));
                }
                TargetSource::Google => {
                    let google = targets::google_v4_ranges();
                    ui.label(rich(
                        format!(
                            "Google frontend IPv4 ranges — {} CIDRs, {} addresses.",
                            google.len(),
                            commas(targets::total_ips(google))
                        ),
                        11.5,
                        egui::FontFamily::Proportional,
                        TEXT,
                    ));
                    ui.add_space(4.0);
                    ui.label(rich(
                        "Verified against www.google.com/generate_204. The Google probe is selected automatically; these frontends rotate over time, so add ranges in Custom list if needed.",
                        10.5,
                        egui::FontFamily::Proportional,
                        tint(MUTED, 190),
                    ));
                }
                TargetSource::Country => {
                    let search_response = ui
                        .add(
                            egui::TextEdit::singleline(&mut self.country_search)
                                .desired_width(f32::INFINITY)
                                .hint_text("Search country or code (e.g. Iran, IR, DE)"),
                        )
                        .on_hover_text("Filter the country list by name or ISO code");
                    ui.add_space(6.0);

                    let selected_country = self
                        .country_index
                        .and_then(|index| countries::all().get(index));
                    let selected_text = selected_country
                        .map(|country| country.label())
                        .unwrap_or_else(|| "Select a country...".to_string());
                    let filter = self.country_search.trim().to_lowercase();
                    let mut select_index: Option<usize> = None;

                    egui::ComboBox::from_id_salt("country_select")
                        .selected_text(selected_text)
                        .width(ui.available_width())
                        .show_ui(ui, |ui| {
                            ui.set_min_width(260.0);
                            let mut shown = 0usize;
                            egui::ScrollArea::vertical()
                                .max_height(260.0)
                                .show(ui, |ui| {
                                    for (index, country) in countries::all().iter().enumerate() {
                                        if !country_matches(country, &filter) {
                                            continue;
                                        }
                                        shown += 1;
                                        let selected = self.country_index == Some(index);
                                        if ui
                                            .selectable_label(selected, country.label())
                                            .clicked()
                                        {
                                            select_index = Some(index);
                                            ui.memory_mut(|mem| mem.close_popup());
                                        }
                                    }
                                });
                            if shown == 0 {
                                ui.label(rich(
                                    "No matching country",
                                    11.5,
                                    egui::FontFamily::Proportional,
                                    MUTED,
                                ));
                            }
                        });

                    if search_response.lost_focus()
                        && ui.input(|input| input.key_pressed(egui::Key::Enter))
                    {
                        let matches: Vec<usize> = countries::all()
                            .iter()
                            .enumerate()
                            .filter(|(_, country)| country_matches(country, &filter))
                            .map(|(index, _)| index)
                            .collect();
                        if matches.len() == 1 {
                            select_index = Some(matches[0]);
                        }
                    }
                    if let Some(index) = select_index {
                        self.country_index = Some(index);
                        self.country_search.clear();
                        self.message = None;
                    }

                    ui.add_space(7.0);
                    if let Some(country) = self
                        .country_index
                        .and_then(|index| countries::all().get(index))
                    {
                        ui.add(
                            egui::Label::new(rich(
                                format!(
                                    "{} IPv4 + {} IPv6 prefixes · snapshot {}",
                                    commas(country.v4_prefixes as u128),
                                    commas(country.v6_prefixes as u128),
                                    countries::snapshot()
                                ),
                                10.5,
                                egui::FontFamily::Proportional,
                                tint(TEXT, 205),
                            ))
                            .wrap(),
                        );
                        ui.add_space(3.0);
                        ui.label(rich(
                            "RIR-delegated ranges embedded offline — no download needed.",
                            10.0,
                            egui::FontFamily::Proportional,
                            tint(MUTED, 190),
                        ));
                    } else {
                        ui.add(
                            egui::Label::new(rich(
                                format!(
                                    "Pick one of {} countries / territories. Its IPv4 + IPv6 ranges are bundled offline (RIR delegation data, snapshot {}).",
                                    countries::all().len(),
                                    countries::snapshot()
                                ),
                                10.5,
                                egui::FontFamily::Proportional,
                                MUTED,
                            ))
                            .wrap(),
                        );
                    }
                    ui.add_space(6.0);
                    ui.checkbox(&mut self.include_ipv6, "Include IPv6 ranges")
                        .on_hover_text(
                            "Country scans use IPv4 prefixes by default. IPv6 prefixes are included too when this is checked.",
                        );
                }
                TargetSource::Custom => {
                    ui.add(
                        egui::TextEdit::multiline(&mut self.inputs)
                            .desired_rows(4)
                            .desired_width(f32::INFINITY)
                            .font(egui::TextStyle::Monospace)
                            .hint_text("104.16.0.0/24\n1.1.1.1:443, 8.8.8.8:8443"),
                    );
                    ui.add_space(8.0);
                    ui.horizontal_wrapped(|ui| {
                        if ui
                            .add(egui::Button::new(rich(
                                "Fill Cloudflare ranges",
                                12.0,
                                egui::FontFamily::Proportional,
                                TEXT,
                            )))
                            .on_hover_text("Fill the box with Cloudflare's official IPv4 ranges")
                            .clicked()
                        {
                            self.inputs = targets::CLOUDFLARE_V4.to_string();
                            self.message = None;
                        }
                        if ui
                            .add(egui::Button::new(rich(
                                "Fill Google ranges",
                                12.0,
                                egui::FontFamily::Proportional,
                                TEXT,
                            )))
                            .on_hover_text("Fill the box with the built-in Google frontend IPv4 ranges")
                            .clicked()
                        {
                            self.inputs = targets::GOOGLE_V4.to_string();
                            if self.preset != Preset::Google {
                                self.apply_preset(Preset::Google);
                            }
                        }
                        #[cfg(not(target_os = "android"))]
                        {
                            if ui
                                .add(egui::Button::new(rich(
                                    "Load file...",
                                    12.0,
                                    egui::FontFamily::Proportional,
                                    TEXT,
                                )))
                                .on_hover_text("Load IPs / CIDRs from a text file")
                                .clicked()
                            {
                                if let Some(path) = rfd::FileDialog::new()
                                    .add_filter("Text / list", &["txt", "list", "csv", "conf"])
                                    .add_filter("All files", &["*"])
                                    .pick_file()
                                {
                                    match std::fs::read(&path) {
                                        Ok(bytes) => {
                                            self.inputs = String::from_utf8_lossy(&bytes)
                                                .trim_start_matches('\u{feff}')
                                                .to_string();
                                            self.message = None;
                                        }
                                        Err(err) => {
                                            self.message = Some(Notice::Error(format!(
                                                "Cannot read {}: {}",
                                                path.display(),
                                                err
                                            )));
                                        }
                                    }
                                }
                            }
                        }
                        if ui
                            .add(egui::Button::new(rich(
                                "Clear",
                                12.0,
                                egui::FontFamily::Proportional,
                                MUTED,
                            )))
                            .clicked()
                        {
                            self.inputs.clear();
                        }
                    });
                    ui.add_space(6.0);
                    if self.inputs.trim().is_empty() {
                        ui.label(rich(
                            format!(
                                "Accepted: IPs, CIDRs, and ip:port lines (comments with #). Current probe: {}.",
                                self.preset.label()
                            ),
                            10.5,
                            egui::FontFamily::Proportional,
                            tint(MUTED, 200),
                        ));
                    } else {
                        match summarize_custom_input(&self.inputs) {
                            Ok(summary) => {
                                let ports_text = if summary.inline_ports.is_empty() {
                                    String::new()
                                } else {
                                    format!(
                                        " · inline ports: {}",
                                        summary
                                            .inline_ports
                                            .iter()
                                            .map(|p| p.to_string())
                                            .collect::<Vec<_>>()
                                            .join(",")
                                    )
                                };
                                ui.label(rich(
                                    format!(
                                        "Parsed: {} entries · {} IPs{} · probe: {}",
                                        commas(summary.entries as u128),
                                        commas(summary.total_ips),
                                        ports_text,
                                        self.preset.label()
                                    ),
                                    10.5,
                                    egui::FontFamily::Proportional,
                                    GREEN,
                                ));
                                if !summary.inline_ports.is_empty() {
                                    ui.label(rich(
                                        "ip:port entries set the scan port automatically when Ports is left at 443.",
                                        10.0,
                                        egui::FontFamily::Proportional,
                                        tint(MUTED, 200),
                                    ));
                                }
                            }
                            Err(err) => {
                                ui.label(rich(
                                    format!("Custom list error: {}", err),
                                    10.5,
                                    egui::FontFamily::Proportional,
                                    RED,
                                ));
                            }
                        }
                        if self.preset != Preset::Custom {
                            ui.add_space(3.0);
                            ui.label(rich(
                                format!(
                                    "Heads-up: this list is probed with the {} preset. If your IPs are not {} servers, switch PROBE to Custom and set SNI.",
                                    self.preset.label(),
                                    self.preset.short_label()
                                ),
                                10.0,
                                egui::FontFamily::Proportional,
                                ORANGE,
                            ));
                        }
                    }
                }
            }
        });

        ui.add_space(10.0);

        card(ui, |ui| {
            section(ui, "CONFIG (OPTIONAL)", "Find best IPs for a proxy config");
            ui.label(rich(
                "Paste a VLESS / VMess / Trojan share link, Xray/sing-box JSON, or Clash YAML. SNI, Host, path, port and transport are applied to the probe.",
                10.5,
                egui::FontFamily::Proportional,
                tint(MUTED, 200),
            ));
            ui.add_space(6.0);
            ui.add(
                egui::TextEdit::multiline(&mut self.config_input)
                    .desired_rows(3)
                    .desired_width(f32::INFINITY)
                    .font(egui::TextStyle::Monospace)
                    .hint_text("vless://... or trojan://... or vmess://...\n{ \"outbounds\": [ ... ] }\nproxies:\n  - type: vless ..."),
            );
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add(egui::Button::new(rich(
                        "Parse & apply",
                        12.0,
                        egui::FontFamily::Proportional,
                        TEXT,
                    )))
                    .on_hover_text("Extract SNI / Host / path / port / transport from the config")
                    .clicked()
                {
                    let text = self.config_input.clone();
                    self.apply_config_text(&text);
                }
                #[cfg(not(target_os = "android"))]
                {
                    if ui
                        .add(egui::Button::new(rich(
                            "Load file...",
                            12.0,
                            egui::FontFamily::Proportional,
                            TEXT,
                        )))
                        .on_hover_text("Load a config file and apply it")
                        .clicked()
                    {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter(
                                "Proxy config",
                                &["txt", "json", "yaml", "yml", "conf"],
                            )
                            .add_filter("All files", &["*"])
                            .pick_file()
                        {
                            match std::fs::read(&path) {
                                Ok(bytes) => {
                                    let text = String::from_utf8_lossy(&bytes)
                                        .trim_start_matches('\u{feff}')
                                        .to_string();
                                    self.config_input = text.clone();
                                    self.apply_config_text(&text);
                                }
                                Err(err) => {
                                    self.message = Some(Notice::Error(format!(
                                        "Cannot read {}: {}",
                                        path.display(),
                                        err
                                    )));
                                }
                            }
                        }
                    }
                }
                if ui
                    .add(egui::Button::new(rich(
                        "Clear",
                        12.0,
                        egui::FontFamily::Proportional,
                        MUTED,
                    )))
                    .clicked()
                {
                    self.config_input.clear();
                    self.config_summary = None;
                }
            });
            if let Some(summary) = &self.config_summary {
                ui.add_space(6.0);
                ui.label(rich(
                    format!("Applied: {}", summary),
                    10.5,
                    egui::FontFamily::Proportional,
                    GREEN,
                ));
            }
        });

        ui.add_space(10.0);

        card(ui, |ui| {
            section(ui, "PROBE", "What counts as working");

            ui.columns(3, |columns| {
                for (index, preset) in Preset::ALL.iter().enumerate() {
                    let selected = self.preset == *preset;
                    let response = columns[index].add_sized(
                        [columns[index].available_width(), 30.0],
                        pill(selected, preset.short_label()),
                    );
                    if response.clicked() && !selected {
                        self.apply_preset(*preset);
                    }
                    response.on_hover_text(preset.label());
                }
            });

            ui.add_space(8.0);

            ui.columns(3, |columns| {
                for (index, (mode, hint)) in [
                    (
                        Mode::Http,
                        "Full HTTPS probe: TCP + TLS + HTTP 2xx/3xx (+ expected text)",
                    ),
                    (Mode::Tls, "TCP connect + TLS handshake with the SNI"),
                    (Mode::Tcp, "Only check whether the TCP port is reachable"),
                ]
                .iter()
                .enumerate()
                {
                    let selected = self.mode == *mode;
                    let response = columns[index].add_sized(
                        [columns[index].available_width(), 30.0],
                        pill(selected, mode.as_str().to_uppercase().as_str()),
                    );
                    if response.clicked() {
                        self.mode = *mode;
                    }
                    response.on_hover_text(*hint);
                }
            });

            if self.mode == Mode::Tcp {
                ui.add_space(6.0);
                ui.label(rich(
                    "TCP mode ignores SNI / Host / Path / expected text.",
                    10.5,
                    egui::FontFamily::Proportional,
                    ORANGE,
                ));
            }
            if self.mode == Mode::Http {
                ui.add_space(6.0);
                ui.checkbox(&mut self.websocket, "WebSocket upgrade (accept HTTP 101)")
                    .on_hover_text(
                        "Sends Upgrade: websocket headers and treats HTTP 101 as success. Used automatically by ws / httpupgrade proxy configs.",
                    );
            }

            ui.add_space(9.0);
            egui::Grid::new("probe_grid")
                .num_columns(2)
                .spacing([10.0, 7.0])
                .show(ui, |ui| {
                    ui.label(rich(
                        "SNI",
                        11.5,
                        egui::FontFamily::Proportional,
                        MUTED,
                    ));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.sni)
                            .desired_width(f32::INFINITY)
                            .hint_text("www.cloudflare.com"),
                    );
                    ui.end_row();

                    ui.label(rich(
                        "Host",
                        11.5,
                        egui::FontFamily::Proportional,
                        MUTED,
                    ));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.host)
                            .desired_width(f32::INFINITY)
                            .hint_text("(same as SNI)"),
                    );
                    ui.end_row();

                    ui.label(rich(
                        "Path",
                        11.5,
                        egui::FontFamily::Proportional,
                        MUTED,
                    ));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.path)
                            .desired_width(f32::INFINITY)
                            .hint_text("/cdn-cgi/trace"),
                    );
                    ui.end_row();
                });

            ui.add_space(8.0);
            ui.checkbox(&mut self.require_expect, "Require text in response");
            if self.require_expect {
                ui.add(
                    egui::TextEdit::singleline(&mut self.expect)
                        .desired_width(f32::INFINITY)
                        .hint_text("colo="),
                );
            }
        });

        ui.add_space(10.0);

        card(ui, |ui| {
            section(ui, "OPTIONS", "Speed and limits");
            egui::Grid::new("opt_grid")
                .num_columns(2)
                .spacing([10.0, 7.0])
                .show(ui, |ui| {
                    ui.label(rich(
                        "Ports",
                        11.5,
                        egui::FontFamily::Proportional,
                        MUTED,
                    ));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.ports)
                            .desired_width(f32::INFINITY)
                            .hint_text("443,2053,8443"),
                    );
                    ui.end_row();

                    ui.label(rich(
                        "Concurrency",
                        11.5,
                        egui::FontFamily::Proportional,
                        MUTED,
                    ));
                    ui.add(egui::Slider::new(&mut self.concurrency, 1..=256));
                    ui.end_row();

                    ui.label(rich(
                        "Timeout",
                        11.5,
                        egui::FontFamily::Proportional,
                        MUTED,
                    ));
                    ui.add(
                        egui::DragValue::new(&mut self.timeout_ms)
                            .range(100..=30_000)
                            .speed(50.0)
                            .suffix(" ms"),
                    );
                    ui.end_row();
                });

            ui.add_space(7.0);
            ui.checkbox(&mut self.random, "Random sample")
                .on_hover_text("Pick distinct random IPs instead of scanning sequentially");
            ui.horizontal(|ui| {
                ui.checkbox(&mut self.limit_enabled, "Limit IPs");
                ui.add_enabled(
                    self.limit_enabled,
                    egui::DragValue::new(&mut self.limit)
                        .range(1..=1_000_000)
                        .speed(10.0),
                );
                if !self.limit_enabled && self.random {
                    ui.label(rich(
                        "(default 1000)",
                        10.5,
                        egui::FontFamily::Proportional,
                        MUTED,
                    ));
                }
            });
        });

        if let Some(message) = &self.message {
            ui.add_space(8.0);
            match message {
                Notice::Info(text) => {
                    ui.label(rich(text, 11.5, egui::FontFamily::Proportional, GREEN));
                }
                Notice::Error(text) => {
                    ui.label(rich(text, 11.5, egui::FontFamily::Proportional, RED));
                }
            }
        }

        ui.add_space(6.0);
        ui.label(rich(
            "Direct-to-IP probing · no DNS lookups",
            10.5,
            egui::FontFamily::Proportional,
            tint(MUTED, 170),
        ));
    }

    // -----------------------------------------------------------------------------------------
    // Results (right)
    // -----------------------------------------------------------------------------------------

    fn results_actions_ui(&mut self, ui: &mut egui::Ui) {
        let has_results = !self.ok_results.is_empty();
        if ui
            .add_enabled(
                has_results,
                egui::Button::new(rich(
                    "Save JSON",
                    12.0,
                    egui::FontFamily::Proportional,
                    TEXT,
                )),
            )
            .on_hover_text("Save full details for every working IP")
            .clicked()
        {
            self.export_json();
        }
        if ui
            .add_enabled(
                has_results,
                egui::Button::new(rich(
                    "Save TXT",
                    12.0,
                    egui::FontFamily::Proportional,
                    TEXT,
                )),
            )
            .on_hover_text("Save working IPs as ip:port lines, fastest first")
            .clicked()
        {
            self.export_txt();
        }
        if ui
            .add_enabled(
                has_results,
                egui::Button::new(rich(
                    "Copy all",
                    12.0,
                    egui::FontFamily::Proportional,
                    TEXT,
                )),
            )
            .on_hover_text("Copy every working ip:port to the clipboard")
            .clicked()
        {
            self.copy_all(ui.ctx());
        }
        if ui
            .add_enabled(
                !self.scanning && (self.done > 0 || self.finished_once),
                egui::Button::new(rich(
                    "Reset",
                    12.0,
                    egui::FontFamily::Proportional,
                    MUTED,
                )),
            )
            .on_hover_text("Clear the table and counters")
            .clicked()
        {
            self.reset_results();
        }
    }

    #[cfg_attr(target_os = "android", allow(unused_variables))]
    fn copy_all(&mut self, ctx: &egui::Context) {
        let text = self
            .ok_results
            .iter()
            .map(|rec| rec.addr())
            .collect::<Vec<_>>()
            .join("\n");
        let count = self.ok_results.len();

        #[cfg(target_os = "android")]
        {
            match crate::android::copy_text(&text) {
                Ok(()) => {
                    self.message = Some(Notice::Info(format!(
                        "Copied {} addresses to the clipboard",
                        count
                    )));
                }
                Err(err) => {
                    self.message = Some(Notice::Error(format!("Cannot copy: {}", err)));
                }
            }
        }
        #[cfg(not(target_os = "android"))]
        {
            ctx.copy_text(text);
            self.message = Some(Notice::Info(format!(
                "Copied {} addresses to the clipboard",
                count
            )));
        }
    }

    fn results_ui(&mut self, ui: &mut egui::Ui, compact: bool) {
        let live_elapsed = self
            .started
            .map(|t| t.elapsed().as_secs_f64())
            .unwrap_or(0.0);
        let elapsed = if self.scanning {
            live_elapsed
        } else {
            self.elapsed_s
        };
        let total = self.total_targets.max(self.done);
        let fraction = if total > 0 {
            (self.done as f32 / total as f32).clamp(0.0, 1.0)
        } else {
            0.0
        };

        let ok_count = self.ok_results.len() as u64;
        if compact {
            ui.horizontal_wrapped(|ui| {
                ui.label(rich("Results", 20.0, semibold(), TEXT));
                ui.add_space(4.0);
                chip(
                    ui,
                    &format!("{} working", commas(ok_count as u128)),
                    if ok_count > 0 { GREEN } else { MUTED },
                    tint(if ok_count > 0 { GREEN } else { MUTED }, 26),
                );
            });
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                self.results_actions_ui(ui);
            });
        } else {
            ui.horizontal(|ui| {
                ui.label(rich("Results", 20.0, semibold(), TEXT));
                ui.add_space(4.0);
                chip(
                    ui,
                    &format!("{} working", commas(ok_count as u128)),
                    if ok_count > 0 { GREEN } else { MUTED },
                    tint(if ok_count > 0 { GREEN } else { MUTED }, 26),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    self.results_actions_ui(ui);
                });
            });
        }

        ui.add_space(10.0);

        card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(rich("Scan progress", 12.0, semibold(), TEXT));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let percent = if total > 0 {
                        format!("{:.0}%", fraction * 100.0)
                    } else {
                        "0%".to_string()
                    };
                    ui.label(rich(percent, 13.0, semibold(), ACCENT));
                    ui.label(rich(
                        &format!(
                            "{} / {}",
                            commas(self.done as u128),
                            commas(total as u128)
                        ),
                        11.0,
                        egui::FontFamily::Proportional,
                        MUTED,
                    ));
                });
            });
            ui.add_space(6.0);
            ui.add(
                egui::ProgressBar::new(fraction)
                    .desired_height(16.0)
                    .fill(ACCENT)
                    .text(if self.scanning { "scanning..." } else { "" }),
            );
            ui.add_space(12.0);

            let ok_count = self.ok_results.len() as u64;
            let failed = self.done.saturating_sub(ok_count);
            let speed = if elapsed > 0.05 {
                self.done as f64 / elapsed
            } else {
                0.0
            };
            let spacing = 8.0;
            let cols = if compact { 2 } else { 4 };
            let width = ((ui.available_width() - spacing * (cols - 1) as f32) / cols as f32).max(80.0);
            let cards = [
                ("WORKING", commas(ok_count as u128), GREEN),
                ("FAILED", commas(failed as u128), RED),
                ("SPEED", format!("{:.0}/s", speed), ACCENT),
                ("ELAPSED", format!("{:.1}s", elapsed), PURPLE),
            ];
            for row in cards.chunks(cols) {
                ui.horizontal(|ui| {
                    for (index, (label, value, color)) in row.iter().enumerate() {
                        if index > 0 {
                            ui.add_space(spacing);
                        }
                        stat_card(ui, width, label, value, *color);
                    }
                });
                ui.add_space(6.0);
            }

            if self.done > 0 {
                ui.add_space(9.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(rich(
                        "Failures",
                        10.5,
                        egui::FontFamily::Proportional,
                        MUTED,
                    ));
                    for (label, value) in [
                        ("TCP", self.fails[0]),
                        ("TLS", self.fails[1]),
                        ("HTTP", self.fails[2]),
                        ("Blocked", self.fails[3]),
                        ("Expected", self.fails[4]),
                    ] {
                        if value > 0 {
                            chip(
                                ui,
                                &format!("{} {}", label, commas(value as u128)),
                                MUTED,
                                tint(MUTED, 18),
                            );
                        }
                    }
                    if self.other_fails > 0 {
                        chip(
                            ui,
                            &format!("Other {}", commas(self.other_fails as u128)),
                            MUTED,
                            tint(MUTED, 18),
                        );
                    }
                });
            }
            if !self.detail.is_empty() {
                ui.add_space(4.0);
                ui.label(rich(
                    &self.detail,
                    10.5,
                    egui::FontFamily::Proportional,
                    tint(MUTED, 210),
                ));
            }
        });

        ui.add_space(12.0);

        if self.ok_results.is_empty() {
            let source_summary = self.source_summary();
            empty_state(
                ui,
                self.scanning,
                self.finished_once,
                self.cancelled,
                compact,
                &source_summary,
            );
            return;
        }

        if compact {
            self.results_list_ui(ui);
            return;
        }

        card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(rich("Working IPs", 13.0, semibold(), TEXT));
                ui.label(rich(
                    "fastest first",
                    10.5,
                    egui::FontFamily::Proportional,
                    MUTED,
                ));
            });
            ui.add_space(6.0);

            let row_height = egui::TextStyle::Body.resolve(ui.style()).size + 13.0;
            TableBuilder::new(ui)
                .striped(true)
                .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
                .column(Column::exact(30.0))
                .column(Column::exact(190.0))
                .column(Column::exact(62.0))
                .column(Column::exact(56.0))
                .column(Column::exact(56.0))
                .column(Column::exact(56.0))
                .column(Column::exact(64.0))
                .column(Column::remainder())
                .header(26.0, |mut header| {
                    for title in ["#", "ADDRESS", "TOTAL", "TCP", "TLS", "HTTP", "STATUS", "INFO"] {
                        header.col(|ui| {
                            ui.label(rich(
                                title,
                                9.5,
                                egui::FontFamily::Proportional,
                                tint(MUTED, 220),
                            ));
                        });
                    }
                })
                .body(|body| {
                    body.rows(row_height, self.ok_results.len(), |mut row| {
                        let index = row.index();
                        let rec = &self.ok_results[index];
                        row.col(|ui| {
                            ui.label(rich(
                                (index + 1).to_string(),
                                11.0,
                                egui::FontFamily::Proportional,
                                tint(MUTED, 190),
                            ));
                        });
                        row.col(|ui| {
                            ui.label(rich(
                                rec.addr(),
                                12.5,
                                egui::FontFamily::Monospace,
                                TEXT,
                            ));
                        });
                        row.col(|ui| {
                            let color = rec
                                .latency_ms
                                .map(latency_color)
                                .unwrap_or(MUTED);
                            ui.label(rich(
                                fmt_ms(rec.latency_ms),
                                12.0,
                                egui::FontFamily::Proportional,
                                color,
                            ));
                        });
                        for value in [rec.tcp_ms, rec.tls_ms, rec.http_ms] {
                            row.col(|ui| {
                                ui.label(rich(
                                    fmt_ms(value),
                                    11.5,
                                    egui::FontFamily::Proportional,
                                    tint(TEXT, 215),
                                ));
                            });
                        }
                        row.col(|ui| match rec.status {
                            Some(status) => {
                                let color = if (200..400).contains(&status) { GREEN } else { RED };
                                chip(ui, &status.to_string(), color, tint(color, 26));
                            }
                            None => {
                                ui.label(rich(
                                    "—",
                                    11.5,
                                    egui::FontFamily::Proportional,
                                    MUTED,
                                ));
                            }
                        });
                        row.col(|ui| {
                            if let Some(colo) = &rec.colo {
                                chip(
                                    ui,
                                    &format!("colo {}", colo),
                                    ACCENT,
                                    tint(ACCENT, 24),
                                );
                            }
                            if let Some(server) = &rec.server {
                                chip(
                                    ui,
                                    &format!("server {}", server),
                                    MUTED,
                                    tint(MUTED, 18),
                                );
                            }
                            if rec.colo.is_none() && rec.server.is_none() {
                                ui.label(rich(
                                    "—",
                                    11.5,
                                    egui::FontFamily::Proportional,
                                    tint(MUTED, 160),
                                ));
                            }
                        });
                    });
                });
        });
    }

    fn results_list_ui(&mut self, ui: &mut egui::Ui) {
        card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(rich("Working IPs", 13.0, semibold(), TEXT));
                ui.label(rich(
                    "fastest first",
                    10.5,
                    egui::FontFamily::Proportional,
                    MUTED,
                ));
            });
            ui.add_space(6.0);

            for (index, rec) in self.ok_results.iter().enumerate() {
                egui::Frame::default()
                    .fill(FIELD)
                    .corner_radius(egui::CornerRadius::same(8))
                    .inner_margin(egui::Margin::symmetric(10, 8))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal_wrapped(|ui| {
                            ui.label(rich(
                                format!("#{}", index + 1),
                                10.5,
                                egui::FontFamily::Proportional,
                                tint(MUTED, 190),
                            ));
                            ui.label(rich(
                                rec.addr(),
                                13.0,
                                egui::FontFamily::Monospace,
                                TEXT,
                            ));
                            let color = rec
                                .latency_ms
                                .map(latency_color)
                                .unwrap_or(MUTED);
                            ui.label(rich(
                                fmt_ms(rec.latency_ms),
                                12.5,
                                egui::FontFamily::Proportional,
                                color,
                            ));
                            if let Some(status) = rec.status {
                                let color = if (200..400).contains(&status) { GREEN } else { RED };
                                chip(ui, &status.to_string(), color, tint(color, 26));
                            }
                        });
                        ui.add_space(2.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.label(rich(
                                format!(
                                    "TCP {}  TLS {}  HTTP {}",
                                    fmt_ms(rec.tcp_ms),
                                    fmt_ms(rec.tls_ms),
                                    fmt_ms(rec.http_ms)
                                ),
                                10.5,
                                egui::FontFamily::Proportional,
                                tint(TEXT, 200),
                            ));
                            if let Some(colo) = &rec.colo {
                                chip(
                                    ui,
                                    &format!("colo {}", colo),
                                    ACCENT,
                                    tint(ACCENT, 24),
                                );
                            }
                            if let Some(server) = &rec.server {
                                chip(
                                    ui,
                                    &format!("server {}", server),
                                    MUTED,
                                    tint(MUTED, 18),
                                );
                            }
                        });
                    });
                ui.add_space(5.0);
            }
        });
    }

    fn export_txt(&mut self) {
        if self.ok_results.is_empty() {
            return;
        }
        #[cfg(not(target_os = "android"))]
        let path = {
            let Some(path) = rfd::FileDialog::new()
                .set_file_name("clean-ips.txt")
                .add_filter("Text", &["txt"])
                .save_file()
            else {
                return;
            };
            path
        };
        #[cfg(target_os = "android")]
        let path = match mobile_export_path("clean-ips.txt") {
            Ok(path) => path,
            Err(err) => {
                self.message = Some(Notice::Error(err));
                return;
            }
        };
        let mut text = String::new();
        for rec in &self.ok_results {
            text.push_str(&rec.addr());
            text.push('\n');
        }
        match std::fs::write(&path, text) {
            Ok(()) => {
                self.message = Some(Notice::Info(format!(
                    "Saved {} working IPs to {}",
                    self.ok_results.len(),
                    path.display()
                )));
            }
            Err(err) => {
                self.message = Some(Notice::Error(format!(
                    "Cannot write {}: {}",
                    path.display(),
                    err
                )));
            }
        }
    }

    fn export_json(&mut self) {
        if self.ok_results.is_empty() {
            return;
        }
        #[cfg(not(target_os = "android"))]
        let path = {
            let Some(path) = rfd::FileDialog::new()
                .set_file_name("ip-scanner-results.json")
                .add_filter("JSON", &["json"])
                .save_file()
            else {
                return;
            };
            path
        };
        #[cfg(target_os = "android")]
        let path = match mobile_export_path("ip-scanner-results.json") {
            Ok(path) => path,
            Err(err) => {
                self.message = Some(Notice::Error(err));
                return;
            }
        };
        let result = serde_json::to_string_pretty(&self.ok_results)
            .map(|mut json| {
                json.push('\n');
                json
            })
            .map_err(|e| format!("Cannot serialize results: {}", e))
            .and_then(|json| {
                std::fs::write(&path, json).map_err(|e| format!("Cannot write {}: {}", path.display(), e))
            });
        match result {
            Ok(()) => {
                self.message = Some(Notice::Info(format!(
                    "Saved {} working IPs to {}",
                    self.ok_results.len(),
                    path.display()
                )));
            }
            Err(err) => {
                self.message = Some(Notice::Error(err));
            }
        }
    }
}

#[cfg(target_os = "android")]
fn mobile_export_path(file_name: &str) -> Result<std::path::PathBuf, String> {
    let dir = crate::android::files_dir()
        .ok_or_else(|| "App storage directory is unavailable.".to_string())?;
    std::fs::create_dir_all(&dir)
        .map_err(|e| format!("Cannot create {}: {}", dir.display(), e))?;
    Ok(dir.join(file_name))
}

fn stat_card(ui: &mut egui::Ui, width: f32, label: &str, value: &str, color: egui::Color32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 64.0), egui::Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, egui::CornerRadius::same(10), FIELD);
    painter.rect_stroke(
        rect,
        egui::CornerRadius::same(10),
        egui::Stroke::new(1.0_f32, tint(color, 40)),
        egui::StrokeKind::Inside,
    );
    painter.text(
        rect.left_top() + egui::vec2(12.0, 11.0),
        egui::Align2::LEFT_TOP,
        label,
        egui::FontId::proportional(9.5),
        MUTED,
    );
    painter.text(
        rect.left_bottom() + egui::vec2(12.0, -10.0),
        egui::Align2::LEFT_BOTTOM,
        value,
        egui::FontId::proportional(21.0),
        color,
    );
}

fn empty_state(
    ui: &mut egui::Ui,
    scanning: bool,
    finished: bool,
    cancelled: bool,
    compact: bool,
    source_summary: &str,
) {
    let height = if compact {
        ui.available_height().max(240.0)
    } else {
        ui.available_height().max(280.0)
    };
    let hint = |ui: &mut egui::Ui, text: &str| {
        ui.add(
            egui::Label::new(rich(
                text,
                if compact { 12.5 } else { 12.0 },
                egui::FontFamily::Proportional,
                MUTED,
            ))
            .wrap(),
        );
    };
    ui.allocate_ui_with_layout(
        egui::vec2(ui.available_width(), height),
        egui::Layout::top_down(egui::Align::Center),
        |ui| {
            ui.add_space(if compact { 26.0 } else { 46.0 });
            let (rect, _) = ui.allocate_exact_size(egui::vec2(110.0, 110.0), egui::Sense::hover());
            let time = ui.input(|input| input.time);
            paint_radar(ui.painter(), rect, scanning, time);
            ui.add_space(16.0);

            if scanning {
                ui.label(rich("Scanning...", 18.0, semibold(), TEXT));
                ui.add_space(4.0);
                hint(ui, "Working IPs will appear here the moment they are found.");
                ui.add_space(10.0);
                ui.spinner();
            } else if finished && cancelled {
                ui.label(rich("Scan cancelled", 18.0, semibold(), ORANGE));
                ui.add_space(4.0);
                hint(ui, "Results collected before stopping are kept in the list.");
            } else if finished {
                ui.label(rich("No working IPs found", 18.0, semibold(), RED));
                ui.add_space(4.0);
                hint(
                    ui,
                    "Try another preset / SNI / path, a longer timeout, more targets, or check your network.",
                );
            } else {
                ui.label(rich("Ready to scan", 18.0, semibold(), TEXT));
                ui.add_space(4.0);
                hint(
                    ui,
                    if compact {
                        "Configure targets below, then press Start scan."
                    } else {
                        "Configure targets on the left, then press Start scan."
                    },
                );
                ui.add_space(8.0);
                ui.add(
                    egui::Label::new(rich(
                        if compact {
                            format!("{} · random 1000 · port 443 · HTTPS", source_summary)
                        } else {
                            format!(
                                "{} · random 1000 IPs · port 443 · HTTPS probe",
                                source_summary
                            )
                        },
                        11.0,
                        egui::FontFamily::Proportional,
                        MUTED,
                    ))
                    .wrap(),
                );
            }
        },
    );
}

impl eframe::App for ScannerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_messages(ctx);

        #[cfg(target_os = "android")]
        let compact = true;
        #[cfg(not(target_os = "android"))]
        let compact = ctx.screen_rect().width() < 880.0;

        // On Android the window is edge-to-edge, so keep clear of the system bars.
        let (header_top, header_bottom, bottom_inset) = if cfg!(target_os = "android") {
            (32, 10, 26.0)
        } else {
            (11, 11, 0.0)
        };
        let (header_h, panel_pad) = if compact {
            (14, 12)
        } else {
            (18, 16)
        };

        egui::TopBottomPanel::top("header")
            .frame(
                egui::Frame::default()
                    .fill(HEADER)
                    .inner_margin(egui::Margin {
                        left: header_h,
                        right: header_h,
                        top: header_top,
                        bottom: header_bottom,
                    }),
            )
            .show(ctx, |ui| {
                self.header_ui(ui, compact);
            });

        if compact {
            egui::CentralPanel::default()
                .frame(
                    egui::Frame::default()
                        .fill(BG)
                        .inner_margin(egui::Margin {
                            left: panel_pad,
                            right: panel_pad,
                            top: panel_pad,
                            bottom: panel_pad,
                        }),
                )
                .show(ctx, |ui| {
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            self.settings_ui(ui);
                            ui.add_space(14.0);
                            ui.separator();
                            ui.add_space(12.0);
                            self.results_ui(ui, true);
                            ui.add_space(12.0 + bottom_inset);
                        });
                });
            return;
        }

        egui::SidePanel::left("settings")
            .resizable(false)
            .exact_width(392.0)
            .frame(
                egui::Frame::default()
                    .fill(SIDEBAR)
                    .inner_margin(egui::Margin::symmetric(13, 8)),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        self.settings_ui(ui);
                        ui.add_space(12.0);
                    });
            });

        egui::CentralPanel::default()
            .frame(
                egui::Frame::default()
                    .fill(BG)
                    .inner_margin(egui::Margin::same(16)),
            )
            .show(ctx, |ui| {
                // Soft background glows behind the results area.
                let rect = ui.max_rect();
                let painter = ui.painter();
                painter.circle_filled(
                    rect.right_top() + egui::vec2(-40.0, 30.0),
                    260.0,
                    egui::Color32::from_rgba_unmultiplied(37, 99, 235, 12),
                );
                painter.circle_filled(
                    rect.left_bottom() + egui::vec2(60.0, -20.0),
                    220.0,
                    egui::Color32::from_rgba_unmultiplied(45, 212, 191, 8),
                );
                self.results_ui(ui, false);
            });
    }
}

// ---------------------------------------------------------------------------------------------
// Scan worker (runs on a background thread with its own Tokio runtime)
// ---------------------------------------------------------------------------------------------

fn emit(tx: &Sender<ScanMsg>, ctx: &egui::Context, msg: ScanMsg) {
    let _ = tx.send(msg);
    ctx.request_repaint();
}

fn worker_fail(tx: &Sender<ScanMsg>, ctx: &egui::Context, message: String) {
    let _ = tx.send(ScanMsg::Failed(message));
    ctx.request_repaint();
}

async fn scan_worker(
    req: ScanRequest,
    tx: Sender<ScanMsg>,
    cancel: Arc<AtomicBool>,
    ctx: egui::Context,
) {
    let (ranges, source_label, inline_ports) = match req.source {
        TargetSource::Cloudflare => (
            targets::cloudflare_v4_ranges().to_vec(),
            "Cloudflare ranges".to_string(),
            Vec::new(),
        ),
        TargetSource::Google => (
            targets::google_v4_ranges().to_vec(),
            "Google ranges".to_string(),
            Vec::new(),
        ),
        TargetSource::Country => {
            let country = match countries::lookup(req.country_code.as_deref().unwrap_or("")) {
                Ok(country) => country,
                Err(err) => return worker_fail(&tx, &ctx, format!("{:#}", err)),
            };
            let label = if req.include_ipv6 {
                format!("{} (IPv4 + IPv6)", country.label())
            } else {
                format!("{} (IPv4)", country.label())
            };
            match country.ranges_for(req.include_ipv6) {
                Ok(ranges) => (ranges, label, Vec::new()),
                Err(err) => return worker_fail(&tx, &ctx, format!("{:#}", err)),
            }
        }
        TargetSource::Custom => match parse_entries_with_ports(&req.inputs) {
            Ok((ranges, ports)) => (ranges, "Custom list".to_string(), ports),
            Err(err) => return worker_fail(&tx, &ctx, format!("{:#}", err)),
        },
    };
    let ports_raw = if req.source == TargetSource::Custom
        && !inline_ports.is_empty()
        && req.ports.trim() == "443"
    {
        inline_ports
            .iter()
            .map(|port| port.to_string())
            .collect::<Vec<_>>()
            .join(",")
    } else {
        req.ports.clone()
    };
    let ports = match parse_ports(&ports_raw) {
        Ok(p) => p,
        Err(err) => return worker_fail(&tx, &ctx, format!("{:#}", err)),
    };
    if req.concurrency == 0 {
        return worker_fail(&tx, &ctx, "Concurrency must be at least 1.".to_string());
    }
    if req.timeout_ms == 0 {
        return worker_fail(&tx, &ctx, "Timeout must be at least 1 ms.".to_string());
    }
    if matches!(req.limit, Some(0)) {
        return worker_fail(&tx, &ctx, "Limit must be at least 1.".to_string());
    }
    let selection = match select_ips(&ranges, req.limit, req.random) {
        Ok(s) => s,
        Err(err) => return worker_fail(&tx, &ctx, format!("{:#}", err)),
    };

    let sni = req.sni.trim().trim_end_matches('.').to_string();
    if sni.is_empty() {
        return worker_fail(
            &tx,
            &ctx,
            "SNI is required (e.g. www.cloudflare.com or your own domain).".to_string(),
        );
    }
    let host = if req.host.trim().is_empty() {
        sni.clone()
    } else {
        req.host.trim().trim_end_matches('.').to_string()
    };
    let path = req.path.trim().to_string();
    if !path.starts_with('/') || path.chars().any(|c| c.is_control() || c == ' ') {
        return worker_fail(
            &tx,
            &ctx,
            "Path must start with '/' and contain no spaces.".to_string(),
        );
    }
    let expect = if req.require_expect && !req.expect.is_empty() {
        Some(req.expect.clone())
    } else {
        None
    };

    let cfg = match ProbeConfig::new(
        req.mode,
        &sni,
        host,
        path,
        expect,
        Duration::from_millis(req.timeout_ms),
    ) {
        Ok(cfg) => Arc::new(cfg.with_websocket(req.mode == Mode::Http && req.websocket)),
        Err(err) => return worker_fail(&tx, &ctx, format!("{:#}", err)),
    };

    let ip_count = selection.ips.len();
    let total_targets = (ip_count as u64).saturating_mul(ports.len() as u64);
    let detail = format!(
        "source: {}  |  {} entries -> {} IPs available  |  {} IPs ({}) x {} port(s) [{}]  |  {} / {}  |  timeout {} ms  |  concurrency {}",
        source_label,
        commas(ranges.len() as u128),
        commas(selection.total_ips),
        commas(ip_count as u128),
        if req.random { "random sample" } else { "sequential" },
        ports.len(),
        ports
            .iter()
            .map(|p| p.to_string())
            .collect::<Vec<_>>()
            .join(","),
        if req.mode == Mode::Http && req.websocket {
            "HTTP+WS".to_string()
        } else {
            req.mode.as_str().to_uppercase()
        },
        sni,
        req.timeout_ms,
        req.concurrency,
    );
    emit(
        &tx,
        &ctx,
        ScanMsg::Started {
            detail,
            total_targets,
        },
    );

    let started = Instant::now();
    let ports_for_stream = ports.clone();
    let stream = stream::iter(selection.ips.into_iter().flat_map(move |ip| {
        let ports = ports_for_stream.clone();
        ports.into_iter().map(move |port| SocketAddr::new(ip, port))
    }))
    .map(|addr| {
        let cfg = Arc::clone(&cfg);
        async move { probe(addr.ip(), addr.port(), cfg).await }
    });

    let in_flight = stream.buffer_unordered(req.concurrency);
    futures::pin_mut!(in_flight);
    let mut was_cancelled = false;
    while let Some(rec) = in_flight.next().await {
        if cancel.load(Ordering::Relaxed) {
            was_cancelled = true;
            break;
        }
        emit(&tx, &ctx, ScanMsg::Record(rec));
    }
    if !was_cancelled && cancel.load(Ordering::Relaxed) {
        was_cancelled = true;
    }

    emit(
        &tx,
        &ctx,
        ScanMsg::Finished {
            elapsed_s: started.elapsed().as_secs_f64(),
            cancelled: was_cancelled,
            total_targets,
        },
    );
}

// ---------------------------------------------------------------------------------------------
// Small helpers
// ---------------------------------------------------------------------------------------------

fn fmt_ms(value: Option<f64>) -> String {
    match value {
        Some(ms) => format!("{:.0} ms", ms),
        None => "—".to_string(),
    }
}

/// Format an integer with thousands separators (e.g. 4919552 -> "4,919,552").
fn commas(n: u128) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

// --- Programmatic window icon (blue rounded square, globe + green check badge) ----------------

fn build_icon() -> egui::IconData {
    let size = 64usize;
    let mut rgba = vec![0u8; size * size * 4];
    for y in 0..size {
        for x in 0..size {
            let fx = x as f32 + 0.5;
            let fy = y as f32 + 0.5;
            if !rounded_rect(fx, fy, 2.0, 2.0, 60.0, 60.0, 13.0) {
                continue;
            }
            let t = ((fx + fy) / 124.0).clamp(0.0, 1.0);
            let mut col = [
                lerp(37.0, 14.0, t),
                lerp(99.0, 165.0, t),
                lerp(235.0, 233.0, t),
                255.0,
            ];

            let white = [255.0, 255.0, 255.0, 255.0];
            let pen = 1.7;
            let d = ((fx - 31.0).powi(2) + (fy - 31.0).powi(2)).sqrt();
            // globe outline + meridian + equator
            if (d - 16.5).abs() < pen
                || (fy - 31.0).abs() < pen && (fx - 31.0).abs() < 16.5
                || {
                    let e = ((fx - 31.0) / 7.8).powi(2) + ((fy - 31.0) / 16.5).powi(2);
                    (e - 1.0).abs() < 0.085 && d < 17.0
                }
            {
                col = white;
            }

            // green badge + white check mark
            let bd = ((fx - 46.0).powi(2) + (fy - 46.0).powi(2)).sqrt();
            if bd < 12.0 {
                col = [34.0, 197.0, 94.0, 255.0];
            }
            if seg_dist(fx, fy, 40.0, 46.5, 44.5, 51.0) < 1.9
                || seg_dist(fx, fy, 44.5, 51.0, 52.0, 41.5) < 1.9
            {
                col = white;
            }

            let i = (y * size + x) * 4;
            rgba[i] = col[0].clamp(0.0, 255.0) as u8;
            rgba[i + 1] = col[1].clamp(0.0, 255.0) as u8;
            rgba[i + 2] = col[2].clamp(0.0, 255.0) as u8;
            rgba[i + 3] = col[3].clamp(0.0, 255.0) as u8;
        }
    }
    egui::IconData {
        rgba,
        width: size as u32,
        height: size as u32,
    }
}

fn rounded_rect(x: f32, y: f32, rx: f32, ry: f32, w: f32, h: f32, r: f32) -> bool {
    if x < rx || y < ry || x > rx + w || y > ry + h {
        return false;
    }
    let cx = if x < rx + r {
        rx + r
    } else if x > rx + w - r {
        rx + w - r
    } else {
        x
    };
    let cy = if y < ry + r {
        ry + r
    } else if y > ry + h - r {
        ry + h - r
    } else {
        y
    };
    (x - cx).powi(2) + (y - cy).powi(2) <= r * r
}

fn seg_dist(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let (dx, dy) = (bx - ax, by - ay);
    let len2 = dx * dx + dy * dy;
    let t = if len2 == 0.0 {
        0.0
    } else {
        (((px - ax) * dx + (py - ay) * dy) / len2).clamp(0.0, 1.0)
    };
    let (qx, qy) = (ax + t * dx, ay + t * dy);
    ((px - qx).powi(2) + (py - qy).powi(2)).sqrt()
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
