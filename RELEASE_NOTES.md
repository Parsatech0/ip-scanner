# IP Scanner - Release Notes

## v1.3.0

**Custom IPs, Google ranges and config-aware scanning.** Version 1.3.0 makes the **Custom list** and **Google** modes reliable on every platform, and adds optional **proxy config import** so the scanner finds the best IPs for the exact config you use.

### Highlights

- **Google preset + built-in Google ranges**
  - Curated Google frontend IPv4 ranges (26 CIDRs, 7,168 addresses, snapshot 2027-01-01, verified against `www.google.com/generate_204`) are compiled into every binary and shipped as `ranges/google-v4.txt`
  - In the app, picking the **Google** preset automatically switches the IP source to Google ranges and picking the Google source applies the Google preset, so Cloudflare ranges are never probed with Google SNI
  - In the CLI, `--preset google` without `--cidr` / `--file` / `--country` scans the built-in Google ranges automatically
- **Custom list fixes**
  - Accepts `ip:port`, `cidr:port` and `[ipv6]:port` entries in files and `--cidr`; inline ports are used when `--ports` is omitted (CLI) or **Ports** is left at `443` (app)
  - Live parse feedback in the app: parsed entry count, total IPs, detected inline ports and a warning when the selected probe preset does not match the list
  - New **Fill Google ranges** button next to **Fill Cloudflare ranges**
- **Proxy config import (optional)**
  - `--config <FILE_OR_TEXT>` in the CLI and a **CONFIG (optional)** card in the desktop and Android apps
  - Supports VLESS / VMess / Trojan share links, Xray / V2Ray JSON outbounds, sing-box JSON outbounds and Clash / Clash.Meta YAML proxies (including `reality-opts`)
  - Extracts SNI, Host, path, port and mode to probe the best IPs for that config; with no explicit targets it scans the built-in Cloudflare ranges
  - WebSocket transports (`ws` / `httpupgrade`) send an HTTP Upgrade handshake and accept `101` in addition to `2xx` / `3xx`; plain TLS uses TLS mode; Reality and non-HTTP transports use TLS-only verification; non-TLS configs fall back to TCP reachability
  - New `--websocket` flag and **WebSocket upgrade (accept HTTP 101)** checkbox; explicit `--sni`, `--host`, `--path`, `--mode`, `--ports` flags still override the config
- **Built-in target ranges**
  - New `src/targets.rs` embeds Cloudflare (15 IPv4 CIDRs, 1,524,736 addresses) and Google ranges with cached parsed accessors
  - New `src/config.rs` proxy config parser (no new crate dependencies)
  - Documentation, installer, release notes and workflows updated to `1.3.0`

### Release assets

| Platform | Asset | Description |
|---|---|---|
| Windows | `IPScanner-1.3.0-installer-windows-x64.exe` | Recommended installer (per-user, shortcuts, uninstall entry) |
| Windows | `IPScanner-1.3.0-gui-windows-x64.zip` | Portable desktop app with docs |
| Windows | `IPScanner-1.3.0-portable-windows-x64.zip` | GUI + CLI + Cloudflare / Google range files |
| Windows | `IPScanner-1.3.0-cli-windows-x64.exe` | Command-line scanner |
| Linux | `IPScanner-1.3.0-gui-linux-x64.tar.gz` | Portable desktop app with docs and ranges |
| Linux | `IPScanner-1.3.0-cli-linux-x64` / `-cli-linux-arm64` / `-cli-linux-armv7` | Command-line scanner |
| macOS | `IPScanner-1.3.0-gui-macos-intel.zip` / `-gui-macos-apple-silicon.zip` | `IP Scanner.app` bundle |
| macOS | `IPScanner-1.3.0-cli-macos-intel` / `-cli-macos-apple-silicon` | Command-line scanner |
| Android | `IPScanner-1.3.0-android-universal.apk` | Universal APK (`arm64-v8a` + `armeabi-v7a`) |
| Android | `IPScanner-1.3.0-android-arm64-v8a.apk` / `-android-armeabi-v7a.apk` | Per-ABI APKs |
| All | `SHA256SUMS.txt` | SHA-256 checksums for all assets |

### Notes

