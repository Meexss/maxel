# Maxel

**A simple, fast, AI-native language for the entire web — from everyday sites with Bootstrap & Chart.js to optional interactive 3D.**

> One `.maxel` file → one zero-dependency Rust compiler → clean static `dist/` ready for any browser and any host. No `node_modules`. **0 bytes of 3D** unless you ask for it.

**[Hub (v0.14)](https://meexss.github.io/maxel/crm/)** · **[Workspace (v0.13)](https://meexss.github.io/maxel/app/)** · **[Blog (2D)](https://meexss.github.io/maxel/blog/)** · **[Bootstrap 5](https://meexss.github.io/maxel/bootstrap/)** · **[Dashboard](https://meexss.github.io/maxel/dashboard/)** · **[API & Analytics](docs/api-analytics.md)** · **[Libraries (`use`)](docs/libraries.md)** · **[AI Prompt](docs/ai-prompt.md)** · **[Optional 3D Store](https://meexss.github.io/maxel/shop3d/)**

---

## Why Maxel?

Building even a simple modern website forces both humans and AI agents to juggle HTML, CSS, JavaScript, package managers, and bundlers.

**Maxel** replaces that friction with one compact, readable declarative language:

- **For everyday web projects** — clean light/editorial/corporate themes (`theme { preset: "light" }`), semantic landmarks (`header`, `nav`, `footer`, `accordion`, `form`, `table`), SEO meta & `sitemap.xml`, and multi-page static routing.
- **For full web apps & APIs (v0.14)** — declarative `fetch`/`api` with retries & latency tracking, JSON `form` submission (`on success` / `on error`), slide-over `drawer`, live `search` & `sort` on lists/tables, and a **built-in zero-GTM analytics engine** (`analytics { ... }`, `Ctrl+Shift+A` / `?maxel-stats` live inspector, Web Vitals, JSON/CSV export).
- **For existing libraries** — drop in **Bootstrap 5, Tailwind CSS, Lucide Icons, Bootstrap Icons, Chart.js, HTMX, Alpine.js, Leaflet**, or any CDN/local stylesheet with one line (`use "bootstrap"`), and pass native classes directly (`class: "btn btn-primary"`).
- **For AI agents & vibecoders** — the entire spec fits in ~2 pages (`SPEC.md`), compiles in ~3–6 ms, and outputs structured JSON errors (`maxel check --json`) and SEO stats (`maxel stats`).
- **Optional 3D & Blender module** — when you *do* want interactive 3D UI, WebGL2 PBR scenes, `mini3d` product cards, or Blender `.glb` import, it's built in. When you don't, **0 bytes** of 3D runtime are emitted.

## Quick Start

Requires Rust stable (zero external Cargo dependencies).

```bash
git clone https://github.com/Meexss/maxel.git
cd maxel

cargo test
cargo build --release

# Scaffold an everyday website (or --template bootstrap | blog | 3d)
./target/release/maxel init my-site

# Validate (JSON diagnostics for AI/CI)
./target/release/maxel check examples/bootstrap.maxel --json

# Check SEO & project stats
./target/release/maxel stats examples/dashboard.maxel

# Build clean static dist/ (~3 ms)
./target/release/maxel build examples/blog.maxel -o dist

# Dev server with automatic SSE live reload
./target/release/maxel dev examples/dashboard.maxel -o dist -p 4173
```

## Examples

### Everyday 2D Web (0 bytes WebGL)

| File | Description |
|---|---|
| `examples/app.maxel` | Pure 2D Workspace web app: `tabs`/`tab`, `modal` (`Esc` close), `toast`, `state ... persist` (`localStorage`), and `fetch` JSON + `for u in users` |
| `examples/blog.maxel` | Clean light editorial blog & docs (`theme { preset: "editorial" }`, FAQ, subscribe form, alert) |
| `examples/bootstrap.maxel` | Corporate site with `use "bootstrap"`, `use "bootstrap-icons"`, and native `class: "btn btn-primary"` |
| `examples/dashboard.maxel` | Light 2D analytics dashboard with `use "lucide"`, `use "chart.js"`, KPI cards, charts & table |
| `examples/saas.maxel` | Multi-page commercial SaaS landing page (`/` + `/privacy/` + `sitemap.xml` + OG/Google Fonts) |

### Optional 3D & Motion Module

| File | Description |
|---|---|
| `examples/shop3d.maxel` | E-commerce storefront with `2D ↔ 3D` depth slider, card zoom/expand, per-cell 3D tables & `mini3d` |
| `examples/motion.maxel` | Unified `motion` timelines (`timer`, `scroll`, `pointer`, `click`) for tags & 3D assemblies |
| `examples/showroom.maxel` | Fullscreen WebGL2 PBR showroom with drag-and-drop Blender `.glb` import |
| `examples/reactor.maxel` | Procedural `assembly` with transparent `glass`, `radial: 6`, floor modes & raycast picking |
| `examples/sculpture.maxel` | 100% procedural 3D modeling (`lathe`, `bevel`, `subdiv`, `mirror: x`) |
| `examples/ui3d.maxel` / `studio.maxel` / `watch.maxel` | Pure 3D HTML UI controls and hybrid 2D+3D landing |

## Roadmap

- [x] Zero-dependency Rust compiler, checker, `--json` diagnostics, `maxel stats`, SSE live reload
- [x] Full semantic landing-page suite (layouts, SEO `<head>`, `sitemap.xml`, multi-page routes, forms, `show:`, comparisons)
- [x] Universal library integration (`use "bootstrap" | "tailwind" | "lucide" | "chart.js" | "htmx" | "alpine" | "leaflet" | CDN`), `class:` pass-through, light/editorial/corporate theme presets, `icon`, `chart`, `alert`
- [x] `maxel init --template web|bootstrap|blog|3d` & VS Code / Cursor extension (`editors/vscode/`)
- [x] Optional 3D module: WebGL2 PBR, `.glb` loader, procedural `assembly`, `mini3d` multi-viewport cards, `2D ↔ 3D` depth engine
- [x] Real web app logic (v0.13): `modal` (ARIA + `Esc`), `tabs`/`tab`, `toast`, `state ... persist` (`localStorage`), `fetch ... from "..."` + XSS-safe `for`/`each` loops
- [ ] True WASM compiler in [play/index.html](play/index.html) & `crates.io` publication

## License & Community

Open-source under the [MIT License](LICENSE) © 2026 Maksim Pavlov. See [NOTICE](NOTICE), [CONTRIBUTING.md](CONTRIBUTING.md), [SECURITY.md](SECURITY.md), and [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).
