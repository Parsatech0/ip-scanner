<p align="center"><img src="logo/banner.png" alt="IP Scanner" width="100%"></p>

<p align="center">
  <strong>Find the IPs that actually work from your own network.</strong><br>
  One scanning engine. Three ways to use it: a polished desktop app, an installer, and a scriptable CLI.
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

IP Scanner is a Windows tool written in Rust for finding **clean / white IPs** — addresses that stay reachable on filtered, throttled, or national-internet networks. Instead of trusting DNS, it connects **straight to each IP** and runs real TCP, TLS (with the SNI you choose) and HTTPS probes, so DNS poisoning or a broken resolver cannot hide a working address.

The result is a ranked, fastest-first list of IPs that passed the exact probe you configured, tested from **your** machine on **your** network. The same engine powers the graphical desktop app, the single-file installer, and the command-line scanner.

## What makes it useful

| Capability | What it gives you |
|---|---|
| **Direct-to-IP probing** | No DNS lookups at all — SNI and `Host` are set by hand, so DNS poisoning has no effect on results |
| **Three probe depths** | `tcp` (reachability), `tls` (handshake with SNI + certificate check) or `http` (full HTTPS request + response validation) |
| **Custom success rules** | Presets for Cloudflare and Google, or any domain with your own SNI, `Host`, path and expected response text |
| **Real network truth** | Every result is measured from your own connection, so it reflects your ISP, region and the current wave of filtering |
| **Native desktop app** | Dark card-based UI with live progress, stat cards, failure breakdown, color-coded latency and one-click export |
| **Polished installer** | Per-user install to `%LOCALAPPDATA%\Programs\IP Scanner`, Start Menu / Desktop shortcuts, Apps & Features entry, clean uninstall |
| **Scriptable CLI** | Random or sequential sampling, CIDR ranges, multi-port scans, TXT / JSON output for automation |

## Choose your interface

| Interface | Platform | Best for |
|---|---|---|
| **Desktop GUI** | Windows 10/11 x64 | Point-and-click scanning, live results table, copy / save the winning IPs |
| **Installer** | Windows 10/11 x64 | One-click install with shortcuts, no admin rights, proper uninstall entry |
| **CLI** | Windows x64 | Automation, batch files, large range scans, JSON output for other tools |

## How a probe works

```mermaid
flowchart LR
    A["Targets: IP / CIDR / file"] --> B["Pick IPs: random sample or sequential"]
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

### Probing engine

- Direct connections to each IP — zero DNS lookups during the scan.
- Certificate and hostname verification through `rustls` + `webpki-roots`.
- Probe modes: `http` (TCP + TLS + HTTPS + content check), `tls` (TCP + TLS with SNI), `tcp` (port reachability only).
- Presets: **Cloudflare** (`www.cloudflare.com`, `/cdn-cgi/trace`, must contain `colo=`), **Google** (`www.google.com`, `/generate_204`), **Custom** (your own domain).
- Override anything: `--sni`, `--host`, `--path`, `--expect`, `--no-expect`.
- Multi-port scanning (`443,2053,8443`), configurable concurrency and per-stage timeout.
- Random **distinct** sampling from ranges or full sequential scans; large ranges are sampled instead of being expanded into memory.
- Failure reasons tracked per stage: TCP, TLS, HTTP, blocked status, missing expected text.

### Desktop app

- Input box for IPs / CIDRs (comma, space, newline separated, `#` comments) with quick-fill **Cloudflare ranges** and **Load file…**.
- Segmented preset and mode selectors, plus fields for SNI, Host, Path and expected text.
- Options for ports, concurrency (1–256), timeout, random sampling and IP limit.
- Live progress bar, **Working / Failed / Speed / Elapsed** stat cards and a per-stage failure breakdown.
- Sortable-by-latency results table with color-coded total latency, HTTP status badges and `colo` / `server` chips.
- **Start / Stop** always available in the header; results found before stopping are kept.
- **Copy all**, **Save TXT** (`ip:port` lines, fastest first) and **Save JSON** (full details per IP).
- Built-in custom dark theme with the Segoe UI / Consolas fonts and a radar empty-state animation.

### Installer

- Single self-contained `.exe` that embeds the desktop app.
- Installs per-user (no Administrator prompt) to `%LOCALAPPDATA%\Programs\IP Scanner`.
- Creates Start Menu and optional Desktop shortcuts and registers under **Settings → Apps**.
- Uninstall removes the app folder, shortcuts and registry entry completely.
- Scriptable flags: `--silent`, `--dir <path>`, `--no-shortcuts`, `--no-registry`, `--no-launch`, `--uninstall`.

## Download version 1.0.0

