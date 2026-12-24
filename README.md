# Maxel

**A universal, AI-native web language — build everyday sites, dashboards, APIs, and forms in one clean file, with optional 3D when you need it.**

> One `.maxel` file → one zero-dependency Rust compiler → clean static `dist/` ready for any browser and any host. No `node_modules`. No Google Tag Manager. **0 bytes of 3D** unless you ask for it.

**[Hub (v0.14)](https://meexss.github.io/maxel/crm/)** · **[Studio WASM](https://meexss.github.io/maxel/play/)** · **[`llms.txt`](https://meexss.github.io/maxel/llms.txt)** · **[MCP Apps](docs/mcp-app.md)** · **[API & Analytics](docs/api-analytics.md)** · **[Token Benchmark](docs/token-benchmark.md)** · **[Libraries (`use`)](docs/libraries.md)** · **[Optional 3D](https://meexss.github.io/maxel/shop3d/)**

---

## What a Maxel File Looks Like

```maxel
use "bootstrap"
use "lucide"

theme { preset: "light" }
analytics { storage: true, vitals: true, api: true, overlay: true }

page "/" {
  state query = ""
  state sent = 0 persist
  fetch users from "assets/users.json" (limit: 4)

  section main (maxWidth: 1040, pad: 40) {
    heading "Team & Leads" (level: 1)
    input "Search" (type: search, bind: query)
    for u in users (cols: 2, search: query) {
      card (pad: 20) {
        heading "{u.name}" (level: 3)
        text "{u.email}"
      }
    }
    form (action: "https://api.example.com/leads", method: "POST", format: "json", on success { sent += 1 }) {
      input "Email" (type: email, name: "email", required: true)
      button "Send Lead" (type: submit, class: "btn btn-primary")
    }
  }
}
```

## Why Maxel?

Building even a simple modern website forces humans and AI agents to juggle HTML, CSS, JavaScript, npm packages, bundlers, and third-party tag managers.

**Maxel** replaces that friction with one compact, readable declarative language:

- **Everyday 2D web out of the box** — light, editorial, corporate, and Bootstrap presets (`theme { preset: "light" }`), semantic HTML landmarks (`header`, `nav`, `footer`, `accordion`, `form`, `table`), SEO meta & `sitemap.xml`, and multi-page static routing.
- **Universal API & forms** — declarative `fetch` and reusable `api` endpoints with headers, query params, timeouts, retries, and `window.__MAXEL__.api`; JSON/FormData `form` submission with validation, `on success` / `on error`, and `mock:/` offline mode.
- **Built-in zero-GTM analytics** — optional `analytics { ... }` tracks pageviews, UTM tags, clicks, tabs, drawers, forms, API latency, scroll depth, Core Web Vitals (`FCP`, `LCP`, `CLS`), and JS errors with **0 cookies and 0 external scripts**. Press `Ctrl+Shift+A` (or open `?maxel-stats`) for the live inspector with JSON/CSV export.
- **Any library in one line** — `use "bootstrap"`, `"tailwind"`, `"lucide"`, `"bootstrap-icons"`, `"chart.js"`, `"htmx"`, `"alpine"`, `"leaflet"`, or any CDN/local URL with direct `class:` pass-through (`class: "btn btn-primary"`).
- **Real app primitives** — `modal`, slide-over `drawer`, `tabs`/`tab`, `toast`, `state ... persist` (`localStorage`), XSS-safe `for`/`each` loops, and live client-side `search` & `sort` on lists and tables.
- **Built for AI agents & vibecoders** — the entire spec fits in ~2 pages ([SPEC.md](SPEC.md)), compiles in ~3–6 ms, and outputs structured JSON errors (`maxel check --json`) and SEO reports (`maxel stats`).
- **Optional 3D & Blender module** — interactive 3D UI, WebGL2 PBR scenes, `mini3d` product cards, and `.glb` import are built in when you want them, and emit **0 bytes** when you don't.

## Quick Start

Requires Rust stable (zero external Cargo dependencies).

```bash
# Install globally from crates.io
cargo install maxel
maxel init my-site
maxel dev my-site/app.maxel -o dist -p 4173
```

Or build from source:

```bash
git clone https://github.com/Meexss/maxel.git
cd maxel

cargo test
cargo build --release

# Scaffold an everyday website (or --template bootstrap | blog | 3d)
./target/release/maxel init my-site

# Validate (JSON diagnostics for AI/CI) and check SEO stats
./target/release/maxel check examples/crm.maxel --json
./target/release/maxel stats examples/dashboard.maxel

# Build clean static dist/ (~4 ms)
./target/release/maxel build examples/crm.maxel -o dist

# Dev server with automatic SSE live reload
./target/release/maxel dev examples/crm.maxel -o dist -p 4173
```

## Examples

### Everyday 2D Web (0 bytes WebGL)

| File | Description |
|---|---|
| `examples/docs_site.maxel` | **Docs with `import` & Markdown `prose` (v1.4):** imports `examples/parts/cards.maxel`, native XSS-safe Markdown `prose """..."""` blocks (`editorial` preset, `0 B` WebGL) |
| `examples/components.maxel` | **Components & `if`/`else` (v1.3):** reusable `StatCard`/`PlanCard` components, reactive `if`/`else` billing toggle & guest/auth banner (`display: contents`, `0 B` WebGL) |
| `examples/crm.maxel` | **API, Forms & Analytics Hub (v0.14):** `fetch`/`api`, JSON `form` in a `drawer`, live `search`/`sort`, sortable `table`, and built-in zero-GTM analytics inspector |
| `examples/app.maxel` | **Workspace App (v0.13):** `tabs`/`tab`, `modal` (`Esc` close), `toast`, `state ... persist` (`localStorage`), and `fetch` JSON + `for u in users` |
| `examples/dashboard.maxel` | Light 2D analytics dashboard with `use "lucide"`, `use "chart.js"`, KPI cards, charts & table |
| `examples/bootstrap.maxel` | Corporate site with `use "bootstrap"`, `use "bootstrap-icons"`, and native `class: "btn btn-primary"` |
| `examples/blog.maxel` | Editorial blog & docs (`theme { preset: "editorial" }`, FAQ accordion, subscribe form, alert) |
| `examples/saas.maxel` | Multi-page SaaS landing page (`/` + `/privacy/` + `sitemap.xml` + OG/Google Fonts) |

### Optional 3D & Motion Module

| File | Description |
|---|---|
| `examples/shop3d.maxel` | E-commerce storefront with `2D ↔ 3D` depth slider, card zoom/expand, per-cell 3D tables & `mini3d` |
| `examples/motion.maxel` | Unified `motion` timelines (`timer`, `scroll`, `pointer`, `click`) for tags & 3D assemblies |
| `examples/showroom.maxel` | Fullscreen WebGL2 PBR showroom with drag-and-drop Blender `.glb` import |
| `examples/reactor.maxel` | Procedural `assembly` with transparent `glass`, `radial: 6`, floor modes & raycast picking |
| `examples/sculpture.maxel` | 100% procedural 3D modeling (`lathe`, `bevel`, `subdiv`, `mirror: x`) |
| `examples/ui3d.maxel` / `studio.maxel` / `watch.maxel` | 3D HTML UI controls and hybrid 2D+3D landing |

## Roadmap

- [x] Zero-dependency Rust compiler, checker, `--json` diagnostics, `maxel stats`, SSE live reload
- [x] Semantic web suite (layouts, SEO `<head>`, `sitemap.xml`, multi-page routes, comparisons, `show:`)
- [x] Library integration (`use "bootstrap" | "tailwind" | "lucide" | "chart.js" | "htmx" | "alpine" | "leaflet" | CDN`), `class:` pass-through, light/editorial/corporate presets
- [x] Web app primitives (v0.13): `modal`, `tabs`/`tab`, `toast`, `state ... persist`, `fetch`, XSS-safe `for`/`each`
- [x] APIs, forms & zero-GTM analytics (v0.14): `api` endpoints with retries, JSON `form` (`on success`/`on error`), `drawer`, live `search`/`sort`, built-in Analytics Inspector (`Ctrl+Shift+A` / `?maxel-stats`)
- [x] `maxel init --template web|bootstrap|blog|3d` & VS Code / Cursor extension (`editors/vscode/`)
- [x] Optional 3D module: WebGL2 PBR, `.glb` loader, procedural `assembly`, `mini3d`, `2D ↔ 3D` depth engine
- [x] Full zero-dependency Rust WASM compiler in [play/index.html](play/index.html) (`maxel_check_json` + `maxel_compile_html`) & `maxel snap` headless verification (v1.0)
- [x] Published on **`crates.io`** — install globally with `cargo install maxel` (v1.0.0)

## License & Community

Open-source under the [MIT License](LICENSE) © 2026 Maksim Pavlov. See [NOTICE](NOTICE), [CONTRIBUTING.md](CONTRIBUTING.md), [SECURITY.md](SECURITY.md), and [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).
