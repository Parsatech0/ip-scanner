<p align="center"><img src="logo/banner.png" alt="IP Scanner" width="100%"></p>

<p align="center">
  <strong>Find the IPs that actually work from your own network.</strong><br>
  One scanning engine. Everywhere you need it: Windows, Linux, macOS and Android — desktop app, installer, mobile APK and a scriptable CLI.
</p>

<p align="center">
  <a href="README.fa.md">فارسی</a> ·
  <a href="https://github.com/Parsatech0/ip-scanner/releases/latest">Download</a> ·
  <a href="https://github.com/Parsatech0/ip-scanner/issues">Report an issue</a>
</p>

<p align="center">
  <a href="https://github.com/Parsatech0/ip-scanner/stargazers"><img alt="GitHub Stars" src="https://img.shields.io/github/stars/Parsatech0/ip-scanner?style=flat-square&logo=github&color=f5c542"></a>
  <a href="https://github.com/Parsatech0/ip-scanner/releases"><img alt="Total Downloads" src="https://img.shields.io/github/downloads/Parsatech0/ip-scanner/total?style=flat-square&logo=github&color=25b99a"></a>
  <a href="https://github.com/Parsatech0/ip-scanner/forks"><img alt="GitHub Forks" src="https://img.shields.io/github/forks/Parsatech0/ip-scanner?style=flat-square&logo=github&color=5f76e8"></a>
  <a href="https://github.com/Parsatech0/ip-scanner/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/Parsatech0/ip-scanner?style=flat-square"></a>
  <a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-5f76e8?style=flat-square"></a>
</p>

---

IP Scanner is a cross-platform tool written in Rust for finding **clean / white IPs** — addresses that stay reachable on filtered, throttled, or national-internet networks. Instead of trusting DNS, it connects **straight to each IP** and runs real TCP, TLS (with the SNI you choose) and HTTPS probes, so DNS poisoning or a broken resolver cannot hide a working address.

The result is a ranked, fastest-first list of IPs that passed the exact probe you configured, tested from **your** device on **your** network. The same engine powers the desktop app (Windows, Linux, macOS), the Windows installer, the Android APK, and the command-line scanner.

## What makes it useful

| Capability | What it gives you |
|---|---|
| **Direct-to-IP probing** | No DNS lookups at all — SNI and `Host` are set by hand, so DNS poisoning has no effect on results |
| **Three probe depths** | `tcp` (reachability), `tls` (handshake with SNI + certificate check) or `http` (full HTTPS request + response validation) |
| **Custom success rules** | Presets for Cloudflare and Google, or any domain with your own SNI, `Host`, path and expected response text |
| **Country IP source** | Choose any of 238 countries / territories in the app or with `--country IR`; its RIR-delegated ranges are embedded offline, IPv4 by default with optional IPv6, no downloads needed |
| **Real network truth** | Every result is measured from your own connection, so it reflects your ISP, region and the current wave of filtering |
| **Native desktop app** | Dark card-based UI with live progress, stat cards, failure breakdown, color-coded latency and one-click export — on Windows, Linux and macOS |
| **Android app** | The same UI as a native, compact single-column APK with clipboard copy and file export |
| **Polished installer** | Per-user Windows install to `%LOCALAPPDATA%\Programs\IP Scanner`, Start Menu / Desktop shortcuts, Apps & Features entry, clean uninstall |
| **Scriptable CLI** | Random or sequential sampling, CIDR ranges, multi-port scans, TXT / JSON output for automation — on Windows, Linux and macOS |

## Choose your interface

| Interface | Platforms | Best for |
|---|---|---|
| **Desktop GUI** | Windows x64 · Linux x64 · macOS (Intel + Apple Silicon) | Point-and-click scanning, live results, copy / save the winning IPs |
| **Android app** | Android 7.0+ (API 24+) · `arm64-v8a` + `armeabi-v7a` | Scanning from the phone that actually uses the filtered connection |
| **Windows installer** | Windows 10/11 x64 | One-click install with shortcuts, no admin rights, proper uninstall entry |
| **CLI** | Windows x64 · Linux x64 / arm64 / armv7 · macOS Intel + Apple Silicon | Automation, scripts, large range scans, JSON output for other tools |

## How a probe works

```mermaid
flowchart LR
    A["Targets: Cloudflare / country / IP / CIDR / file"] --> B["Pick IPs: random sample or sequential"]
    B --> C["TCP connect to ip:port"]
    C --> D["TLS handshake with SNI + certificate check"]
    D --> E["HTTPS GET with explicit Host + path"]
    E --> F{"2xx / 3xx and expected text?"}
    F -- yes --> G["Clean IP: ranked by latency"]
    F -- no --> H["Rejected: reason recorded per stage"]
```

Every `IP:PORT` goes through up to three real stages:

1. **TCP connect** — is the port open, and how fast does it answer?
2. **TLS handshake** — does TLS succeed with the configured SNI, and is the certificate valid for that name?
3. **HTTPS request** — a `GET` with the chosen `Host` header and path; the response must be `2xx`/`3xx` (block pages such as `403`/`451` are rejected) and, when set, contain the expected text (for example `colo=` for Cloudflare).

