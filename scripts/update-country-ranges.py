#!/usr/bin/env python3
"""Refresh the bundled per-country IP ranges and generated Rust table.

Data source: https://github.com/ipverse/country-ip-blocks (CC0-1.0), which publishes
aggregated IPv4 / IPv6 prefixes delegated to each country by the five RIRs. The lists
are refreshed daily upstream; this script writes one compact, comment-friendly file per
country into data/countries/ and regenerates src/country_data.rs so the scanner can embed
the data in every build (CLI, desktop GUI, Android) and work completely offline.

Usage:
    python scripts/update-country-ranges.py
    python scripts/update-country-ranges.py --source path/to/country-ip-blocks
    python scripts/update-country-ranges.py --snapshot 2026-12-24

Requires Python 3.9+ and network access only when --source is omitted.
"""

from __future__ import annotations

import argparse
import datetime as dt
import json
import pathlib
import sys
import tarfile
import tempfile
import urllib.request

DATASET_URL = (
    "https://github.com/ipverse/country-ip-blocks/releases/download/latest/"
    "country-ip-blocks.tar.gz"
)
LICENSE_URL = "https://raw.githubusercontent.com/ipverse/country-ip-blocks/master/LICENSE"

ROOT = pathlib.Path(__file__).resolve().parent.parent
DATA_DIR = ROOT / "data" / "countries"
RUST_FILE = ROOT / "src" / "country_data.rs"


def find_country_root(path: pathlib.Path) -> pathlib.Path:
    """Accept either the extracted archive root or the directory containing `country/`."""
    candidates = [path, path / "country-ip-blocks", path / "country"]
    for candidate in candidates:
        if (candidate / "country").is_dir():
            return candidate / "country"
        if candidate.is_dir() and any(
            (child / "aggregated.json").is_file() for child in candidate.iterdir() if child.is_dir()
        ):
            return candidate
    raise SystemExit(f"Could not find country folders under {path}")


def download_dataset() -> tempfile.TemporaryDirectory:
    temp = tempfile.TemporaryDirectory(prefix="country-ip-blocks-")
    archive = pathlib.Path(temp.name) / "country-ip-blocks.tar.gz"
    print(f"Downloading {DATASET_URL} ...")
    urllib.request.urlretrieve(DATASET_URL, archive)
    with tarfile.open(archive, "r:gz") as tar:
        tar.extractall(temp.name)
    return temp


def load_prefixes(path: pathlib.Path) -> list[str]:
    lines: list[str] = []
    if not path.is_file():
        return lines
    for raw in path.read_text(encoding="utf-8").splitlines():
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        lines.append(line)
    return lines


