# Maxel Language Specification (v0.7)

Maxel is a single-file declarative language for fast, responsive websites, unified reactive state, spring physics, and cinematic 3D stages with Blender / Blender MCP (`.glb`) interoperability.

It compiles with **zero external dependencies** to a static `dist/` folder: `index.html`, `app.css`, `app.js`, and an optional `stage.js` WebGL2 PBR + Post-FX runtime (emitted only when a `stage` is present).

## Top-Level Blocks

1. `meta { title: "...", lang: "en" | "ru", description: "..." }`
2. `theme { key: value }` — typed tokens referenced as `theme.<key>`.
   - Colors: `#RGB`, `#RRGGBB`, `rgb(...)`, `rgba(...)`
   - Fonts: `"Inter", "Segoe UI", system-ui, sans-serif`
3. `page "/route" { ... }` — page state declarations and UI/3D nodes.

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

Conditional expressions in props: `lights ? theme.accent : rgba(255, 255, 255, 0.08)`.

## Nodes

| Node | Purpose | Key Props |
|---|---|---|
| `stage fullscreen (...) { ... }` | Fullscreen 3D viewport | `env`, `exposure`, `floor: reflective \| grid \| shadow-catcher \| void`, `ratio`, `maxWidth`, `glow` |
| `overlay top-left \| bottom-center { ... }` | Floating glass UI over fullscreen stage | — |
| `camera (...)` | Stage camera | `fov`, `pos: (x, y, z)` |
| `light.studio (...)` | Analytic studio IBL intensity | `intensity` |
| `assembly "..." (...)` / `model "..." (...)` | Procedural 3D object or `.glb` scene | `paint`, `lights`, `spinning`, `variant`, `rotY`, `rotX`, `scale`, `color`, `motion` |
| `shape "<name>" (...)` | Declarative geometry op inside `assembly` | `op: lathe \| bevel \| extrude`, `profile: ((r,y), ...)`, `segments`, `subdiv`, `bevel`, `size`, `pos`, `mirror: x`, `radial: N`, `material: carpaint \| chrome \| glass \| matte \| carbon \| emissive \| gold \| copper`, `opacity`, `color` |
| `part "<name>" (...)` | Target named `.glb` node/material (supports trailing `*` wildcard) | `color`, `metal`, `roughness`, `emissive`, `visible` |
| `post { ... }` | Multi-pass post-processing | `tone: agx`, `bloom`, `grade`, `vignette`, `grain` |
| `swatch (...)` | Color picker bound to state | `state`, `colors: ("#...", ...)` |
| `file "..." (...)` | `.glb` model picker | `accept: ".glb"` |
| `section <name> (...) { ... }` | Semantic `<section>` | `minHeight`, `pad`, `maxWidth` |
| `row (...) { ... }` | Flex row | `gap`, `align`, `wrap`, `collapse: mobile`, `blur`, `bg`, `border`, `radius`, `pad` |
| `stack (...) { ... }` | Flex column | `gap`, `align`, `grow`, `maxWidth`, `pad` |
| `grid (...) { ... }` | Responsive grid | `cols`, `gap`, `minItem` |
| `card (...) { ... }` | Surface card | `pad`, `gap`, `bg`, `border`, `radius`, `hover`, `motion` |
| `heading "..." (...)` | `<h1>` / `<h2>` (supports `mode: 3d`, `depth`, `tilt`, `glow`) | `size`, `weight`, `color`, `maxWidth`, `align`, `mode`, `depth`, `tilt`, `glow` |
| `input "Label" (...)` | Semantic `<input>` with two-way `bind: state` & 3D slab mode | `bind`, `placeholder`, `mode`, `depth`, `tilt`, `bg`, `color`, `radius`, `glow` |
| `textarea "Label" (...)` | Multi-line `<textarea>` 3D slab with `bind: state` | `bind`, `placeholder`, `rows`, `mode`, `depth`, `tilt`, `glow` |
| `select "Label" (...)` | Dropdown `<select>` 3D slab with `bind: state` | `bind`, `options: (...)`, `mode`, `depth`, `tilt`, `glow` |
| `toggle "Label" (...)` | Tactile 3D switch bound to boolean state | `bind`, `mode`, `glow` |
| `image "Alt" (...)` | `<img>` wrapped in a 3D cover with glare & tilt | `src`, `alt`, `ratio`, `maxWidth`, `radius`, `mode`, `depth`, `tilt`, `glow` |
| `table (...) { tr (...) }` | Semantic `<table>` with 3D Z-lift rows on hover | `cols: (...)`, `mode`, `depth`, `tilt`, `glow` |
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

## Motion & Arc Animations (any node)

- `enter`: `slide-up` | `slide-left` | `slide-right` | `fly-in` | `zoom-in` | `flip-in` | `arc-in` | `twist-arc` (scroll-triggered via `IntersectionObserver`)
- `delay`: milliseconds before enter animation starts (e.g. `delay: 140`)
- `animate`: `float` | `pulse` | `stretch` | `squeeze` | `orbit-arc`
- `axis`: `x` | `y` | `z` (for `stretch` / `squeeze`)

## CLI

- `maxel init <dir>` — Scaffold a ready-to-run project (`app.maxel` + `assets/`).
- `maxel check <file.maxel> [--json]` — Parse & validate; `--json` outputs structured diagnostics for AI agents.
- `maxel build <file.maxel> [-o dist]` — Build static `dist/` folder (copies adjacent `assets/` automatically).
- `maxel dev <file.maxel> [-o dist] [-p 4173]` — Rebuild on save and serve locally.
