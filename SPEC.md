# Maxel Language Specification (v2.1)

Maxel is a single-file **declarative Web & optional WebGL2 DSL** (not a Turing-complete general-purpose programming language) compiled with **zero external Rust dependencies** to static HTML, CSS, JS (and optional WebGL2 runtimes — **0 bytes emitted when unused**).

## Honest Scope & Limits
- **What it is great for**: landing pages, simple dashboards/CRMs, product promos, static multi-page sites, MCP App single-file widgets, and optional WebGL2/glTF product stages.
- **Current DSL limits**: no user-defined functions, closures, local variables, loops/branches inside event handlers, custom types/enums, or array mutations (`on click/submit/...` supports `=`, `+=`, `-=`). `import` is a CLI-only compile-time preprocessor. 3D rendering runs on **WebGL2** (WebGPU rendering is not yet implemented).

## Top-Level Blocks

0. `import "parts/cards.maxel"` (optional, repeatable) — recursive compile-time file inclusion with circular-import protection (depth cap 16) and live-reload tracking in `maxel dev`.
1. `use "<library-or-url>"` (optional, repeatable) — built-ins: `"bootstrap"`, `"bootstrap-icons"`, `"tailwind"`, `"lucide"`, `"chart.js"`, `"htmx"`, `"alpine"`, `"leaflet"`, or any `.css`/`.js` CDN/local URL (supports `(integrity: "sha384-...")`).
1. `meta { title: "...", lang: "en" | "ru", description: "...", url: "https://...", image: "...", favicon: "...", fonts: "Inter:400,600,800" }` — emits OpenGraph, Twitter Card, canonical URL, favicon, Google Fonts `<link>`, and `sitemap.xml` when `url` is present.
2. `theme { preset: "light" | "minimal" | "corporate" | "editorial" | "bootstrap" | "dark", key: value }` — typed tokens referenced as `theme.<key>`. Any key overrides the preset.
3. `analytics { storage: true, endpoint: "/api/collect", vitals: true, scroll: true, errors: true, forms: true, api: true, outbound: true, respectDnt: true, overlay: true }` — optional built-in first-party analytics (0 cookies, 0 GTM, `Ctrl+Shift+A` / `?maxel-stats` live inspector, JSON/CSV export).
4. `component Name(p1, p2) { ... }` — reusable compile-time component expanded with zero runtime overhead (supports `{p1}` in strings/labels and bare identifier substitution in props).
5. `page "/route" (title: "...", description: "...") { ... }` — multiple `page` blocks compile to static directories (`/` → `index.html`, `/privacy` → `privacy/index.html`, `/404` → `404.html`) with per-page SEO metadata and relative links.

## State & Events

```maxel
state paint = 0
state filter = 0
state lights = true
```

Interpolate state in text with `{name}`: `text "Turns: {spins}"`.
Update state in event handlers:

```maxel
on click {
  filter += 1
  lights = !lights
}
```

Conditional expressions & comparisons: `==`, `!=`, `<`, `>`, `<=`, `>=`, `&&`, `||`, `!`, ternary `cond ? a : b`, and reactive `show: expr` on any node (e.g. `card (show: count >= 2 && ok) { ... }`).

Forms: `form (action: "https://api.example.com/leads", method: "POST", format: "json", reset: true, state: lead, track: "lead_form", on success { sent += 1 }, on error { err = true }) { input "Email" (type: email, name: "email", required: true) button "Send" (type: submit) }`.

API & Data:
- `fetch users from "assets/users.json" (limit: 10, method: "GET", headers: { "Accept": "application/json" }, query: { ... }, timeout: 8000, cache: true)` → auto states `users`, `users_loading`, `users_error`, `users_status`, `users_ms`.
- `api ping "https://api.example.com/health" (method: "GET", retries: 1, timeout: 5000)` → callable via `button "Ping" (call: ping)` or `window.__MAXEL__.api.call("ping", payload)`.

## Nodes