- Google frontend ranges change more often than Cloudflare's; the embedded list is a curated snapshot. Add current ranges in **Custom list** or pass your own `--file` if your region rotates to other prefixes.
- Config import maps WebSocket (`ws` / `httpupgrade`) to an HTTP Upgrade probe; Reality, gRPC, HTTP/2 and xhttp transports fall back to TLS-only verification (TCP + TLS handshake / certificate) because their full framing is not implemented. The scanner never connects to the server named in the config.
- If the config server is an IP address (no domain), no SNI can be derived; provide the domain with `--sni` or the **SNI** field.
- Windows binaries are still not code-signed, so SmartScreen may ask you to confirm with **More info -> Run anyway**.
- macOS builds are ad-hoc signed, not notarized: right-click -> **Open**, or run `xattr -dr com.apple.quarantine "IP Scanner.app"` on first launch.
- Linux GUI needs OpenGL / X11 or Wayland runtime libraries (`libgl1`, `libegl1`, `libxkbcommon0`, `libx11-6`, `libwayland-client0`); `Save TXT` / `Save JSON` use the XDG Desktop Portal.
- Android requires **Android 7.0+ (API 24+)** and allows installing unknown apps (sideloading).
- If no Android keystore secrets are configured, CI signs APKs with an ephemeral key; uninstall older builds before installing a newer one.

---

## v1.2.0

**Choose which country your IPs come from.** Version 1.2.0 adds an offline **Country IP source** to the CLI, the desktop app (Windows, Linux, macOS) and the Android app, with a searchable country picker and `--country` support.

### Highlights

