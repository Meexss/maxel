# Changelog

All notable changes to **Maxel** are documented here.

## v1.0.0 — 2026-12-24
- **Full Rust WASM Compiler in Studio**: `maxel_core` (`src/lib.rs`) now exports `maxel_compile_html` alongside `maxel_check_json`, compiling real HTML/CSS/JS directly inside `play/index.html` with **0 Cargo dependencies**.
- **2D Web App default preset in Studio**: Added `2D App` preset alongside optional 3D presets.
- **Clean zero-warning build**: Renamed library target to `maxel_core` to eliminate the Windows `maxel.pdb` collision warning.
- **Documentation**: Updated `docs/ai-prompt.md`, `SPEC.md`, `README.md`, and `README.ru.md` for `v1.0.0`; verified `crates.io` packaging.

## v0.15.0 — 2026-12-24
- Zero-dependency Rust WASM checker (`play/maxel.wasm`, 186.8 KB).
- `maxel snap <file.maxel> [-o snap.png] [--width 1280] [--height 800] [--json]` headless Chrome/Edge screenshot & size/warning check.
- Deduplicated `CLS` / `vital` events in built-in analytics.
- Repositioned GitHub description, topics, `README.md`, and `README.ru.md` around universal AI-native web development.

## v0.14.0 — 2026-12-24
- Universal REST API layer: enhanced `fetch` (`method`, `headers`, `query`, `timeout`, `cache`, `_status`, `_ms`) + reusable `api` endpoints with retries + `window.__MAXEL__.api`.
- Production `form` submission: `method`, `format: "json"|"form"`, `headers`, `reset`, `state:` prefix, `track:`, `mock:/` offline mode, `on success` / `on error`.
- Built-in first-party **Zero-GTM Analytics Engine** (`analytics { ... }`): pageviews, UTM tags, Web Vitals (`FCP`/`LCP`/`CLS`), scroll depth, API latency, JS errors, `Ctrl+Shift+A` / `?maxel-stats` live inspector, JSON/CSV export.
- `drawer` slide-over panel and live `search` & `sort` on `for`/`each` lists and `table`.
- Added `examples/crm.maxel` and `docs/api-analytics.md`.

## v0.13.0 — 2026-12-24
- Everyday web app primitives: `modal` (ARIA + `Esc`), `tabs`/`tab`, `toast`, `state ... persist` (`localStorage`), `fetch ... from "..."`, XSS-safe `for`/`each` loops.
- Added `examples/app.maxel`.

## v0.12.0 — 2026-12-24
- Universal library integration (`use "bootstrap"|"bootstrap-icons"|"tailwind"|"lucide"|"chart.js"|"htmx"|"alpine"|"leaflet"|"<url>"`), `class:` pass-through, light/editorial/corporate/bootstrap theme presets, `icon`, `chart`, `alert`.
- Added `examples/blog.maxel`, `examples/bootstrap.maxel`, `examples/dashboard.maxel`, and `docs/libraries.md`.

## v0.3.0 – v0.11.0
- Semantic landing suite, SEO `<head>`, `sitemap.xml`, multi-page routing, SSE live reload, `maxel stats`, VS Code extension (`editors/vscode/`).
- Optional 3D module: WebGL2 PBR renderer, `.glb` Blender loader, procedural `assembly` (`lathe`, `bevel`, `subdiv`, `mirror: x`, `radial: N`), `mini3d` multi-viewport cards, `2D ↔ 3D` depth slider, unified `motion` timelines.