Download the build you need from [GitHub Releases](https://github.com/Parsatech0/ip-scanner/releases/latest). The `v1.0.0` release workflow builds everything on a clean Windows runner and publishes `SHA256SUMS.txt` alongside the binaries.

### Desktop app

| Package | Release asset | Notes |
|---|---|---|
| **Installer** | `IPScanner-1.0.0-installer-windows-x64.exe` | Recommended. Installs the app, shortcuts and uninstall entry |
| GUI zip | `IPScanner-1.0.0-gui-windows-x64.zip` | Portable folder with `IP Scanner.exe` and docs |
| Portable bundle | `IPScanner-1.0.0-portable-windows-x64.zip` | GUI + CLI + Cloudflare range files in one folder |

### CLI

| Platform | Release asset |
|---|---|
| Windows x64 | `IPScanner-1.0.0-cli-windows-x64.exe` |

### Checksums

| File | Contents |
|---|---|
| `SHA256SUMS.txt` | SHA-256 checksum of every asset in the release |

Verify a download in PowerShell:

```powershell
Get-FileHash .\IPScanner-1.0.0-installer-windows-x64.exe -Algorithm SHA256
```

> **SmartScreen note:** the binaries are not code-signed, so Windows may show *"Windows protected your PC"*. Choose **More info → Run anyway**. This is expected for an unsigned open-source build.

## Quick start

### Desktop app (recommended)

1. Run `IPScanner-1.0.0-installer-windows-x64.exe`, press **Install**, and launch **IP Scanner** from the Start Menu (or run `IP Scanner.exe` directly — installation is optional).
2. Keep the **Cloudflare** preset, or pick **Google** / **Custom domain**.
3. Choose the probe mode: leave **HTTP** for the full check, or use **TLS** / **TCP** on heavily filtered or national-internet connections.
4. Adjust ports, concurrency, timeout, random sampling and the IP limit if needed.
5. Press **Start scan** in the header. Working IPs appear in the table the moment they are found, fastest first.
6. Use **Copy all**, **Save TXT** or **Save JSON** to take the results with you.

### CLI

```powershell
# 1) Clean Cloudflare IPs: random sample from the official ranges
.\IPScanner-1.0.0-cli-windows-x64.exe --file ranges\cloudflare-v4.txt --random --limit 1000 --output clean-ips.txt

# 2) Scan a whole /24 sequentially
.\IPScanner-1.0.0-cli-windows-x64.exe --cidr 104.16.0.0/24

# 3) Several ranges and ports at once
.\IPScanner-1.0.0-cli-windows-x64.exe --cidr 104.16.0.0/24,172.64.0.0/24 --ports 443,2053,8443 --concurrency 96

# 4) Your own domain behind Cloudflare
.\IPScanner-1.0.0-cli-windows-x64.exe --cidr 104.16.0.0/13 --random --limit 500 --preset generic --sni vpn.example.com

# 5) National internet / heavy filtering: only check who answers at all
.\IPScanner-1.0.0-cli-windows-x64.exe --cidr 1.1.1.1,8.8.8.8 --mode tcp

# 6) Full JSON details for further processing
.\IPScanner-1.0.0-cli-windows-x64.exe --file ranges\cloudflare-v4.txt --random --limit 2000 --output results.json
```

> Keep the `ranges\` folder next to the CLI executable, or pass full paths.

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
| `--preset <cloudflare\|google\|generic>` | `cloudflare` | Probe preset |
| `--sni <DOMAIN>` | from preset | SNI in TLS and the default `Host` |
| `--host <HOST>` | same as SNI | `Host` header for the HTTP request |
| `--path <PATH>` | from preset | HTTP request path (must start with `/`) |
| `--expect <TEXT>` | from preset | Text that must appear in the response body (overrides the preset) |
| `--no-expect` | off | Disable the text check; accept any `2xx`/`3xx` response |
| `--mode <tcp\|tls\|http>` | `http` | Probe depth |
| `--ports <LIST>` | `443` | Comma-separated ports: `443,2053,8443` |
| `--concurrency <N>` | `64` | Number of in-flight probes |
| `--timeout-ms <MS>` | `3000` | Timeout for each stage (TCP / TLS / HTTP) |
| `--limit <N>` | — | Maximum number of IPs to scan (random mode without a limit defaults to 1000) |
| `--random` | off | Pick distinct random IPs from the ranges instead of scanning sequentially |
| `-o, --output <FILE>` | — | Save working results (`.json` = full details, anything else = `ip:port` lines) |
| `-v, --verbose` | off | Print failed IPs with the failure reason |
| `--no-progress` | off | Hide the progress bar (good for logs and automation) |

> **Windows PowerShell 5 tip:** empty arguments such as `--expect ""` may be dropped. Use `--no-expect` instead.

## National internet and "white IP" scenario

During national-internet periods or heavy filtering waves, most of the internet is unreachable and only some IPs, ports or SNIs pass through. This is the workflow the scanner was built for:

1. **Run it on the same network you want to use** — the same machine and ISP you will connect from.
2. Provide candidate ranges or a list of known IPs (for example CDN ranges).
3. Match the probe mode to your goal:
   - Want to know which IPs are "alive" at all? → `--mode tcp`
   - Need TLS with a specific SNI (for example a whitelisted domain)? → `--mode tls --sni <domain>`
   - Need the real service to answer a full HTTPS request? → `--mode http` with the right `--sni` / `--host` / `--path` / `--expect`
4. Save the output to a file and use the working IPs in your client or config.

Because the scanner never depends on DNS, a poisoned or broken resolver cannot stop it from finding healthy addresses. Remember that "clean" is relative: an IP may pass for one SNI, port or service and fail for another — which is exactly why `--sni`, `--ports` and `--mode` are configurable.

## Build from source

### Requirements

- Windows 10/11 x64
- Rust stable with the MSVC toolchain (`rustup default stable-msvc`)
- MSVC Build Tools (C++ workload) for linking
- No Node.js, no WebView2, no extra runtimes — the GUI is native Rust (`eframe` / `egui`)

### Test and build

```powershell
cd ip-scanner
cargo test --release
cargo build --release
```

Outputs: `target\release\ip-scanner.exe` (CLI) and `gui\target\release\ip-scanner.exe` (GUI), then the installer at `gui\target\release\ip-scanner-setup.exe`.

The one-step script builds everything and copies the results into `dist\`:

```powershell
powershell -ExecutionPolicy Bypass -File build.ps1
```

> If Cargo cannot reach crates.io from behind a proxy, set `HTTP_PROXY` / `HTTPS_PROXY` (and `CARGO_HTTP_MULTIPLEXING=false` if HTTP/2 resets) before building.

## Release automation

| Workflow | Responsibility |
|---|---|
| [`ci.yml`](.github/workflows/ci.yml) | Runs the test suite on every push and pull request |
| [`release.yml`](.github/workflows/release.yml) | Builds the CLI, GUI and installer, packages the release assets, generates `SHA256SUMS.txt` and publishes the **v1.0.0** GitHub Release |

Pushing the exact tag `v1.0.0` starts the release workflow. It can also be run manually from the Actions tab.

## Repository map

```text
src/                     CLI scanner and shared probing library
  main.rs                CLI entry point, progress, summary and output
  lib.rs                 Library exports shared by CLI and GUI
  input.rs               IP / CIDR / port parsing and IP selection
  probe.rs               TCP / TLS / HTTP probing engine
ranges/                  Official Cloudflare IPv4 and IPv6 ranges
gui/                     Desktop app (egui / eframe) and installer
  src/main.rs            GUI window, theme and scan worker
  src/bin/setup.rs       Installer / uninstaller
  assets/icon.ico        App icon and Windows version resource
logo/                    Banner and logo artwork used in the docs
dist/                    Prebuilt release binaries
build.ps1                One-step CLI + GUI + installer build
.github/workflows/       CI and release automation
```

## Security and responsible use

IP Scanner only performs standard TCP, TLS and HTTPS connection tests against the addresses you give it. It does not exploit, brute-force or modify anything. Scan only ranges and servers you are authorized to test, and respect the rules that apply to your network and jurisdiction. Tune concurrency down on weak connections so you do not disrupt your own line.

## Troubleshooting

- **No working IPs found:** try a longer timeout, another preset / SNI / path, more targets, or fewer concurrent probes. On heavy filtering, test `tls` or `tcp` mode first to confirm the path is reachable at all.
- **Cloudflare IPs work for Cloudflare but not for my service:** your domain must be behind Cloudflare, and the SNI must match your domain — use `--preset generic --sni your-domain.example` (or the Custom domain preset in the GUI).
- **The results change over time:** they will. Clean IPs depend on your ISP, region and the current filtering conditions; re-scan regularly.
- **The scan is slow or the connection drops:** lower concurrency (for example 16–32) and raise the timeout. Avoid scanning huge ranges sequentially on a weak line.
- **Large ranges are rejected:** ranges bigger than memory limits (over 1,000,000 IPs) require `--random --limit N`; IPv6 Cloudflare ranges are enormous and should always be sampled this way.
- **PowerShell removes `--expect ""`:** use `--no-expect` instead.
- **SmartScreen blocks the installer:** choose **More info → Run anyway**; the binaries are unsigned.
- **Antivirus flags the installer:** it is a self-extracting installer written in Rust that embeds the app and creates shortcuts — a common false positive for unsigned installers.

## Contributing

Issues and pull requests are welcome. Please include the app version, Windows version, interface (GUI / CLI / installer), the exact options used, and the relevant output — with any sensitive hostnames removed.

## License

IP Scanner is available under the [MIT License](LICENSE).
