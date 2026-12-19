# IP Scanner — Release Notes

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
