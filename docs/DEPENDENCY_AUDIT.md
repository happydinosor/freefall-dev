# Dependency and delivery review · 0.6.1

[Inventory CSV](DEPENDENCY_INVENTORY.csv) covers the application Cargo.lock graph (349 entries including workspace and other platforms) and 13 Windows CPython 3.12 x64 wheels. The 208 entries marked Windows in Cargo use the filtered metadata graph, including build and test dependencies. This is a source-resolution inventory. It does not establish the contents of a linked binary. Blank checksums indicate local packages. License metadata outside the filtered graph was not collected. The optional faster-whisper environment, system DLLs, toolchain, Python itself, runner image and independent upstream development graph are outside the application inventory.

## Evidence and reproduction

- cargo-audit 0.23.0 (cargo audit --json) scanned the root Cargo.lock against 1,683 RustSec advisories at 9e00ea569ee88c44f5560687a3992b30158dab0f. Zero known vulnerabilities and two unmaintained warnings. Local registry metadata matched 345 checksums with no yanked application entries. The separately installed audit tool reported yanked build dependencies in its own installation lock, which is outside the shipped graph. The upstream checkout remains at 67d375713405aab12cea4bc5eadab121d822af71. No Rust dependency version was intentionally changed.
- pip-audit 2.10.1 with `--no-deps --disable-pip -r requirements-windows.lock --format json` returned zero known vulnerabilities across 13 exact versions. The direct Linux requirements scan also reported none. Data is point-in-time and cannot establish absence of vulnerabilities. Repository Dependabot alerts were unavailable (403). No claim of continuous scanning.
- Reproduce the resolution with `cargo metadata --locked --offline --filter-platform x86_64-pc-windows-msvc --format-version 1`. Join by package name and version to Cargo.lock. For Python read each wheel's dist-info/METADATA, compare file SHA-256 with requirements-windows.lock and rerun pip-audit. A local no-index download with --require-hashes and --only-binary=:all: accepted all 13 Windows files. Use a new virtual environment. pip will not revalidate an already installed package.
- Current direct Rust imports cover UI, image encoding, JSON, temporary files, sockets, Windows bindings and pinned upstream client crates. Windows Python requirements cover HTTP, WebSockets, credential and speech integration, audio and diagnostics. No obvious unused direct runtime dependency was identified by import review. Optional local weights and engines are deliberately absent.

## Maintenance, licenses and provenance

Track [RUSTSEC-2024-0436](https://rustsec.org/advisories/RUSTSEC-2024-0436.html) for paste 1.0.15 outside the filtered Windows graph and [RUSTSEC-2026-0192](https://rustsec.org/advisories/RUSTSEC-2026-0192.html) for ttf-parser 0.25.1 via owned_ttf_parser, ab_glyph and epaint. Both are unmaintained. Restrict fonts to reviewed assets and evaluate parent upgrades separately. Avoid introducing an untested renderer replacement in this patch.

The bundle retains upstream/LICENSE and assets/NOTO-LICENSE.txt. Common Rust license choices include MIT and Apache-2.0. The graph also includes Unicode, font, BSD and Boost terms. Python metadata includes PSF and certifi's MPL 2.0. No obvious blocker to the reviewed personal prototype emerged. Review full third-party notices, font terms, source availability duties and local project licensing before distribution. The CSV alone does not meet attribution requirements.

The pull-request workflow has read-only repository contents, no deployment step or application secrets, disables checkout credential persistence and pins checkout, setup-python and upload-artifact by commit. Review those pins and action runtime support on each update. CI checks the submodule revision, uses locked Rust inputs and hash-locked Windows setup, extracts the inner ZIP, runs setup and publishes the ZIP and SHA-256. Compare the inner hash to the run summary. This detects file changes, without providing a publisher signature. A compromised workflow can replace both. Stable Rust, windows-latest, Python 3.12 patch level, bootstrap pip and ZIP timestamps remain variable.

## 0.6.2 follow-up

cargo-audit 0.23.0 against RustSec 6c06395c (1,689 advisories) found zero known vulnerabilities and the same two unmaintained warnings. pip-audit found none in the 13 hash-locked wheels. The ttf-parser dependency remains behind epaint. A replacement would require changing the UI/font stack. Keep bundled fonts fixed and retest Thai rendering before any upgrade. paste remains outside Windows resolution. Retain its lock entry for other platforms. Neither warning has been resolved. These scans exclude standalone Python, compiler, included native DLLs and OS packages. See [packaging](PACKAGING.md) for pinned provenance and review those releases separately.

## 0.6.3 follow-up

The application dependency graph and upstream revision remain unchanged. RustSec 6c06395c (1,689 advisories) reported zero known vulnerabilities and the same unmaintained paste and ttf-parser warnings. The former is outside the Windows target graph. Replacing the latter requires testing a different parent font stack, including Thai rendering. No compatible direct patch was identified. Retain reviewed assets and track upstream updates. pip-audit found no known vulnerabilities across the 13 pinned wheels. Scope exclusions above remain.

## 0.6.4

cargo-audit against RustSec 33414a2a (1,691 advisories) returned zero known vulnerabilities and two unmaintained warnings. pip-audit reported none for the locked Windows requirements with dependency resolution disabled. No graph changes. Keep paste outside the Windows graph and restrict ttf-parser exposure to reviewed fonts. Both arrive transitively. No verified drop-in parent migration was established. Recheck upstream before upgrading and repeat Thai rendering and packaging checks. No new action pins, hashes or licenses required.

## 0.6.5

RustSec c08b1bba (1,691 advisories) returned zero known vulnerabilities. pip-audit found none for the locked Windows requirements with resolution disabled. paste remains outside Windows resolution and ttf-parser remains transitive. Keep fonts restricted to reviewed assets. No verified compatible parent migration justified changing the locked graph for the trial. Keep tracking both warnings and the pinned workflow Node runtime transition.