def sort_networks(prefixes: list[str]) -> list[tuple[object, str]]:
    """Validate with ipaddress and sort deterministically by address then prefix length."""
    import ipaddress

    nets = []
    seen = set()
    for prefix in prefixes:
        net = ipaddress.ip_network(prefix, strict=False)
        key = (net.version, int(net.network_address), net.prefixlen)
        if key in seen:
            continue
        seen.add(key)
        nets.append((key, str(net)))
    nets.sort(key=lambda item: item[0])
    return nets


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--source",
        type=pathlib.Path,
        help="Path to an extracted ipverse/country-ip-blocks checkout or archive root",
    )
    parser.add_argument(
        "--snapshot",
        default=dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%d"),
        help="Snapshot date recorded in the generated files (YYYY-MM-DD)",
    )
    args = parser.parse_args()

    temp = None
    try:
        if args.source:
            source_root = find_country_root(args.source.resolve())
        else:
            temp = download_dataset()
            source_root = find_country_root(pathlib.Path(temp.name))

        DATA_DIR.mkdir(parents=True, exist_ok=True)
        # Remove only old two-letter country files (keep LICENSE-CC0-1.0.txt if the
        # optional license refresh below cannot reach the network).
        for old in DATA_DIR.glob("*.txt"):
            if len(old.stem) == 2 and old.stem.isalpha():
                old.unlink()

        entries = []
        total_v4 = total_v6 = 0
        for folder in sorted(p for p in source_root.iterdir() if p.is_dir()):
            meta_path = folder / "aggregated.json"
            if not meta_path.is_file():
                continue
            meta = json.loads(meta_path.read_text(encoding="utf-8"))
            code = str(meta["countryCode"]).upper()
            name = str(meta["country"]).strip()
            v4_raw = load_prefixes(folder / "ipv4-aggregated.txt")
            v6_raw = load_prefixes(folder / "ipv6-aggregated.txt")
            v4 = sort_networks(v4_raw)
            v6 = sort_networks(v6_raw)
            if not v4 and not v6:
                continue

            import ipaddress

            total_ips = sum(
                ipaddress.ip_network(prefix, strict=False).num_addresses
                for _, prefix in v4 + v6
            )
            if total_ips > (1 << 128) - 1:
                total_ips = (1 << 128) - 1

            file_code = code.lower()
            out_path = DATA_DIR / f"{file_code}.txt"
            lines = [
                f"# Country: {name} ({code})",
                "# Source: ipverse/country-ip-blocks (CC0-1.0) — RIR delegation, aggregated",
                f"# Snapshot: {args.snapshot}",
                f"# IPv4: {len(v4)} prefixes",
            ]
            lines.extend(prefix for _, prefix in v4)
            lines.append(f"# IPv6: {len(v6)} prefixes")
            lines.extend(prefix for _, prefix in v6)
            out_path.write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")

            entries.append(
                {
                    "code": code,
                    "name": name,
                    "v4": len(v4),
                    "v6": len(v6),
                    "total_ips": total_ips,
                    "file": file_code,
                }
            )
            total_v4 += len(v4)
            total_v6 += len(v6)

        entries.sort(key=lambda item: (item["name"].casefold(), item["code"]))

        def rust_str(value: str) -> str:
            return json.dumps(value, ensure_ascii=False)

        rust_lines = [
            "// @generated by scripts/update-country-ranges.py — do not edit by hand.",
            f"// Data: ipverse/country-ip-blocks (CC0-1.0), RIR delegation prefixes, snapshot {args.snapshot}.",
            "use crate::countries::Country;",
            "",
            f"pub const SNAPSHOT: &str = {rust_str(args.snapshot)};",
            "",
            "pub const COUNTRIES: &[Country] = &[",
        ]
        for entry in entries:
            rust_lines.extend(
                [
                    "    Country {",
                    f'        code: {rust_str(entry["code"])},',
                    f'        name: {rust_str(entry["name"])},',
                    f'        v4_prefixes: {entry["v4"]},',
                    f'        v6_prefixes: {entry["v6"]},',
                    f'        total_ips: {entry["total_ips"]}u128,',
                    f'        data: include_str!("../data/countries/{entry["file"]}.txt"),',
                    "    },",
                ]
            )
        rust_lines.extend(["];", ""])
        RUST_FILE.write_text("\n".join(rust_lines), encoding="utf-8", newline="\n")

        readme = DATA_DIR / "README.md"
        readme.write_text(
            "\n".join(
                [
                    "# Bundled country IP ranges",
                    "",
                    "These files are generated by `scripts/update-country-ranges.py` and embedded into",
                    "the scanner binary at compile time, so country selection works completely offline.",
                    "",
                    "| Field | Value |",
                    "|---|---|",
                    "| Source | [ipverse/country-ip-blocks](https://github.com/ipverse/country-ip-blocks) |",
                    "| License | CC0-1.0 (public domain dedication) |",
                    f"| Snapshot | {args.snapshot} |",
                    f"| Countries / territories | {len(entries)} |",
                    f"| IPv4 prefixes | {total_v4:,} |",
                    f"| IPv6 prefixes | {total_v6:,} |",
                    "",
                    "The dataset lists prefixes officially delegated to each country by the five",
                    "Regional Internet Registries (RIRs). It reflects registration/delegation data,",
                    "not a street-level geolocation database. Each `<code>.txt` file holds one CIDR",
                    "per line (`#` comments are ignored), IPv4 first and then IPv6.",
                    "",
                    "Refresh both the data files and `src/country_data.rs` with:",
                    "",
                    "```bash",
                    "python scripts/update-country-ranges.py",
                    "```",
                    "",
                ]
            ),
            encoding="utf-8",
            newline="\n",
        )

        try:
            with urllib.request.urlopen(LICENSE_URL, timeout=20) as response:
                license_text = response.read().decode("utf-8")
            (DATA_DIR / "LICENSE-CC0-1.0.txt").write_text(
                license_text, encoding="utf-8", newline="\n"
            )
        except Exception as err:  # network is optional once the data exists
            print(f"warning: could not refresh CC0 license text: {err}", file=sys.stderr)

        size_mb = sum(p.stat().st_size for p in DATA_DIR.glob("*.txt")) / (1024 * 1024)
        print(
            f"Wrote {len(entries)} countries ({total_v4:,} IPv4 + {total_v6:,} IPv6 prefixes, "
            f"{size_mb:.2f} MiB) to {DATA_DIR.relative_to(ROOT)}"
        )
        print(f"Wrote {RUST_FILE.relative_to(ROOT)} (snapshot {args.snapshot})")
        return 0
    finally:
        if temp is not None:
            temp.cleanup()


if __name__ == "__main__":
    raise SystemExit(main())