## Core features

### IP sources

- **Cloudflare** — official IPv4 ranges built into the app (the default; same behavior as previous releases).
- **Google** — curated Google frontend IPv4 ranges verified against `www.google.com/generate_204` (26 CIDRs, 7,168 addresses, snapshot 2027-01-01) are embedded for the Google preset. Select **Google** in the app or run `ip-scanner --preset google --random --limit 500` — no ranges file or DNS lookup needed. Google anycast frontends rotate; add broader ranges in Custom list if needed.
- **Country** — choose a country in the GUI (**TARGETS → Country**) or on the CLI with `--country IR`, `--country ir,de` or `--country "South Korea"`. Country scans use the country's **IPv4** prefixes by default; tick **Include IPv6 ranges** in the app or pass `--include-ipv6` on the CLI to add IPv6. The prefixes delegated to each country by the five Regional Internet Registries are bundled inside the binary (238 countries / territories, snapshot 2026-12-24, from [ipverse/country-ip-blocks](https://github.com/ipverse/country-ip-blocks), CC0-1.0), so it works completely offline on Windows, Linux, macOS, Android and the CLI.
- **Custom list** — paste or load any IPs / CIDRs / `ip:port` lines (`Fill Cloudflare ranges`, `Fill Google ranges` and `Load file…` are available in the app). The app shows live parse feedback (entries, total IPs, inline ports, probe preset) and `ip:port` entries set the scan port automatically when **Ports** is left at `443`. CLI country ranges can be combined with `--cidr` and `--file`; `ip:port` entries in files and `--cidr` are accepted and their ports are used when `--ports` is omitted.
- `ip-scanner --list-countries` prints every bundled country with its IPv4 / IPv6 prefix counts.

### Probing engine

- Direct connections to each IP — zero DNS lookups during the scan.
- Certificate and hostname verification through `rustls` + `webpki-roots`.
- Probe modes: `http` (TCP + TLS + HTTPS + content check), `tls` (TCP + TLS with SNI), `tcp` (port reachability only).
- Presets: **Cloudflare** (`www.cloudflare.com`, `/cdn-cgi/trace`, must contain `colo=`), **Google** (`www.google.com`, `/generate_204`), **Custom** (your own domain). Choosing the Google preset in the app automatically switches the IP source to Google ranges (and vice versa) so Google IPs are not probed against Cloudflare ranges.
- **Proxy config import (optional):** give the scanner a VLESS / VMess / Trojan share link, Xray/V2Ray or sing-box JSON outbound, or Clash YAML proxy and it extracts SNI, Host, path, port and transport (TCP / TLS / WS / Reality) to find the best IPs for that exact config. WebSocket transports send the upgrade handshake and accept HTTP `101`.
- Override anything: `--sni`, `--host`, `--path`, `--expect`, `--no-expect`, `--mode`, `--ports`, `--websocket`.
- Multi-port scanning (`443,2053,8443`), configurable concurrency and per-stage timeout.
- Random **distinct** sampling from ranges or full sequential scans; large ranges are sampled instead of being expanded into memory.
- Failure reasons tracked per stage: TCP, TLS, HTTP, blocked status, missing expected text.

### Desktop app

- One shared UI written in Rust with `egui` / `eframe` (no WebView, no Electron, no extra runtime) for Windows, Linux and macOS.
- **IP source selector** with four modes: **Cloudflare** (built-in official ranges), **Google** (built-in Google frontend IPv4 ranges, auto-linked with the Google probe preset), **Country** (searchable list of 238 countries / territories with bundled offline IPv4 / IPv6 ranges and an **Include IPv6 ranges** toggle) and **Custom list** (input box for IPs / CIDRs / `ip:port`, **Fill Cloudflare ranges**, **Fill Google ranges**, **Load file…**, live parse summary and a warning when the selected probe preset does not match the list).
- **CONFIG (optional)** card: paste a share link / JSON / Clash YAML or load a file, then **Parse & apply** to fill SNI, Host, path, port, mode and WebSocket options automatically.
- Segmented preset and mode selectors, plus fields for SNI, Host, Path, expected text and a **WebSocket upgrade (accept HTTP 101)** checkbox.
- Options for ports, concurrency (1–256), timeout, random sampling and IP limit.
- Live progress bar, **Working / Failed / Speed / Elapsed** stat cards and a per-stage failure breakdown.
- Results table with color-coded total latency, HTTP status badges and `colo` / `server` chips; on narrow windows (and on Android) it collapses into a clean single-column card layout.
- **Start / Stop** always available in the header; results found before stopping are kept.
- **Copy all**, **Save TXT** (`ip:port` lines, fastest first) and **Save JSON** (full details per IP).
- Built-in custom dark theme with platform-native fonts and a radar empty-state animation.

### Android app