| Node | Purpose | Key Props |
|---|---|---|
| `mini3d (...)` | Multi-viewport PBR 3D widget inside cards (1 shared GPU context via `gl.scissor`) | `mesh: orb \| prism \| ring \| core \| capsule`, `material: glass \| gold \| chrome \| emissive \| carpaint`, `color`, `follow: pointer \| scroll \| timer`, `ratio`, `radius` |
| `stage fullscreen (...) { ... }` | Fullscreen 3D viewport | `env`, `exposure`, `floor: reflective \| grid \| shadow-catcher \| void`, `ratio`, `maxWidth`, `glow` |
| `overlay top-left \| bottom-center { ... }` | Floating glass UI over fullscreen stage | — |
| `camera (...)` | Stage camera | `fov`, `pos: (x, y, z)`, `fit: auto` |
| `light.studio (...)` | Analytic studio IBL intensity | `intensity` |
| `assembly "..." (...)` / `model "..." (...)` | Procedural 3D object or auto-loaded `.glb` scene | `src`, `paint`, `lights`, `spinning`, `explode`, `variant`, `rotY`, `rotX`, `scale`, `color`, `motion` |
| `shape "<name>" (...)` | Declarative geometry op inside `assembly` | `op: lathe \| bevel \| extrude`, `profile: ((r,y), ...)`, `segments`, `subdiv`, `bevel`, `size`, `pos`, `mirror: x`, `radial: N`, `material`, `opacity`, `color`, `follow: pointer \| scroll \| timer` |
| `part "<name>" (...)` | Target named `.glb` node/material (supports trailing `*` wildcard) | `color`, `metal`, `roughness`, `emissive`, `visible`, `follow: pointer \| scroll \| timer` |
| `post { ... }` | Multi-pass post-processing | `tone: agx`, `bloom`, `grade`, `vignette`, `grain` |
| `swatch (...)` | Color picker bound to state | `state`, `colors: ("#...", ...)` |
| `file "..." (...)` | `.glb` model picker | `accept: ".glb"` |
| `modal "Title" (...) { ... }` | ARIA dialog modal (`Esc` / backdrop / `×` close) | `show`, `on close { ... }` |
| `theme_toggle "Theme"` | Accessible Light/Dark switcher (`localStorage` persisted, zero-flash) | `class` |
| `prose """..."""` / `prose (src: "assets/guide.md")` | Native XSS-safe Markdown → styled HTML block | Headings, `**bold**`, `*italic*`, `` `code` ``, fenced blocks, lists, quotes, safe links |
| `if <cond> { ... } else { ... }` | Reactive conditional block (`display: contents`) | Static initial `hidden` eval (zero FOUC) |
| `drawer "Title" (...) { ... }` | Slide-over ARIA panel (`Esc` / backdrop / `×` close) | `side: left \| right`, `width`, `show`, `on close { ... }` |
| `tabs (...) { tab "..." { ... } }` | ARIA `tablist` / `tabpanel` switcher | `gap`; `tab`: `active: true` |
| `toast "Message" (...)` | Fixed bottom-right status notification | `variant: info \| success \| warning \| danger`, `show` |
| `for u in users (...) { ... }` | XSS-safe repeating list bound to `fetch` JSON | `cols`, `gap`, `search: query`, `sort: sort_by`, `empty: "..."` (auto loading skeleton); interpolate `{u.field}` |
| `icon "<name>" (...)` | Lucide icon (`use "lucide"`) or Bootstrap Icon (`use "bootstrap-icons"`) | `size`, `color`, `class` |
| `chart (...)` | Responsive Chart.js graph (`use "chart.js"`) | `type: bar \| line \| doughnut \| pie`, `labels: (...)`, `data: (...)`, `label`, `color`, `height` |
| `alert "Message" (...)` | Accessible `<div role="alert">` banner | `variant: info \| success \| warning \| danger`, `show`, `class` |
| `header (...) { ... }` | Semantic `<header>` bar | `sticky: top`, `blur`, `bg`, `border`, `pad`, `gap`, `justify`, `class` |
| `nav (...) { ... }` | Semantic `<nav>` link row | `gap`, `align`, `justify` |
| `footer (...) { ... }` | Semantic `<footer>` landmark | `pad`, `gap`, `maxWidth`, `bg`, `border` |
| `divider (...)` | Subtle horizontal `<hr>` rule | `maxWidth`, `color` |
| `link "Label" (...)` | Semantic `<a>` (relative internal routes) | `href`, `target: blank`, `variant: button`, `mode: 3d`, `depth`, `color`, `bg`, `pad`, `radius` |
| `list (...) { item ... }` | Semantic `<ul>` / `<li>` with SVG icons | `gap`; `item`: `icon: check \| star \| bolt \| shield \| dot`, `color` |
| `accordion "Question" (...)` | SEO `<details>` / `<summary>` FAQ item | `open: true`, `text: "..."` (or nested children) |
| `video (...)` | Responsive `<video>` wrapper | `src`, `poster`, `ratio`, `fit`, `autoplay`, `loop`, `muted`, `controls`, `radius` |
| `form (...) { ... }` | `<form>` with optional POST `action` & `on submit` | `action`, `gap`, `on submit { ... }` |
| `section <name> (...) { ... }` | Semantic `<section>` | `minHeight`, `pad`, `maxWidth`, `show` |
| `row (...) { ... }` | Flex row | `gap`, `align`, `justify: start \| center \| end \| between \| around`, `wrap`, `collapse: mobile`, `blur`, `bg`, `border`, `radius`, `pad` |
| `stack (...) { ... }` | Flex column | `gap`, `align`, `grow`, `maxWidth`, `pad`, `show` |
| `grid (...) { ... }` | Responsive grid | `cols`, `gap`, `minItem` |
| `card (...) { ... }` | Spatial surface card (hover zoom + multi-layer Z-parallax in `mode: 3d`) | `mode: 3d`, `depth`, `tilt`, `hover: { scale: 1.06 }`, `glow`, `pad`, `gap`, `bg`, `border`, `radius`, `motion`, `show` |
| `heading "..." (...)` | `<h1>`–`<h6>` (supports `level: 1..6`, `mode: 3d`) | `level`, `size`, `weight`, `color`, `maxWidth`, `align`, `mode`, `depth`, `tilt`, `glow`, `show` |
| `input "Label" (...)` | Semantic `<input>` with two-way `bind: state`, 3D slab & `type: range` (2D↔3D slider with `bind: depth`) | `type: text \| email \| tel \| url \| password \| number \| range`, `min`, `max`, `step`, `required`, `name`, `bind`, `placeholder`, `mode`, `depth`, `tilt`, `bg`, `color`, `radius`, `glow` |
| `textarea "Label" (...)` | Multi-line `<textarea>` 3D slab with `bind: state` | `bind`, `placeholder`, `rows`, `mode`, `depth`, `tilt`, `glow` |
| `select "Label" (...)` | Dropdown `<select>` 3D slab with `bind: state` | `bind`, `options: (...)`, `mode`, `depth`, `tilt`, `glow` |
| `toggle "Label" (...)` | Tactile 3D switch bound to boolean state | `bind`, `mode`, `glow` |
| `image "Alt" (...)` | `<img>` wrapped in a 3D cover with glare & tilt | `src`, `alt`, `ratio`, `fit: cover \| contain`, `maxWidth`, `radius`, `mode`, `depth`, `tilt`, `glow` |
| `table (...) { tr (...) }` | Semantic `<table>` with per-cell 3D zoom/shrink & floating inner text | `cols: (...)`, `mode: 3d`, `cell: zoom \| shrink \| float`, `depth`, `tilt`, `glow` |
| `text "..." (...)` | `<p>` | `size`, `weight`, `color`, `maxWidth`, `tabular`, `align` |
| `badge "..." (...)` | Pill label | `bg`, `color`, `border`, `radius` |
| `button "..." (...)` | `<button>` | `bg`, `color`, `border`, `radius`, `pad`, `motion`, `hover`, `press`, `on click` |