- **Country IP source on every platform**
  - Bundled IPv4 + IPv6 prefixes for **238 countries / territories**, compiled directly into every binary — no download or network lookup when picking a country
  - Data source: [ipverse/country-ip-blocks](https://github.com/ipverse/country-ip-blocks) (CC0-1.0), aggregated from the five Regional Internet Registry delegation files; snapshot **2026-12-24** (180,566 IPv4 + 70,139 IPv6 prefixes, ~3.8 MiB)
  - Country scans use **IPv4 by default**; enable **Include IPv6 ranges** in the app or `--include-ipv6` in the CLI to add IPv6 prefixes too
  - Ranges reflect official RIR delegation / registration data, not street-level geolocation
- **CLI**
  - `--country <COUNTRY>` — ISO code or English name, repeatable and comma-separated: `--country IR`, `--country ir,de`, `--country "South Korea"`; aliases such as `USA`, `UK`, `UAE` and `Turkey` are accepted
  - `--include-ipv6` — add the country's IPv6 prefixes to the scan
  - `--list-countries` — print all bundled countries with IPv4 / IPv6 prefix counts
  - Country ranges are merged with any `--cidr` and `--file` inputs; the banner shows the selected countries and entries
- **Desktop + Android app**
  - New **TARGETS** source selector with three modes: **Cloudflare** (default official IPv4 ranges), **Country** and **Custom list**
  - Searchable country picker (filter by name or ISO code) showing the country's IPv4 / IPv6 prefix counts, plus an **Include IPv6 ranges** checkbox
  - The scan detail line shows which source was scanned; empty state reflects the selected source
  - Android keeps the compact single-column layout and works fully offline for country scans
- **Maintenance**
  - `scripts/update-country-ranges.py` refreshes `data/countries/`, the CC0 license text and the generated `src/country_data.rs` table from the latest upstream dataset
  - New `src/countries.rs` module (lookup by code/name/alias, range resolution, tests) shared by CLI and GUI
  - Version bumped to `1.2.0` across manifests, lockfiles, installer, build script, workflows and docs

### Release assets

| Platform | Asset | Description |
|---|---|---|
| Windows | `IPScanner-1.2.0-installer-windows-x64.exe` | Recommended installer (per-user, shortcuts, uninstall entry) |
| Windows | `IPScanner-1.2.0-gui-windows-x64.zip` | Portable desktop app with docs |
| Windows | `IPScanner-1.2.0-portable-windows-x64.zip` | GUI + CLI + Cloudflare range files |
| Windows | `IPScanner-1.2.0-cli-windows-x64.exe` | Command-line scanner |
| Linux | `IPScanner-1.2.0-gui-linux-x64.tar.gz` | Portable desktop app with docs and ranges |
| Linux | `IPScanner-1.2.0-cli-linux-x64` / `-cli-linux-arm64` / `-cli-linux-armv7` | Command-line scanner |
| macOS | `IPScanner-1.2.0-gui-macos-intel.zip` / `-gui-macos-apple-silicon.zip` | `IP Scanner.app` bundle |
| macOS | `IPScanner-1.2.0-cli-macos-intel` / `-cli-macos-apple-silicon` | Command-line scanner |
| Android | `IPScanner-1.2.0-android-universal.apk` | Universal APK (`arm64-v8a` + `armeabi-v7a`) |
| Android | `IPScanner-1.2.0-android-arm64-v8a.apk` / `-android-armeabi-v7a.apk` | Per-ABI APKs |
| All | `SHA256SUMS.txt` | SHA-256 checksums for all assets |

### Notes

- Country ranges are RIR delegation / registration data. CDN and anycast networks may be registered in one country while answering from another (for example Cloudflare ranges are registered in the US).
- Windows binaries are still not code-signed, so SmartScreen may ask you to confirm with **More info → Run anyway**.
- macOS builds are ad-hoc signed, not notarized: right-click → **Open**, or run `xattr -dr com.apple.quarantine "IP Scanner.app"` on first launch.
- Linux GUI needs OpenGL / X11 or Wayland runtime libraries (`libgl1`, `libegl1`, `libxkbcommon0`, `libx11-6`, `libwayland-client0`); `Save TXT` / `Save JSON` use the XDG Desktop Portal.
- Android requires **Android 7.0+ (API 24+)** and allows installing unknown apps (sideloading).
- If no Android keystore secrets are configured, CI signs APKs with an ephemeral key; uninstall older builds before installing a newer one.

---

## v1.1.0

**IP Scanner goes cross-platform.** Version 1.1.0 brings the same direct-to-IP probing engine to **Linux**, **macOS** and **Android**, alongside an updated Windows build. Every artifact is built automatically on clean GitHub Actions runners and published with `SHA256SUMS.txt`.

### Highlights

- **Linux support**
  - Desktop GUI (`x64`) packaged as a portable `.tar.gz` with `ip-scanner`, docs and Cloudflare ranges
  - CLI binaries for `x64`, `arm64` and `armv7`
- **macOS support**
  - Desktop GUI as `IP Scanner.app` bundles for **Intel** and **Apple Silicon** (ad-hoc signed, zipped)
  - CLI binaries for Intel and Apple Silicon
- **Android app**
  - Native APK built from the same Rust `egui` / `eframe` UI using the compact single-column layout
  - `arm64-v8a` and `armeabi-v7a` ABIs plus a universal APK
  - System clipboard via JNI (`Copy all`) and TXT / JSON export to the app's storage directory
  - Release signing through `ANDROID_KEYSTORE_BASE64` / `ANDROID_KEYSTORE_PASSWORD` secrets, with an automatic ephemeral CI key when secrets are not set
- **Responsive compact GUI**
  - The desktop window now adapts below 880 px width into the same single-column stacked layout used on Android, so the app stays usable on small screens and tiled windows
- **Shared UI refactor**
  - The GUI is now a library (`ip_scanner_gui`) shared by the Windows/Linux/macOS desktop binaries and the Android `android_main` entry point, with platform-native font fallbacks (Segoe UI on Windows, Arial/Courier New on macOS, DejaVu/Liberation/Noto on Linux, Roboto on Android)
- **New build and release automation**
  - `build-cli.yml`, `build-gui.yml` and `build-android.yml` reusable workflows called by a tag-driven `release.yml`
  - Matrix CI across Linux, Windows and macOS
  - Automatic collection of all platform artifacts, `SHA256SUMS.txt` generation and GitHub Release publishing

### Release assets

| Platform | Asset | Description |
|---|---|---|
| Windows | `IPScanner-1.1.0-installer-windows-x64.exe` | Recommended installer (per-user, shortcuts, uninstall entry) |
| Windows | `IPScanner-1.1.0-gui-windows-x64.zip` | Portable desktop app with docs |
| Windows | `IPScanner-1.1.0-portable-windows-x64.zip` | GUI + CLI + Cloudflare range files |
| Windows | `IPScanner-1.1.0-cli-windows-x64.exe` | Command-line scanner |
| Linux | `IPScanner-1.1.0-gui-linux-x64.tar.gz` | Portable desktop app with docs and ranges |
| Linux | `IPScanner-1.1.0-cli-linux-x64` / `-linux-arm64` / `-linux-armv7` | Command-line scanner |
| macOS | `IPScanner-1.1.0-gui-macos-intel.zip` / `-gui-macos-apple-silicon.zip` | `IP Scanner.app` bundle |
| macOS | `IPScanner-1.1.0-cli-macos-intel` / `-cli-macos-apple-silicon` | Command-line scanner |
| Android | `IPScanner-1.1.0-android-universal.apk` | Universal APK (`arm64-v8a` + `armeabi-v7a`) |
| Android | `IPScanner-1.1.0-android-arm64-v8a.apk` / `-android-armeabi-v7a.apk` | Per-ABI APKs |
| All | `SHA256SUMS.txt` | SHA-256 checksums for all assets |

### Notes

- Windows binaries are still not code-signed, so SmartScreen may ask you to confirm with **More info → Run anyway**.
- macOS builds are ad-hoc signed, not notarized: right-click → **Open**, or run `xattr -dr com.apple.quarantine "IP Scanner.app"` on first launch.
- Linux GUI needs OpenGL / X11 or Wayland runtime libraries (`libgl1`, `libegl1`, `libxkbcommon0`, `libx11-6`, `libwayland-client0`); `Save TXT` / `Save JSON` use the XDG Desktop Portal.
- Android requires **Android 7.0+ (API 24+)** and allows installing unknown apps (sideloading).
- If no Android keystore secrets are configured, CI signs APKs with an ephemeral key; uninstall older builds before installing a newer one.

---

## v1.0.0

First public release of **IP Scanner** — a Windows tool written in Rust that finds clean / white IPs that stay reachable on filtered and national-internet connections.

### Highlights

- **Direct-to-IP probing engine**: TCP connect, TLS handshake with a custom SNI and certificate verification (`rustls` + `webpki-roots`), then an HTTPS `GET` with an explicit `Host` header and path. No DNS lookups at all, so DNS poisoning cannot affect results
- **Three probe modes**: `http` (full check with optional expected response text), `tls` (TCP + TLS with SNI) and `tcp` (reachability only) for heavy filtering and national-internet conditions
- **Presets and custom targets**: Cloudflare (`/cdn-cgi/trace`, requires `colo=`), Google (`/generate_204`) and any custom domain with your own SNI / Host / path / expected text
- **Polished desktop app** (Rust + `egui` / `eframe`, no WebView2): custom dark theme with Segoe UI and Consolas, card-based layout, segmented preset and mode selectors, live progress bar, *Working / Failed / Speed / Elapsed* stat cards, per-stage failure breakdown, color-coded latency, HTTP status badges, `colo` / `server` chips, radar empty-state animation, and Start / Stop always available in the header
- **Results workflow**: working IPs appear live, fastest first; copy all addresses, save as TXT (`ip:port` lines) or full JSON, reset, and stop a scan while keeping everything found so far
- **Single-file Windows installer**: embeds the GUI, installs per-user to `%LOCALAPPDATA%\Programs\IP Scanner` with no Administrator prompt, creates Start Menu and optional Desktop shortcuts, registers under *Settings → Apps*, and uninstalls cleanly (including registry and shortcut removal). Silent mode and flags: `--silent`, `--dir`, `--no-shortcuts`, `--no-registry`, `--no-launch`, `--uninstall`
- **Scriptable CLI**: IP / CIDR / file inputs, random distinct sampling or sequential scans, multi-port probing, configurable concurrency and timeout, TXT and JSON output, verbose failure reasons
- **Cloudflare range files** for IPv4 and IPv6 included in `ranges/`
- **Tests, CI and release automation**: unit tests for parsing, selection and probing; GitHub Actions CI and a release workflow that builds every asset and publishes `SHA256SUMS.txt`

### Release assets

| Asset | Description |
|---|---|
| `IPScanner-1.0.0-installer-windows-x64.exe` | Recommended installer (per-user, shortcuts, uninstall entry) |
| `IPScanner-1.0.0-gui-windows-x64.zip` | Portable desktop app with docs |
| `IPScanner-1.0.0-portable-windows-x64.zip` | GUI + CLI + Cloudflare range files |
| `IPScanner-1.0.0-cli-windows-x64.exe` | Command-line scanner |
| `SHA256SUMS.txt` | SHA-256 checksums for all assets |

### Notes

- Windows 10/11 x64 only in this release.
- The binaries are not code-signed, so Windows SmartScreen may ask you to confirm with **More info → Run anyway**.
