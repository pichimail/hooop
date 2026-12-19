<p align="left"><img src="web/assets/icon-192.png" alt="Hooop app mark" width="108"></p>

# Hooop

**An embroidery studio, multi-machine export hub and paired mobile companion for macOS, Windows, and browsers.**

Hooop combines a native, Rust-powered embroidery editor with a new mobile-friendly SVG composition studio. Create and refine SVG artwork on the web, then finish precision machine digitization with the macOS or Windows application.

- **Browser / mobile:** [Open Hooop Web Studio](https://hooop.vercel.app/studio/) · [Machines & mobile](https://hooop.vercel.app/devices/) · [Start here](https://hooop.vercel.app/guide/)
- **Mac and Windows downloads:** [Hooop Universal Preview native desktop release](https://github.com/pichimail/hooop/releases/tag/v0.1.7-universal.1) — universal macOS DMG, Windows GUI EXE, complete Windows CLI/MCP ZIP, checksums and license notices.
- **Source:** [pichimail/hooop](https://github.com/pichimail/hooop)

## What works where

| Capability | Web / mobile PWA | macOS / Windows |
|---|:---:|:---:|
| Responsive design canvas | ✓ | ✓ |
| Basic shapes, lettering and SVG editing | ✓ | ✓ |
| Import SVG | Basic shapes and paths | Full native importer |
| Import logos/photos into editable vector regions | Local browser tracing | Native VectorCraft raster tracing |
| Authenticated phone monitor and native export/download | With desktop Companion | Native CLI required |
| USB/mounted-drive export | Via paired desktop Companion | Via Companion |
| LAN file transfer | Only approved HTTPS receiver configured on desktop | Companion (approved endpoints) |
| Generic BLE advertising scan | Via paired desktop Companion | Passive discovery, no universal controls |
| Export SVG | ✓ | ✓ |
| Export PNG | ✓ | ✓ (native export workflow) |
| Undo, redo, layers, properties | ✓ | ✓ |
| Offline/local design state | Browser local storage | Native files/settings |
| Visual stitch texture | Approximation, not a machine file | Actual stitch planner |
| PES / DST / EXP / JEF / VP3 | — | ✓ |
| Brother Skitch PP1 Bluetooth control | — | ✓ (when configured) |
| Agent MCP bridge and CLI | — | ✓ |
| Comprehensive digitization features | — | ✓ |

**Compatibility note:** Browser Hooop is a newly added SVG design companion, not a WebAssembly port of the Rust embroidery engine. The cloud web edition **cannot** directly create production embroidery files or connect to a Bluetooth embroidery machine. A paired self-hosted Hooop Companion bridges native file exports and device discovery to a phone; only the known Brother Skitch PP1 protocol currently supports direct BLE machine commands. SVG import in the web client intentionally supports a restricted set of primitive shapes and paths; complex transforms, groups, font outlines and other arbitrary SVG features are not preserved. The original native features remain in the desktop source.

## Quick start — browser

1. Open `/studio/` on desktop or mobile. No sign-in is required.
2. Draw an ellipse, rectangle, line, freehand path or text; tap or click any layer to edit.
3. Change color, stroke and position in Properties. Use **Stitch view** for a non-production visual texture.
4. Use **Image → design** to trace photo/logo color regions into editable paths on device. Export SVG/PNG or pair with the desktop Companion for real PES/DST/etc. file conversion.

Use the Quick Start tour at `/guide/` in the deployed website. On mobile, use **Add to Home Screen / Install app** to create a full-screen PWA shortcut. Local autosave is device- and browser-specific; exporting your work is recommended.

## Universal machine hub and paired phone monitor

Visit [Machines & mobile](https://hooop.vercel.app/devices/) to browse profile/hoop/format coverage. For real scanning, native conversion, and phone monitoring, run the optional [Hooop Companion](bridge/README.md) on your own computer using **Node.js 24+**, the built desktop CLI and trusted HTTPS if a phone connects over LAN. The public website cannot control private hardware on its own. Device identification does not imply that its Bluetooth/Wi-Fi/USB protocol is supported.

All core native design and machine-file exports run locally without paid subscriptions. The browser image trace works offline. Optional consent-based provider vision advice requires your own provider API key and may incur usage charges. Machine control and physical sewing have not been certified across different brands.

## Desktop composer and beadwork

Open **Agent** with Cmd/Ctrl-K. The two suggestion chips take into account the open design, selection, hoop, attachments and design checks. Refresh cycles through additional ideas locally. Click a chip to add an editable prompt to the draft. Use Shift-Enter for a new line and Enter to send through your configured Codex or Claude CLI.

Use **+** or drop files onto the composer to attach up to four references. Click a thumbnail to view, switch or remove files. On images and designs, zoom and use Box, Ellipse, Arrow, Pen, Lasso or Highlight to mark regions and add instructions. Approve sharing in the viewer for the next turn. Attaching or refreshing alone makes no provider request.

- PNG, JPEG, WebP, GIF, BMP or TIFF images up to 16 MiB each.
- SVG artwork or PES, PEC, DST, EXP and JEF designs up to 2 MiB and 250,000 stitch points per design. SVGs use visible paths and text. Linked and embedded images are disabled.
- UTF-8 TXT, MD, CSV or JSON briefs up to 64 KiB each.

The provider can read the image previews with their marks and notes, and the full text of approved briefs. Attachments stay in memory until removed or the turn succeeds. Provider history and charges depend on your configuration.

### Lay beads along a path or inside an area

1. Select a visible, unlocked object and turn on **Stitch → Beadwork**. Use **Outline** on paths and borders or **Fill** inside closed areas. Holes are preserved.
2. Choose diameter (0.5–12 mm), edge gap (0–30 mm) and color. The layout follows geometry edits and updates the count. Save the editable SVG to keep the settings. The agent can also apply them. Try “Add a row of 2 mm gold beads around the selected petals with a 0.5 mm gap, check hoop clearance and show the count.”
3. Review crowding and hoop warnings. **Export bead positions** writes a CSV of visible bead centres in mm from the hoop centre, positive right and down. The worksheet includes a materials list and a full-size placement guide. Print at 100% and verify the 20 mm calibration line. If the planner reaches its 20,000-bead or processing limit, increase spacing or reduce the area before exporting CSV.

Try [the sample neckline](examples/beadwork.svg) to see both modes. This is a guide for placing beads by hand after stitching. Machine files remain thread-only. There are no automatic bead feeder commands. The CLI accepts `.csv` alongside the usual outputs, for example `zigzag convert motif.svg -o positions.csv -o proof.png -o motif.pes`.

### Desktop preview release acceptance

- In PR CI, both platforms must pass the reference geometry, consent/token, mock-agent design, PNG preview and PES/DST export test.
- Download the unsigned universal macOS DMG and Windows x64 EXE/ZIP from the successful **Hooop desktop builds** Actions run; verify the attached SHA-256 manifest.
- On each OS install the preview, open a fresh design, attach a non-sensitive PNG, mark it with each tool, undo/redo, zoom, edit notes and verify the consent gate.
- Send the example prompt using your configured, vision-capable Codex/Claude CLI; inspect the generated editable objects, verify the actual reference was used and save/export without sewing automatically. Repeat with the other provider if supported.
- Confirm cancellation/removal and text-only prompts still work. Check a real test stitch on the intended machine before production.
- Publish a separately versioned release and update website download links only after the native and interactive gates pass. Signing and notarization require the publisher's credentials.

## Native macOS build

Requires macOS, Rust **1.95 or newer**, Xcode Command Line Tools, and platform dependencies.

```bash
bash packaging/macos/make-app.sh --dmg
# Outputs dist/Hooop.app and dist/Hooop-<version>.dmg
```

For universal Apple Silicon + Intel:

```bash
bash packaging/macos/make-app.sh --universal --dmg
```

To distribute outside your own Mac without Gatekeeper warnings, configure your own Apple Developer ID and notarization credentials, then use `bash packaging/macos/make-app.sh --release`. Do not describe unsigned/self-signed packages as notarized.

## Native Windows build

Requires Rust 1.95+, the Windows MSVC build tools and a Windows host.

```powershell
cargo build --locked --release --features gui,ble --bin zigzag-studio --bin zigzag --bin zigzag-mcp
copy target\release\zigzag-studio.exe Hooop.exe
```

The Windows package uses the new Hooop icon and product metadata from `build.rs`. Original Rust CLI/MCP binary names remain unchanged to preserve integration compatibility. See `.github/workflows/hooop-desktop-build.yml` for hosted build artifacts. Microsoft SmartScreen may warn for unsigned builds.

## Run the web studio locally

The web workspace is dependency-free, static and deployable to Vercel.

```bash
cd web
python3 -m http.server 3000
# http://localhost:3000
# http://localhost:3000/studio/
# http://localhost:3000/guide/
```

To deploy on Vercel, import this GitHub repo and choose **Root Directory: `web`**. It uses static HTML/CSS/JS, a PWA manifest and service worker. No keys, databases, backend secrets or external services are needed for the web edition.

## Source architecture and safety

The native application uses the Rust engine in `src/document`, `src/stitch`, `src/formats`, `src/machine`, `src/svg.rs`, `src/design.rs`, `src/route.rs`, and the CLI implementation. The bead planner lives in `src/beads.rs`. It runs alongside stitch planning and uses the existing polygon engine. The project retains the `zigzag` crate, CLI and environment variable names for compatibility. See [BRAND.md](BRAND.md).

Desktop updates now target this Hooop repository. Auto-update requires a legitimately signed Hooop release and appropriate published assets; an empty release feed cannot supply updates.

## Licensing and attribution

This project is an adaptation of the Apache 2.0-licensed **ZigZag** embroidery studio. Original source attribution, copyright, `LICENSE`, `NOTICE`, and `THIRD-PARTY-NOTICES.md` are retained. Hooop is the new product-facing name; the rebrand does not imply original authorship of upstream code. Historical changelogs and notices are kept for provenance and legal compliance.

## Release status

**Web:** deployed PWA. **Desktop:** [Hooop Universal unsigned preview release](https://github.com/pichimail/hooop/releases/tag/v0.1.7-universal.1) is published with a **universal macOS DMG** and **Windows x64 GUI EXE**. GitHub Actions passed macOS/Windows compilation, universal Mac architecture checks, macOS DMG integrity, and real SVG-to-PES/DST conversion smoke tests on both systems. The Windows EXE is verified as a GUI-subsystem executable. Physical machine transfer, real sewing and complete interactive UI behavior are **not certified** without on-device tests. Mac Developer ID signing/notarization and Windows publisher signing remain outstanding. Windows may need the [free Microsoft VC++ x64 runtime](https://aka.ms/vc14/vc_redist.x64.exe); AI agent features need separate Codex/Claude CLI access, while core local embroidery exports require no paid API.

## Restoring the original optional demo video

The original demo clip is intact in the downloadable source ZIP. In GitHub, the 5.1 MB asset is split into three binary segments under `packaging/media/` to respect publishing limits. Reassemble with `bash packaging/media/restore-demo.sh` after cloning, if needed. The embroidery studio does not require this video for operation.