## Fluid Ranges & Motion

- Fluid range: `size: 28..42`, `pad: 24..72` → compiles to CSS `clamp(...)`.
- Padding pair: `pad: (10, 14)`.
- Spring physics: `motion: spring(stiffness: 320, damping: 22)`.
- Hover/press: `hover: { scale: 1.04 }`, `press: { scale: 0.96 }`.

## Dynamic Signals

`scroll.progress` (`0..1`), `pointer.x` (`-1..1`), `pointer.y` (`-1..1`), and any declared `state`.

## Post-Processing Filters (`grade`)

`0` = `STUDIO`, `1` = `CINEMATIC` (teal & orange), `2` = `NEON`, `3` = `NOIR`.

## Unified Motion Timelines (HTML Tags & 3D Models)

Target any element by `ref:`/`id:`, HTML tag name (`h1`, `button`), or 3D `assembly`/`model`/`shape` name:

```maxel
motion "reactor-demo" (target: "reactor", trigger: timer, duration: 5200, loop: true, pingpong: true) {
  at 0%   (rotY: 28,  rotX: 16, explode: 0.0)
  at 50%  (rotY: 185, rotX: 28, explode: 0.95)
  at 100% (rotY: 335, rotX: 14, explode: 0.0)
}
```

- `trigger`: `timer` | `scroll` | `pointer` | `click` | `auto`
- Per-element shortcut on any `shape` or Blender `.glb` `part`: `follow: pointer | scroll | timer`
- Runtime API: `window.__MAXEL__.setDepth(0..1.6)` (live 2D ↔ 3D transform), `window.__MAXEL__.motion.play(name)`, `.pause(name)`, `.reset(name)`, `.setTrigger(name, "scroll" | "pointer" | "timer" | "click")`

## Motion & Arc Animations (any node)

- `enter`: `slide-up` | `slide-left` | `slide-right` | `fly-in` | `zoom-in` | `flip-in` | `arc-in` | `twist-arc` (scroll-triggered via `IntersectionObserver`)
- `delay`: milliseconds before enter animation starts (e.g. `delay: 140`)
- `animate`: `float` | `pulse` | `stretch` | `squeeze` | `orbit-arc`
- `axis`: `x` | `y` | `z` (for `stretch` / `squeeze`)

## CLI

- `maxel init <dir>` — Scaffold a ready-to-run project (`app.maxel` + `assets/`).
- `maxel check <file.maxel> [--json]` — Parse & validate; `--json` outputs structured diagnostics for AI agents.
- `maxel stats <file.maxel> [--json]` — Print node/page/3D/`mini3d` counts and SEO readiness checks.
- `maxel build <file.maxel> [-o dist] [--target web|mcp-app]` — Build static `dist/` folder (or a single self-contained MCP App HTML widget with `--target mcp-app`).
- `maxel snap <file.maxel> [-o snap.png] [--width 1280] [--height 800] [--json]` — Build & capture a headless Chrome/Edge screenshot with size/warning JSON report.
- `maxel dev <file.maxel> [-o dist] [-p 4173]` — Rebuild on save with **SSE live reload** (`/__maxel/events`).