- Native APK built from the exact same Rust UI layer (`glow` renderer + soft-keyboard support), no browser or WebView.
- Always uses the compact single-column layout and keeps clear of the system bars.
- **Copy all** writes to the Android system clipboard through JNI.
- **Save TXT** / **Save JSON** write the results into the app's storage directory (`Android/data/com.parsatech0.ipscanner/files/`) so no storage permission is needed.
- **Country IP source**, Google ranges, custom-list parsing and the optional config import card work offline on Android too — the bundled ranges are compiled into the APK, so no download is needed (country scans use IPv4 only by default).
- Built for both `arm64-v8a` (modern phones) and `armeabi-v7a` (older devices); a universal APK bundles both.

### Installer (Windows)

- Single self-contained `.exe` that embeds the desktop app.
- Installs per-user (no Administrator prompt) to `%LOCALAPPDATA%\Programs\IP Scanner`.
- Creates Start Menu and optional Desktop shortcuts and registers under **Settings → Apps**.
- Uninstall removes the app folder, shortcuts and registry entry completely.
- Scriptable flags: `--silent`, `--dir <path>`, `--no-shortcuts`, `--no-registry`, `--no-launch`, `--uninstall`.

## Download version 1.3.0

Download the build you need from [GitHub Releases](https://github.com/Parsatech0/ip-scanner/releases/latest). The `v1.3.0` release workflow rebuilds every platform on clean GitHub Actions runners and publishes `SHA256SUMS.txt` alongside the binaries.

### Windows

| Package | Release asset | Notes |
|---|---|---|
| **Installer** | `IPScanner-1.3.0-installer-windows-x64.exe` | Recommended for desktop. Installs the app, shortcuts and uninstall entry |
| GUI zip | `IPScanner-1.3.0-gui-windows-x64.zip` | Portable folder with `IP Scanner.exe` and docs |
| Portable bundle | `IPScanner-1.3.0-portable-windows-x64.zip` | GUI + CLI + Cloudflare range files in one folder |
| CLI | `IPScanner-1.3.0-cli-windows-x64.exe` | Standalone command-line scanner |

### Linux

| Package | Release asset | Notes |
|---|---|---|
| CLI x64 | `IPScanner-1.3.0-cli-linux-x64` | Static-style glibc build for modern x86_64 distros |
| CLI arm64 | `IPScanner-1.3.0-cli-linux-arm64` | For ARM64 servers / SBCs / Raspberry Pi OS 64-bit |
| CLI armv7 | `IPScanner-1.3.0-cli-linux-armv7` | For 32-bit ARM boards |
| GUI x64 | `IPScanner-1.3.0-gui-linux-x64.tar.gz` | Portable folder with `ip-scanner`, docs and `ranges/` |

### macOS

| Package | Release asset | Notes |
|---|---|---|
| CLI Intel | `IPScanner-1.3.0-cli-macos-intel` | For Intel Macs (x86_64) |
| CLI Apple Silicon | `IPScanner-1.3.0-cli-macos-apple-silicon` | For M1 / M2 / M3 / M4 Macs (arm64) |
| GUI Intel | `IPScanner-1.3.0-gui-macos-intel.zip` | Zip containing `IP Scanner.app` (ad-hoc signed) |
| GUI Apple Silicon | `IPScanner-1.3.0-gui-macos-apple-silicon.zip` | Zip containing `IP Scanner.app` (ad-hoc signed) |

### Android

| Package | Release asset | Notes |
|---|---|---|
| **Universal APK** | `IPScanner-1.3.0-android-universal.apk` | Recommended — includes both ARM ABIs |
| APK arm64-v8a | `IPScanner-1.3.0-android-arm64-v8a.apk` | Smaller download for modern 64-bit phones |
| APK armeabi-v7a | `IPScanner-1.3.0-android-armeabi-v7a.apk` | For older 32-bit Android devices |

### Checksums

| File | Contents |
|---|---|
| `SHA256SUMS.txt` | SHA-256 checksum of every asset in the release |

Verify a download in PowerShell, Linux/macOS shell, or on Android with `sha256sum` from Termux:

```powershell
# Windows PowerShell
Get-FileHash .\IPScanner-1.3.0-installer-windows-x64.exe -Algorithm SHA256
```

```bash
# Linux / macOS
sha256sum -c SHA256SUMS.txt --ignore-missing
```

> **Windows SmartScreen note:** the binaries are not code-signed, so Windows may show *"Windows protected your PC"*. Choose **More info → Run anyway**. This is expected for an unsigned open-source build.
>
> **macOS Gatekeeper note:** the app is ad-hoc signed, not notarized. If macOS blocks the first launch, right-click the app → **Open**, or run `xattr -dr com.apple.quarantine "IP Scanner.app"`.
>
> **Android signing note:** release APKs are signed automatically by CI. If the repository's optional keystore secrets (`ANDROID_KEYSTORE_BASE64`, `ANDROID_KEYSTORE_PASSWORD`) are not configured, CI signs with an ephemeral key, so you may need to uninstall the previous version before installing a newer one.

## Quick start

### Windows desktop app (recommended)

1. Run `IPScanner-1.3.0-installer-windows-x64.exe`, press **Install**, and launch **IP Scanner** from the Start Menu (or run `IP Scanner.exe` directly — installation is optional).
2. In **TARGETS**, pick the IP source: **Cloudflare**, **Google**, **Country** (search and select a country; IPv4 by default, tick **Include IPv6 ranges** to add IPv6) or **Custom list**.
3. Keep the **Cloudflare** preset, or pick **Google** / **Custom domain**. Picking Google automatically selects Google ranges; picking Custom list with your own IPs lets you type the matching SNI / Host / path.
4. Optional: in **CONFIG**, paste or load your proxy config and press **Parse & apply** to fill the probe settings for that config (it uses Cloudflare ranges by default).
5. Choose the probe mode: leave **HTTP** for the full check, or use **TLS** / **TCP** on heavily filtered or national-internet connections.
6. Adjust ports, concurrency, timeout, random sampling and the IP limit if needed.
7. Press **Start scan** in the header. Working IPs appear in the results the moment they are found, fastest first.
8. Use **Copy all**, **Save TXT** or **Save JSON** to take the results with you.

### Linux desktop app

Install the usual desktop runtime libraries once, then run the binary inside the extracted folder:

```bash
# Debian / Ubuntu
sudo apt-get install -y libgl1 libegl1 libxkbcommon0 libx11-6 libwayland-client0 libglib2.0-0

# Fedora
sudo dnf install -y mesa-libGL mesa-libEGL libxkbcommon libX11 wayland-libs-client glib2

tar -xzf IPScanner-1.3.0-gui-linux-x64.tar.gz
cd IPScanner-1.3.0-gui-linux-x64
chmod +x ip-scanner
./ip-scanner
```

`Save TXT` / `Save JSON` use the system file dialog through XDG Desktop Portal (`xdg-desktop-portal` + a portal backend such as `xdg-desktop-portal-gtk`). On minimal WMs install those, or use the CLI with `--output`.

### macOS desktop app

```bash
# Choose the zip that matches your Mac
unzip IPScanner-1.3.0-gui-macos-apple-silicon.zip
cd IPScanner-1.3.0-gui-macos-apple-silicon   # or ...-gui-macos-intel
xattr -dr com.apple.quarantine "IP Scanner.app"
open "IP Scanner.app"
```

You can copy `IP Scanner.app` into `/Applications`. If you prefer the terminal, the CLI binaries run directly after `chmod +x` and the same quarantine removal (`xattr -d com.apple.quarantine IPScanner-1.3.0-cli-macos-apple-silicon`).

### Android app

1. Download `IPScanner-1.3.0-android-universal.apk` (or the per-ABI APK for your phone) to your device.
2. Open it with your file manager and allow **Install unknown apps** for that file manager or browser when asked.
3. Launch **IP Scanner** from the app drawer, choose an IP source (**Cloudflare**, **Google**, **Country** or **Custom list**), a preset and a probe mode, and tap **Start scan**. You can also paste a proxy config in **CONFIG** and apply it before scanning.
4. Use **Copy all** for the clipboard, or **Save TXT** / **Save JSON** and pick the files up from `Android/data/com.parsatech0.ipscanner/files/` (for example through the Files app or `adb pull`).

### CLI

Use the binary name for your platform below (`.exe` on Windows, no extension on Linux/macOS):

```bash
# 1) Clean IPs from a country: bundled offline ranges (Iran, random 1000)
./IPScanner-1.3.0-cli-linux-x64 --country IR --random --limit 1000 --output clean-ips.txt

# 2) Several countries by code or name
./IPScanner-1.3.0-cli-linux-x64 --country ir,de --random --limit 500 --ports 443,2053

# 3) List every bundled country with its prefix counts
./IPScanner-1.3.0-cli-linux-x64 --list-countries

# 4) Clean Cloudflare IPs: built-in official IPv4 ranges
./IPScanner-1.3.0-cli-linux-x64 --preset cloudflare --random --limit 1000 --output clean-ips.txt

# 5) Clean Google IPs: built-in Google frontend IPv4 ranges
./IPScanner-1.3.0-cli-linux-x64 --preset google --random --limit 500 --output clean-google.txt

# 6) Best IPs for a proxy config (VLESS / VMess / Trojan link, JSON or Clash YAML)
./IPScanner-1.3.0-cli-linux-x64 --config my-config.txt --random --limit 1000 --output clean-ips.txt

# 7) Scan a saved ip:port list (inline ports are used automatically)
./IPScanner-1.3.0-cli-linux-x64 --preset cloudflare --file clean-ips.txt --limit 50

# 8) Scan a whole /24 sequentially
./IPScanner-1.3.0-cli-linux-x64 --cidr 104.16.0.0/24

# 9) Several ranges and ports at once (country ranges can be mixed with --cidr / --file)
./IPScanner-1.3.0-cli-linux-x64 --country IR --cidr 104.16.0.0/24 --ports 443,2053,8443 --concurrency 96

# 10) Your own domain behind Cloudflare
./IPScanner-1.3.0-cli-linux-x64 --country DE --random --limit 500 --preset generic --sni vpn.example.com

# 11) National internet / heavy filtering: only check who answers at all
./IPScanner-1.3.0-cli-linux-x64 --cidr 1.1.1.1,8.8.8.8 --mode tcp

# 12) Full JSON details for further processing
./IPScanner-1.3.0-cli-linux-x64 --preset cloudflare --random --limit 2000 --output results.json
```

On Windows use `.\IPScanner-1.3.0-cli-windows-x64.exe` instead. On Linux/macOS run `chmod +x` on the CLI file and on macOS remove the quarantine attribute once.

> The `ranges/` folder contains optional extra range files (`cloudflare-v4.txt`, `cloudflare-v6.txt`, `google-v4.txt`) and can be passed with `--file`. Cloudflare and Google IPv4 ranges are also built into the binary.

Sample output:

```text
[OK] 104.16.132.229:443  total=58ms  tcp=12ms  tls=30ms  http=16ms  status=200  colo=FRA  server=cloudflare
...
Scan finished
  probes   : 1,000 scanned  |  37 ok  |  963 failed
  failures : tcp=310  tls=410  http=120  status=95  expect=28
  elapsed  : 41.2s  (24 probes/s)
```

### CLI options

| Option | Default | Description |
|---|---|---|
| `--cidr <IP/CIDR>` | — | IPs or ranges; repeatable or comma-separated: `104.16.0.0/24,1.2.3.4` |
| `-f, --file <FILE>` | — | Text file with one IP or CIDR per line; `#` comments and BOM allowed |
| `--country <COUNTRY>` | — | Scan the bundled IPv4 ranges of one or more countries (ISO code or name; repeatable and comma-separated): `IR`, `ir,de`, `"South Korea"`. Combines with `--cidr` / `--file` |
| `--include-ipv6` | off | Also include IPv6 prefixes for `--country` (country scans use IPv4 only by default) |
| `--list-countries` | — | Print every bundled country with its IPv4 / IPv6 prefix counts and exit |
| `--config <FILE_OR_TEXT>` | — | Parse a VLESS / VMess / Trojan share link, Xray/V2Ray/sing-box JSON or Clash YAML; fills SNI / Host / path / port / mode and scans built-in Cloudflare ranges when no other target is given |
| `--preset <cloudflare\|google\|generic>` | `cloudflare` | Probe preset. With no target flags, `cloudflare` and `google` scan their built-in IPv4 ranges; `generic` needs a target |
| `--sni <DOMAIN>` | from preset/config | SNI in TLS and the default `Host` |
| `--host <HOST>` | same as SNI | `Host` header for the HTTP request |
| `--path <PATH>` | from preset/config | HTTP request path (must start with `/`) |
| `--expect <TEXT>` | from preset | Text that must appear in the response body (overrides the preset) |
| `--no-expect` | off | Disable the text check; accept any `2xx`/`3xx` response |
| `--mode <tcp\|tls\|http>` | `http` or config | Probe depth |
| `--websocket` | auto for WS configs | Send `Upgrade: websocket` headers and accept HTTP `101` |
| `--ports <LIST>` | `443` / inline / config | Comma-separated ports: `443,2053,8443`. When omitted, inline `ip:port` entries or the config port are used |
| `--concurrency <N>` | `64` | Number of in-flight probes |
| `--timeout-ms <MS>` | `3000` | Timeout for each stage (TCP / TLS / HTTP) |
| `--limit <N>` | — | Maximum number of IPs to scan (random mode without a limit defaults to 1000) |
| `--random` | off | Pick distinct random IPs from the ranges instead of scanning sequentially |
| `-o, --output <FILE>` | — | Save working results (`.json` = full details, anything else = `ip:port` lines) |
| `-v, --verbose` | off | Print failed IPs with the failure reason |
| `--no-progress` | off | Hide the progress bar (good for logs and automation) |

> **Windows PowerShell 5 tip:** empty arguments such as `--expect ""` may be dropped. Use `--no-expect` instead.

## Country IP source

Selecting a country never touches the network and never downloads a list:

- **In the app (desktop + Android):** open **TARGETS**, choose the **Country** source, search by name or ISO code and pick a country from the list. Country scans use IPv4 prefixes by default; tick **Include IPv6 ranges** to include IPv6 too.
- **On the CLI:** pass `--country IR`, `--country ir,de` or a full name such as `--country "South Korea"` (repeatable or comma-separated). Add `--include-ipv6` to include the country's IPv6 prefixes as well; `--list-countries` shows all supported countries and their prefix counts.
- **Mixing sources:** country ranges are merged with any `--cidr` values and `--file` entries in the CLI. In the app, the source selector picks one mode: **Cloudflare**, **Country** or **Custom list**.
- **Why IPv4 by default:** IPv6 delegation blocks are astronomically larger than IPv4 blocks, so random sampling over both families would almost only pick IPv6 addresses. Scanning IPv4 by default keeps country scans predictable and useful on filtered networks.

**Data:** the bundled prefixes come from [ipverse/country-ip-blocks](https://github.com/ipverse/country-ip-blocks) (CC0-1.0), aggregated from the five Regional Internet Registry delegation files: 238 countries / territories, 180,566 IPv4 + 70,139 IPv6 prefixes (~3.8 MiB), snapshot **2026-12-24**, compiled into every binary from `data/countries/` via `src/country_data.rs`. These lists show where blocks are officially **delegated/registered**, not street-level geolocation — CDN and anycast networks may be registered in one country while serving from many (for example Cloudflare ranges are registered in the US). Refresh the bundled data with:

```bash
python scripts/update-country-ranges.py
```

The script downloads the latest upstream release, rewrites `data/countries/` and `src/country_data.rs`, and records the snapshot date and CC0 license file.

## Google preset and ranges

- **App:** pick **Google** under **TARGETS** or **PROBE** — both switch automatically so the Google probe runs against Google frontend ranges instead of Cloudflare ranges. The same ranges are available with **Fill Google ranges** in Custom list.
- **CLI:** `ip-scanner --preset google --random --limit 500 --output clean-google.txt` uses the built-in Google ranges when no `--cidr` / `--file` / `--country` is given. Explicit targets still override the built-in list.
- Google's anycast frontends change more often than Cloudflare's. The bundled list is a curated snapshot (26 CIDRs, 7,168 IPv4 addresses verified against `www.google.com/generate_204` on 2027-01-01). If your region rotates to other prefixes, add them in Custom list, edit `ranges/google-v4.txt` or supply your own ranges file.

## Proxy config import (optional)

Give the scanner the config you actually use and it extracts the probe settings to find working IPs for that config:

| Input | Examples |
|---|---|
| Share links | `vless://…`, `vmess://…` (base64 JSON), `trojan://…` |
| Xray / V2Ray JSON | `outbounds` with a `vless` / `vmess` / `trojan` outbound and `streamSettings` |
| sing-box JSON | outbound with `type`, `server`, `server_port`, `tls`, `transport` |
| Clash / Clash.Meta YAML | `proxies:` list, including `ws-opts`, `tls`, `servername`, `reality-opts` or a single proxy snippet |

- **CLI:** `ip-scanner --config my-config.txt --random --limit 1000 --output clean-ips.txt` (or pass the share link / JSON / YAML directly as `--config`). The config supplies SNI, Host, path, port and mode; explicit flags such as `--sni` / `--mode` / `--ports` still win. With no target flags it scans the built-in Cloudflare ranges, which is the usual case for CDN-fronted configs. Use `--preset google` or `--file` / `--cidr` for other targets.
- **App:** paste the config in the **CONFIG (optional)** card or use **Load file…**, then press **Parse & apply**. It switches the probe to **Custom**, fills SNI / Host / path / port / mode and turns on WebSocket upgrade when needed. Check or change the IP source under **TARGETS** (Cloudflare is the usual choice for CDN-fronted configs).
- **Transport handling:** WebSocket (`ws` / `httpupgrade`) configs get an HTTP Upgrade handshake and accept HTTP `101`; plain TLS/TCP configs use TLS mode; Reality configs verify TCP + TLS handshake/certificate only; non-TLS configs fall back to TCP reachability. gRPC / HTTP/2 / xhttp configs fall back to TLS verification because the full transport is not implemented. The scanner never contacts the server named in the config — it only scans candidate IPs with the extracted parameters.

## National internet and "white IP" scenario

During national-internet periods or heavy filtering waves, most of the internet is unreachable and only some IPs, ports or SNIs pass through. This is the workflow the scanner was built for:

1. **Run it on the same network you want to use** — the same device (or at least the same phone/computer and ISP you will connect from). That is why the Android build exists: scan from the phone that will actually use the clean IP.
2. Provide candidate ranges or a list of known IPs (for example CDN ranges).
3. Match the probe mode to your goal:
   - Want to know which IPs are "alive" at all? → `--mode tcp`
   - Need TLS with a specific SNI (for example a whitelisted domain)? → `--mode tls --sni <domain>`
   - Need the real service to answer a full HTTPS request? → `--mode http` with the right `--sni` / `--host` / `--path` / `--expect`
4. Save the output to a file and use the working IPs in your client or config.

Because the scanner never depends on DNS, a poisoned or broken resolver cannot stop it from finding healthy addresses. Remember that "clean" is relative: an IP may pass for one SNI, port or service and fail for another — which is exactly why `--sni`, `--ports` and `--mode` are configurable.

## Build from source

### Requirements

- Rust stable (MSVC toolchain on Windows, default toolchains on Linux/macOS)
- Windows: MSVC Build Tools (C++ workload) for linking; no Node.js, no WebView2
- Linux GUI: `pkg-config`, OpenGL (`libgl1-mesa-dev`, `libegl1-mesa-dev`), X11/XCB, `libxkbcommon-dev`, `libwayland-dev`, `libxcursor-dev`, `libxrandr-dev`, `libxi-dev`
- macOS: Xcode Command Line Tools
- Android: Android SDK (platform 35, build-tools 35.0.0), Android NDK 27, JDK 17, Rust targets `aarch64-linux-android` + `armv7-linux-androideabi`, and `cargo-apk`

### Test and build

```bash
cd ip-scanner
cargo test --release

# CLI (any desktop OS)
cargo build --release

# Desktop GUI (needs the Linux dev packages on Linux)
cargo build --release --manifest-path gui/Cargo.toml --bin ip-scanner

# Windows installer (after copying the GUI to dist/IP Scanner.exe)
cargo build --release --manifest-path gui/Cargo.toml --bin ip-scanner-setup
```

Outputs: `target/release/ip-scanner` (CLI), `gui/target/release/ip-scanner` (GUI), then the installer at `gui/target/release/ip-scanner-setup.exe`.

On Windows the one-step script builds everything and copies the results into `dist\`:

```powershell
powershell -ExecutionPolicy Bypass -File build.ps1
```

The same script updates `dist\` with the CLI, GUI and versioned installer. On macOS and Linux `build.ps1` is not used — build the CLI and GUI with Cargo as shown above and wrap the GUI binary in an `.app` bundle on macOS if you want one locally.

### Build the Android APK

```bash
rustup target add aarch64-linux-android armv7-linux-androideabi
cargo install --git https://github.com/rust-mobile/cargo-apk.git --rev c34e8364b40c5929fef9bfe29b927f741f648734 cargo-apk

# Point these at your SDK / NDK / JDK
export ANDROID_HOME="$HOME/Android/Sdk"
export ANDROID_NDK_HOME="$ANDROID_HOME/ndk/27.2.12479018"
export JAVA_HOME=/usr/lib/jvm/java-17-openjdk-amd64

cd gui
cargo apk build --release --lib                         # universal (both ABIs)
cargo apk build --release --lib --target aarch64-linux-android   # arm64-v8a only
cargo apk build --release --lib --target armv7-linux-androideabi # armeabi-v7a only
```

Signed APKs are written to `gui/target/release/apk/ip-scanner.apk`. For release signing, set `CARGO_APK_RELEASE_KEYSTORE` and `CARGO_APK_RELEASE_KEYSTORE_PASSWORD` (or let CI generate a key).

> If Cargo cannot reach crates.io from behind a proxy, set `HTTP_PROXY` / `HTTPS_PROXY` (and `CARGO_HTTP_MULTIPLEXING=false` if HTTP/2 resets) before building.

## Release automation

| Workflow | Responsibility |
|---|---|
| [`ci.yml`](.github/workflows/ci.yml) | Tests the engine/CLI and checks the desktop GUI + installer on Linux, Windows and macOS for every push and pull request |
| [`build-cli.yml`](.github/workflows/build-cli.yml) | Reusable workflow: builds CLI binaries for Linux x64 / arm64 / armv7, macOS Intel / Apple Silicon and Windows x64 |
| [`build-gui.yml`](.github/workflows/build-gui.yml) | Reusable workflow: builds the desktop GUI for Linux, macOS (Intel + Apple Silicon app bundles) and Windows, plus the Windows installer and portable bundles |
| [`build-android.yml`](.github/workflows/build-android.yml) | Reusable workflow: builds and signs universal, `arm64-v8a` and `armeabi-v7a` APKs with the Android SDK/NDK |
| [`release.yml`](.github/workflows/release.yml) | Triggered by `v*` tags (or manually): calls the three build workflows, collects every artifact, generates `SHA256SUMS.txt` and publishes the GitHub Release |

Pushing a tag such as `v1.3.0` starts the release workflow. The individual build workflows can also be run manually from the Actions tab.

Android signing secrets (optional, repository **Settings → Secrets and variables → Actions**):

| Secret | Purpose |
|---|---|
| `ANDROID_KEYSTORE_BASE64` | Base64 of your release keystore (`.jks`) with a single key |
| `ANDROID_KEYSTORE_PASSWORD` | Store password (also used as the key password by `cargo-apk`) |

## Repository map

```text
src/                       CLI scanner and shared probing library
  main.rs                  CLI entry point, progress, summary and output
  lib.rs                   Library exports shared by CLI and GUI
  input.rs                 IP / CIDR / ip:port parsing and IP selection
  countries.rs             Country lookup, offline range resolution and --list-countries table
  country_data.rs          Generated table embedding data/countries/*.txt (do not edit)
  targets.rs               Built-in Cloudflare and Google IPv4 ranges
  config.rs                Proxy config parser (VLESS / VMess / Trojan links, JSON, Clash YAML)
  probe.rs                 TCP / TLS / HTTP(+WebSocket) probing engine
data/countries/            Bundled offline country IPv4 + IPv6 ranges (ipverse, CC0-1.0)
scripts/update-country-ranges.py  Refreshes data/countries/ and src/country_data.rs
ranges/                    Official Cloudflare IPv4/IPv6 and curated Google IPv4 ranges
gui/                       Shared GUI library + desktop app + installer + Android metadata
  src/app.rs               Shared egui UI (desktop and Android, responsive compact layout)
  src/lib.rs               Library / Android entry point (android_main)
  src/main.rs              Desktop entry point
  src/android.rs           Android glue: activity pointers, storage dir and JNI clipboard
  src/bin/setup.rs         Windows installer / uninstaller
  android-res/             Android launcher icons (mipmap-*)
  assets/icon.ico          App icon and Windows version resource
logo/                      Banner and logo artwork used in the docs
dist/                      Prebuilt Windows release binaries
build.ps1                  One-step Windows CLI + GUI + installer build
.github/workflows/         CI, reusable platform builds and release automation
```

## Security and responsible use

IP Scanner only performs standard TCP, TLS and HTTPS connection tests against the addresses you give it. It does not exploit, brute-force or modify anything. Scan only ranges and servers you are authorized to test, and respect the rules that apply to your network and jurisdiction. Tune concurrency down on weak connections so you do not disrupt your own line.

## Troubleshooting

- **No working IPs found:** try a longer timeout, another preset / SNI / path, more targets, or fewer concurrent probes. On heavy filtering, test `tls` or `tcp` mode first to confirm the path is reachable at all.
- **Cloudflare IPs work for Cloudflare but not for my service:** your domain must be behind Cloudflare, and the SNI must match your domain — use `--preset generic --sni your-domain.example` (or the Custom domain preset in the GUI), or import your config with `--config`.
- **Google preset found nothing:** make sure you are scanning the Google IP source, not Cloudflare ranges. In the app picking **Google** does this automatically; in the CLI run `--preset google` without `--cidr` / `--file` to use the built-in ranges, or pass `ranges/google-v4.txt`. Google frontends change over time, so add current ranges in Custom list if needed.
- **Custom list fails for all my IPs:** the selected probe preset must match the list. Cloudflare IPs need the Cloudflare preset, Google IPs need Google, and arbitrary IPs/domains need **Custom** with the right SNI / Host / path. The app warns when the preset does not match and shows live parse errors. Saved `ip:port` lines are accepted; inline ports are used when **Ports** / `--ports` is left at the default `443`.
- **Config import says it needs SNI:** the config's server is an IP address (or has no domain), so TLS SNI cannot be derived. Provide the domain with `--sni` in the CLI or type it in the app's **SNI** field.
- **The results change over time:** they will. Clean IPs depend on your ISP, region and the current filtering conditions; re-scan regularly.
- **The scan is slow or the connection drops:** lower concurrency (for example 16–32) and raise the timeout. Avoid scanning huge ranges sequentially on a weak line.
- **Large ranges are rejected:** ranges bigger than memory limits (over 1,000,000 IPs) require `--random --limit N`; IPv6 ranges (Cloudflare or countries with IPv6 enabled) are enormous and should always be sampled this way.
- **PowerShell removes `--expect ""`:** use `--no-expect` instead.
- **Country ranges don't match where an IP appears to be:** the bundled lists are RIR delegation / registration data, not street-level geolocation. Anycast and CDN ranges can be registered in one country while answering from another; use `--list-countries` or the app picker to see the exact country names and codes.
- **Country search shows nothing in the app:** clear the search or try the ISO code (`IR`, `DE`, `US`). A few aliases such as `USA`, `UK`, `UAE` and `Turkey` are accepted on the CLI.
- **Linux GUI does not start:** install the runtime libraries (`libgl1`, `libegl1`, `libxkbcommon0`, `libx11-6`, `libwayland-client0`) and make sure `chmod +x ip-scanner` was applied. The app needs either an X11 or Wayland session with OpenGL (Mesa software rendering also works).
- **Linux save dialog does not open:** install `xdg-desktop-portal` and a backend such as `xdg-desktop-portal-gtk`; or use the CLI's `--output`.
- **macOS says the app is damaged or cannot be opened:** remove the quarantine flag with `xattr -dr com.apple.quarantine "IP Scanner.app"`, or right-click → **Open**.
- **Android does not install the APK:** allow **Install unknown apps** for the app opening the APK; if you installed an earlier CI-signed build, uninstall it first. Use the universal APK if you are unsure which ABI your phone needs.
- **Android exports are hard to find:** `Save TXT` / `Save JSON` write to `Android/data/com.parsatech0.ipscanner/files/`; use the system Files app, a file manager with Android/data access, or `adb pull /sdcard/Android/data/com.parsatech0.ipscanner/files/`.
- **SmartScreen blocks the installer:** choose **More info → Run anyway**; the binaries are unsigned.
- **Antivirus flags the installer:** it is a self-extracting installer written in Rust that embeds the app and creates shortcuts — a common false positive for unsigned installers.

## Contributing

Issues and pull requests are welcome. Please include the app version, operating system (and Android version / ABI if relevant), interface (desktop GUI / Android / CLI / installer), the exact options used, and the relevant output — with any sensitive hostnames removed.

## License

IP Scanner is available under the [MIT License](LICENSE).
