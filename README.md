# Maxel

**A fast, readable, AI-native language for interactive 3D websites, spring motion, and Blender / Blender MCP pipelines.**

> One `.maxel` file → one zero-dependency Rust compiler (~514 KB) → clean static `dist/` ready for any browser and any host. No `node_modules`.

**[Glass Reactor (v0.7)](https://meexss.github.io/maxel/reactor/)** · **[Studio](https://meexss.github.io/maxel/studio/)** · **[Sculpture](https://meexss.github.io/maxel/sculpture/)** · **[Showroom (.glb)](https://meexss.github.io/maxel/)** · **[3D UI](https://meexss.github.io/maxel/ui3d/)** · **[Guide](docs/guide.md)** · **[AI Prompt](docs/ai-prompt.md)**

---

## Why Maxel?

Building an interactive, cinematic 3D website today forces both humans and AI agents to juggle 5 incompatible mental models: HTML (documents), CSS (layout hacks), JavaScript (state), React/Framer Motion (UI & springs), and Three.js (3D & post-processing).

**Maxel** unifies them into a single compact declarative language designed for:

- **Programmers** — single Rust binary, zero `node_modules`, ~2–4 ms compile times, pure static `dist/` output.
- **AI / Vibecoders** — the entire language spec fits in ~2 pages of LLM context (`SPEC.md`), with one canonical syntax and machine-readable `maxel check --json` diagnostics.
- **Blender & Blender MCP creators** — drop any `.glb` exported from Blender straight into a Maxel showroom (or assemble procedural shapes in code) and immediately get studio IBL reflections, multi-pass Bloom, AgX tone mapping, color grading filters, orbit camera, and frosted-glass UI controls.

## Architecture

Maxel compiles into **two clean layers** instead of trapping everything inside a black-box `<canvas>`:

1. **Semantic UI Layer (`index.html`, `app.css`, `app.js`)** — real HTML headings, paragraphs, buttons, SEO metadata, text selection, accessibility, fluid CSS `clamp()`, `@media` responsiveness, and `prefers-reduced-motion`.
2. **Optional 3D & Post-FX Layer (`stage.js`)** — WebGL2 PBR + analytic Studio IBL + FBO Gaussian Bloom + AgX tone mapping + color grading (`studio` / `cinematic` / `neon` / `noir`) + self-contained glTF 2.0 (`.glb`) loader.
   - Pure 2D pages emit **`0 bytes`** of 3D runtime code.

## Quick Start

Requires Rust stable (1.88+ recommended, MSVC on Windows). Zero external Cargo dependencies.

```bash
git clone https://github.com/Meexss/maxel.git
cd maxel

# Run tests
cargo test

# Build release compiler (~514 KB)
cargo build --release

# Validate (AI/CI JSON diagnostics)
./target/release/maxel check examples/showroom.maxel --json

# Build static site to dist/ (~3 ms, ~40 KB total)
./target/release/maxel build examples/showroom.maxel -o dist

# Start local live-rebuild dev server
./target/release/maxel dev examples/showroom.maxel -o dist -p 4173
```

Open `http://127.0.0.1:4173/` and:
- Click paint swatches to change metallic `carpaint` color live.
- Click **Фильтр** to cycle `STUDIO` → `CINEMATIC` → `NEON` → `NOIR`.
- Toggle **Фары** (emissive LEDs + floor light pools) and **Вращение**.
- **Drag & drop any `.glb` file** from Blender / Blender MCP right onto the window (or click **Открыть .glb**).

## Deploy Anywhere

`maxel build` outputs a plain static folder (`dist/`) containing `index.html`, `app.css`, `app.js`, and (if a `stage` is declared) `stage.js`. Deploy directly to Cloudflare Pages, Vercel, Netlify, GitHub Pages, or any static web server.

## Examples

| File | Description | Output |
|---|---|---|
| `examples/reactor.maxel` | Real transparent `glass` dome, `radial: 6` chrome blades, glowing core, floor modes, 3D raycast picking & WebGPU probe | ~75 KB |
| `examples/sculpture.maxel` | 100% procedural 3D sculpture (`lathe`, `bevel`, `subdiv`, `mirror: x`, material presets) — zero Blender | ~70 KB |
| `examples/studio.maxel` | Full v0.5 showcase: 3D H1, `input`, `select`, `textarea`, `toggle`, 3D `image` cover, `arc-in`/`twist-arc` motion, 3D `table` | ~28 KB |
| `examples/ui3d.maxel` | Real 3D semantic UI: extruded `<h1>`, live two-way `input`, tactile `button`, Z-lift `table` (0 WebGL!) | ~13.5 KB |
| `examples/showroom.maxel` | Fullscreen AI 3D Showroom with PBR, Bloom, AgX, color filters, and drag-and-drop `.glb` | ~57.8 KB |
| `examples/watch.maxel` | Hybrid landing page: semantic HTML/CSS + reactive state + spring buttons + 3D watch stage | ~23.7 KB |

## Roadmap

- [x] Zero-dependency Rust lexer, parser, semantic checker, and `--json` diagnostics
- [x] Fluid ranges (`36..64` → CSS `clamp()`), responsive `collapse: mobile`, spring physics
- [x] Fullscreen WebGL2 stage with analytic Studio IBL, FBO Bloom, AgX, and 4 color-grading filters
- [x] Self-contained `.glb` (glTF 2.0) drag-and-drop loader for Blender / Blender MCP
- [x] Embedded `.glb` textures (`baseColor`, `normalMap`, `metallicRoughness`, `emissive`) + node hierarchy & `part "body"` targeting + live Parts Inspector
- [x] Real 3D semantic UI (`mode: 3d`, `depth`, `tilt`) for `heading`, `input` (`bind:`), `button`, `card`, and `table` (zero WebGL overhead)
- [x] Full 3D form suite (`select`, `textarea`, `toggle`), 3D `image` cover, arc/twist/axis-stretch animations, `maxel init`, docs & one-line installers
- [x] Procedural `assembly` modeling operations (`lathe`, `bevel`, `extrude`, `subdiv` Chaikin smoothing, `mirror: x`, material presets)
- [x] WebGPU probe + `--backend auto|webgpu|webgl2` + real transparent `glass`, `floor:` modes, `radial: N` repeat & 3D hover/click picking
- [ ] Browser WASM playground (live `.maxel` editor + 1-click deploy)
- [ ] SSE hot reload & `maxel snap` headless screenshot verification for AI agents
- [ ] VS Code / Cursor extension (highlighting, completion, side preview)

## Contributing & Community

Maxel is open-source under the **MIT License**. Issues and Pull Requests are welcome!
Please read [CONTRIBUTING.md](CONTRIBUTING.md) and [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) before opening a PR.

For security vulnerabilities, **do not open a public issue** — see [SECURITY.md](SECURITY.md).

## License & Name Notice

Source code is licensed under the [MIT License](LICENSE) © 2026 Maksim Pavlov.
The project name **"Maxel"** and official branding/releases belong to the project maintainer (see [NOTICE](NOTICE)).
