# Changelog

All notable changes to **Maxel** are documented here.

## v2.2.0 — 2026-12-24
**Architecture decomposition, list mutations, shared multi-page JS, lexer fix, and zero Clippy warnings.**
- **Decomposed `src/codegen.rs` (−44% lines)**: extracted all 4 embedded JS/WebGL2 runtime templates (`STAGE_RUNTIME_JS`, `MINI3D_RUNTIME_JS`, `SHADER_RUNTIME_JS`, `UI_RUNTIME_JS`) into a dedicated module `src/runtimes.rs` (`src/codegen.rs` down from **6,885 → ~3,850 lines**).
- **Shared multi-page runtime (`maxel-runtime.js`)**: multi-page builds (`program.pages.len() > 1`) now emit a single cached `maxel-runtime.js` at root, shrinking per-route `app.js` files (e.g., `privacy/app.js` in `saas.maxel` drops from **~52 KB → < 4 KB**). Single-page and `--target mcp-app` builds remain 100% self-contained.
- **Real list mutations in event handlers**: added `items.push(expr)`, `items.remove(idx)`, and `items.pop()` (`StmtOp::Push/Remove/Pop`) plus `Expr::List` / `Expr::Tuple` JS array serialization. Updated `examples/app.maxel` so the New Task modal genuinely adds and persists task titles in `localStorage`.
- **Smart lexer subtraction fix**: `count-1` now cleanly lexes as `Ident("count")`, `Minus`, `Number(1)` while preserving kebab-case identifiers like `slide-up` and `shadow-catcher`.
- **Zero `clippy` warnings**: resolved all warnings across `src/*.rs` (`CheckCtx` struct, `PageBodyResult` alias, `expr_to_static_css` cleanup, collapsible `if`s, explicit `#[allow(clippy::not_unsafe_ptr_arg_deref)]` on WASM C FFI exports) and upgraded CI to `cargo clippy --all-targets -- -D warnings`.

## v2.1.0 — 2026-12-24
**Hardening, security fixes, honest positioning, and CI upgrade.**
- **Security fixes**:
  - Fixed `import` and `prose (src: ...)` path traversal check in `src/main.rs` (`is_safe_relative_include`: rejects `..` across both `/` and `\`, absolute paths, drive prefixes, and symlink escapes via `canonicalize` + `starts_with`).
  - Replaced blacklist `is_safe_url` with a strict **allowlist** (`https:`, `http:`, `mailto:`, `tel:`, relative paths, `#`/`?`, safe raster `data:image/*;base64,...`).
  - Hardened `meta.fonts` with strict character sanitization + `html_escape`.
  - Hardened `is_css_func` against `;`, `{`, `}`, `<`, `>`, `\`, `expression(`, dangerous URI schemes, and unbalanced parentheses.
- **Zero `#5EEAD4` across ALL code paths (including `stage.js`, `mini3d.js`, `shader.js`, and CSS)**:
  - Replaced the final 14 occurrences in `stage_css` (`.sc-hud-dot`, `.sc-tb`, `.sc-pbtn.on`, `.sc-drop`, `.sc-file-btn`), `prose`, `heading`, `mini3d`, `shader`, and JS fallback color parsers with `var(--sc-accent,#38BDF8)` / `#38BDF8`.
  - Localized `card (mode: 3d)` expand button `title`/`aria-label` by `meta.lang` (no Russian tooltip on English pages).
  - Added generic `subsurface` material alias alongside `cream` and removed domain-specific comments.
- **Honest docs & WebGPU claim removal**:
  - Removed misleading `navigator.gpu.requestAdapter()` status spoofing (`WEBGPU` / `WEBGL2+WGPU`) — `activeBackend` now honestly reports `"WEBGL2"` until a real WGSL renderer exists.
  - Updated `SPEC.md`, `docs/compatibility.md`, `docs/mcp-app.md` (fixed `llms.txt` size claim), `docs/token-benchmark.md` (clarified comparison methodology), and `llms.txt` to describe Maxel accurately as a **zero-dependency declarative Web & optional WebGL2 DSL**.
- **CI & unit tests**:
  - Updated `.github/workflows/ci.yml` to run `cargo clippy --all-targets`, validate **all** `examples/*.maxel`, and build `wasm32-unknown-unknown`.
  - Added focused unit tests inside `src/codegen.rs` (`url_allowlist`, `css_func`, `meta_fonts`) and `src/main.rs` (`is_safe_relative_include` path traversal checks).

## v2.0.0 — 2026-12-24
**Universal Polish release — designed for every website, not just 3D.**
- **Zero remaining dark/neon hardcodes across ALL core UI nodes**:
  - Replaced legacy `#5EEAD4` dark preset default with balanced `#38BDF8`, and eliminated hardcoded `#09101d` / `#0a1626` / `rgba(94,234,212,...)` across `card (mode: 3d)`, `input (mode: 3d)`, `textarea (mode: 3d)`, `select (mode: 3d)`, `toggle`, `image (mode: 3d)`, `stage` fallback, and `<maxel-product>`.
- **Adaptive floating header (`header (floating: true)`)**:
  - Automatically switches to frosted light glass (`rgba(255,255,255,.84)`, dark `#0F172A` ink) over `section (theme: "light")` and frosted dark glass over dark sections, with single-row horizontal scroll on phones.
- **Editorial `tabs` (`variant: "pills" | "underline" | "swatches"`)**:
  - New `swatch: #HEX` prop on `tab` renders crisp colored dot indicators right inside the button, with light/dark section contrast support.
- **System theme (`theme { preset: "auto" }`) & true SVG `divider: wave`**:
  - `preset: "auto"` honors `@media (prefers-color-scheme: dark)` automatically (while respecting explicit `theme_toggle`).
  - `divider: wave` now renders a smooth inline SVG curve mask via `::before` instead of rounded corners.
- **Built-in mobile responsiveness & accessibility defaults**:
  - Added global `@media (max-width: 720px)` polish (safe `pin`/`horizontal` fallback, compact header pill, responsive table & section padding) and `:focus-visible` outlines using `--sc-accent`.
- **New zero-3D flagship example**: `examples/landing_v2.maxel` (`preset: "auto"`, floating HUD, swatch tabs, SVG wave divider, minimal table, `stage: 0 B`).
- **Updated VS Code snippets** for v2.0 (`mx-app`, `mx-tabs-swatches`, `mx-table-minimal`, `mx-header-float`, `mx-card3d`, `mx-motion`).

## v1.10.0 — 2026-12-24
- **Theme-aware `table` overhaul (`variant: "minimal" | "striped" | "cards"`)**:
  - **2D tables default to `minimal`**: transparent background, clean `1px solid` horizontal dividers, `tabular-nums`, automatic right-aligned numeric cells (`sc-num`), soft full-row hover highlight — and **3× fewer DOM nodes** (no `.sc-cell-in` / `.sc-cell-tx` wrappers in 2D mode).
  - **Zero dark/neon hardcodes**: removed `#0D1320`, `#EAF0FA`, `#93A0B8`, `#fff`, and `#5EEAD4` from both 2D and 3D tables; tables now honor `bg`, `color`, `border`, `radius`, `pad` props directly and automatically flip to crisp dark-on-light inside `section (theme: "light")`.
- **Global `--sc-accent` (zero hardcoded `#5EEAD4`)**:
  - Emits `--sc-accent` from `theme.accent` on `:root` and replaces hardcoded neon `#5EEAD4` / `rgba(94,234,212,...)` across `.sc-exp-btn`, `.sc-expanded-card`, `.sc-exp-close`, `image (mode: 3d)`, `table (mode: 3d)`, `body` radial glow, `<maxel-product>`, and WebGL fallback UI.
- **Non-overlapping `::before` section dividers & compact rhythm**:
  - `section (divider: diagonal | chevron | wave)` now renders via `::before` (`transform: translateY(-99%)`) instead of negative `margin-top` / `clip-path` on the section itself — never clips content or buttons from the preceding section.
  - Added `section (compact: true)` and `section (maxHeight: N)` for crisp single-viewport editorial cadence (`~760–860px`).

## v1.9.0 — 2026-12-24
- **Hero-only instance decorations (`onlyHero: true` / `perInstance: false`)**:
  - Mark `shape` nodes (ribbons, droplets, splashes, halos) with `onlyHero: true` so multi-instance scenes (`instances: 3` or `5`) render the decorative elements **only on the center hero object**, keeping flanking instances razor-clean with zero overlapping ribbon clutter.
- **Independent lid/cap laser stamp texture (`capMap` / `lidMap`)**:
  - New `capMap: "assets/lid_stamp.png"` (texture unit `5`, `uCapTex`) stamps crisp laser markings, dates, or logos onto flat horizontal caps (`abs(N.y) > 0.80`) on top of `chrome` while attenuating metal reflection under opaque ink (`metal *= 1.0 - alpha * 0.92`).
- **Organic liquid geometry (`op: splash` & `op: blob` + `width`)**:
  - `op: splash` renders a wide undulating milk/caramel splash ribbon (`width: 1.85` default, sinusoidal thickness modulation, rounded hemispherical end caps).
  - `op: blob` creates organically squashed, glossy liquid droplets with smooth normal shading.
- **Continuous cross-chapter `motion` interpolation (`gapBlend`)**:
  - When scrolling across intermediate sections without their own `motion` block, `tickMotions` now smoothly `smoothstep`-interpolates numeric transforms (`x`, `y`, `z`, `scale`, `rotX/Y/Z`, `explode`, `instances`) between the previous completed and next upcoming `scroll("id")` chapters — **zero dead zones**.
- **Floating HUD header, auto-synced chapter counter & micro-polish**:
  - `header (floating: true)` emits a centered glass-pill HUD island (`position: fixed`, `border-radius: 999px`).
  - `updateHeaderTheme` automatically tracks `data-active-sec`, `data-active-idx`, `.is-active` / `aria-current="true"` on nav links, and updates every `chapter` node (`<span data-sc-chapter>01 / 06</span>`) with **zero JS**.
  - Added `section (divider: diagonal | chevron | wave)` CSS transitions, `scroll_cue "Scroll"` breathing indicator, and opt-in `meta { cursor: true }` magnetic ring cursor (auto-disabled on touch & reduced-motion).

## v1.8.0 — 2026-12-24
- **True energy-conserving PBR & baked studio softbox environment (`uEnvTex`)**:
  - Replaced analytical 6-panel `sampleEnv` with a single-fetch **256×128 baked high-contrast studio softbox texture** (dark hall `#090E18` + 4 vertical strip lamps + overhead dome) generated once at startup — crisp metallic reflections with lower per-pixel GPU cost.
  - Fixed metallic energy conservation (`1.0 - metal` instead of `1.0 - metal * 0.75`) so `chrome` lids and rims have zero plastic white diffuse wash.
  - Switched `lidRings` and radial `brush` anisotropy to **`vLocalPos`** so stamped rings stay locked to the lid under `rotZ` tilt and multi-instance offsets.
  - Added `paper` and `litho` material presets for matte/semi-gloss coated labels (`src/checker.rs` + `MAT_PRESETS`).
- **Balanced `cream` SSS shader & living flattened ribbon (`op: tube`)**:
  - Replaced additive blowout in `material: cream` with `mix(shadowCol, liveCream, pow(wrap, 0.88))` + crisp `wetSpec` highlight — deep warm cream shadows with zero chalky `#FFFFFF` clipping.
  - Upgraded `pushTubeSpiral` to **parallel-transport (Bishop) frames** (zero twists), **flattened ribbon cross-section**, tapered ends, and **rounded hemispherical caps**.
  - Added `uTime` living liquid vertex ripple on `cream` geometry and **smooth GPU uniform color lerp (`uCreamCol`)** when switching flavor tabs — **zero geometry rebuild**.
- **Smooth `instances: 1 → N` spread & compositor-friendly occlusion cull**:
  - Side instances now slide and scale smoothly out from behind the center object via `sSpread` (instead of popping instantaneously), preserving configured instance counts up to `5` (`lastMultiInst`).
  - Added **occlusion cull** (`isOccluded`, checked every `120 ms`, ignoring `z-index: 0/1` behind-stage layers) so full-screen opaque sections skip WebGL rendering entirely.
  - Kept `SMOOTH_SCROLL` strictly opt-in (`meta { smooth: true }`, auto-off inside `iframe`) so default scrolling stays on the browser's native compositor thread.

## v1.7.0 — 2026-12-24
- **Procedural 3D ribbons & droplets inside `stage`**:
  - New `shape` operations: `op: tube` / `op: swirl` (3D helical ribbon with `orbit`, `radius`, `coils`, `size`) and `op: sphere` / `op: drop` (smooth spheres/droplets with `radial: N`) living inside the **same single 3D WebGL2 scene** as your product.
- **Subsurface `cream` PBR material, direct-pass ACES Filmic & concentric lid rings**:
  - New `material: cream` shader mode with wrap-lighting subsurface scattering and wet dual-lobe clearcoat gloss.
  - Direct-pass (non-FBO / `alpha: true`) **ACES Filmic tone-mapping + sRGB encode** right inside `SCENE_FS` so transparent scenes look crisp and cinematic without post-processing overhead.
  - Procedural **concentric stamped rings** on flat metallic (`chrome`) lids for realistic tin-can macro highlights.
- **Declarative `revealAt` pin-section choreography**:
  - Any node inside a `section (pin: true)` can declare `revealAt: 0.25` (`0.0..1.0`) to smoothly fade and slide in at that exact scroll progress (`--sc-pin-p >= 0.25`) — zero JS required.
- **New flagship showcase**: `examples/product_3d_v17.maxel` combining UV lathe can, `layer: behind` giant poster title, 3D `op: tube` cream ribbon, 6 `op: drop` droplets, 3 chained `motion` chapters (`rotZ`, `explode`, `instances: 1 → 3`), `revealAt` callouts, and 1-click `tab (on select { ... })` flavor switcher.

## v1.6.5 — 2026-12-24
- **Hero scroll progress fix (`scrollY = 0` → `0.0`)**: Above-the-fold sections (`s.top < vh * 0.95`, such as `hero`) now compute exit progress `(sy - s.top) / height`, so objects start cleanly front-facing at `0.0` instead of `0.54` (`+80°`).
- **Windows `maxel dev` / `maxel snap` socket stability fix**: Explicitly calls `stream.set_nonblocking(false)` on every accepted `TcpStream` before reading requests (accepted sockets on Windows can inherit non-blocking mode from the listener, causing `WouldBlock` → empty response / `ERR_SOCKET_NOT_CONNECTED`).
- **Editorial camera & 3D pose controls**:
  - Added `rotZ` support with smooth `lerp` in `stage.js` (`makeStageModel(..., sRotZ)`) for natural tilted poster framing.
  - Added `camera (target: (x, y, z))` in `StageSpec` & `stage.js` (`mat4Look(..., cfg.camTarget)`) and relaxed `effPitch` clamp (`-0.3 .. 1.25`).
- **Planar cap UVs on `lathe` + dynamic `instances` + `tab on select`**:
  - Flat `lathe` segments (`|r1 - r0| > |y1 - y0| * 1.5`) now compute planar circular UVs (`0.5 + x/(2*rMax), 0.5 + z/(2*rMax)`) for crisp round lid textures and date stamps.
  - `motion` keyframes now support `instances: 1..5` (e.g., `1` can in Hero → `3` cans in Finale).
  - `tab "Label" (on select { ... })` triggers reactive state updates on the same click as switching tabs (eliminates duplicate switcher buttons).
  - `mini3d.js` now hides its full-screen overlay (`visibility: hidden`) whenever no `mini3d` cards are in the viewport, freeing compositor overhead on sections without `mini3d`.

## v1.6.4 — 2026-12-24
- **Symmetric 4-part `explode`**: Replaced `Math.max(0, ...)` vertical offset with centroid-relative displacement (`dy = c[1] - midY`), so top lids lift UP, bottom lids drop DOWN, and body/core parts separate evenly around the center.
- **Alpha-blended contact shadow (`floor: shadow-catcher`)**: Enabled `BLEND` + `depthMask(false)` during the shadow-catcher floor pass, positioned right beneath the floating stage assembly (`y = -0.80`), so transparent/brand-colored scenes get grounded contact shadows without black boxes.
- **Unified `requestAnimationFrame` ticker (`window.__MAXEL_TICK__`)**: Consolidated `tickMotions`, `stage.js`, `mini3d.js`, and `shader.js` into a single shared rAF loop (with clean early-returns on `document.hidden` and idle skip, zero duplicate rAF chains!).
- **Crisp default `table` contrast**: Explicitly set `color`, `thead` background, and transparent `tr`/`td` backgrounds in both light and dark themes so table rows never become white-on-light-gray or dark-on-dark.

## v1.6.3 — 2026-12-24
- **Critical bugfix — multi-motion timeline conflict**:
  - Previously, multiple `motion` blocks targeting the same 3D object (`target: "can"`) unconditionally overwrote `motionTargets[target]`, leaving the object frozen in the last block's `at 0%` pose.
  - `tickMotions` now groups timelines by target and prioritizes: 1) active `scroll("section")` (`0 < t < 1`), 2) playing `timer`/`pointer`/`auto`, 3) last completed `scroll` (`t >= 1`), 4) first timeline — so multi-chapter choreography works seamlessly.
  - Cached `resolveDomTargets` in `domTargetCache` (eliminates ~180 `querySelectorAll` calls/sec for 3D targets with no DOM node).
- **Smooth iframe scrolling & adaptive header theme**:
  - Automatically disables JS `SMOOTH_SCROLL` inside `iframe` (`window.self !== window.top`) so preview wrappers keep native compositor scrolling without jitter.
  - Added `section (theme: "light" | "dark")` to automatically update `data-hdr-theme` on `<header>` as you scroll over cream/dark chapters.
- **Native living stage physics, instances & 6-panel PBR env**:
  - Added `stage` props `idle: float` (subtle `sin(t)` levitation), `tilt: true | 0.25` (smooth pointer parallax), and `instances: 1..5` (render a product trio from a single WebGL context and assembly).
  - Upgraded `sampleEnv` to a 6-panel studio softbox environment (key, fill, rim, overhead strip, horizon wrap, cool strip) plus dual-lobe clearcoat and subtle radial brushed-metal micro-anisotropy on metallic rims.
  - Quantized `sigKey` pointer coordinates so idle-frame skip actually triggers when `tilt` is off or mouse jitters by < 1%.

## v1.6.2 — 2026-12-24
- **Frame-rate-independent smooth scroll & cached layout geometry**:
  - Replaced fixed `0.14` lerp in `SMOOTH_SCROLL` with exponential `dt`-dependent damping (`1 - Math.exp(-10.5 * dt)`) so 60/120/144 Hz monitors scroll identically.
  - Cached `pin`, `section`, and `reveal` offsets (`rebuildScrollCache` on load/resize only) — **zero `getBoundingClientRect()` calls per scroll tick**.
- **WebGL2 GPU & CPU optimizations**:
  - Cached all uniform locations (`uLoc` Map in `stage.js`, hoisted uniforms in `mini3d.js` and `shader.js`) — zero string lookups per frame.
  - Skipped offscreen HDR `fboScene` render-target pass whenever `bloom == 0 && vignette == 0 && grain == 0` (direct screen rendering even outside `alpha: true`).
  - Enabled `EXT_texture_filter_anisotropic` (up to `8×`) and hardware `SRGB8_ALPHA8` color space in `createGlTexFromImage` (removed manual double `pow(rgb, 2.2)` in `SCENE_FS`).
  - Added idle-frame skip in `stage.js` when `!spinning && !dragging && !hasMovingMt && !texDirty` and signals are unchanged.
- **Correct model-matrix motion & layered poster z-index**:
  - Applied `mt.x / mt.y / mt.z / mt.scale` directly to `uModel` (`stageXf`) instead of distorting `vp` (keeps `uCamPos` highlights accurate), with smooth exponential `lerp` across motion chapter boundaries to eliminate snaps.
  - Added `section (layer: behind | front)` (`z-index: 0` behind `stage "backdrop"` at `z-index: 1`, normal sections at `z-index: 2`, `front` at `z-index: 3`) and explicit `z-index` on `pin` wrappers.

## v1.6.1 — 2026-12-24
- **Perf & Scroll Consolidation**:
  - Removed unnecessary `backdrop-filter: blur(12px)` from every `badge` node (eliminates heavy Chromium compositor stalls over live WebGL canvases during scroll).
  - Consolidated `scroll` listeners in `app.js` into a single rAF-throttled handler (`runScrollWork`) and removed redundant scroll/wheel listener wiring.
  - Added `document.hidden` pause guards on `stage.js`, `mini3d.js`, and `shader.js`, plus `IntersectionObserver` pause on `shader.js` and `anyVisible` scissor bypass on `mini3d.js`.
  - Capped WebGL backing DPR at `1.5` (instead of `2.0`) across `stage.js`, `mini3d.js`, and `shader.js` for dramatically lower fill-rate cost on full-page transparent backdrops.
- **3D Choreography, UV & Reliability Fixes**:
  - Fixed `pushLathe` UV orientation (counter-clockwise, centered at `u = 0.5` facing `+Z`) so wrap-around labels read cleanly left-to-right without horizontal mirroring.
  - Added `mt.x / mt.y / mt.z / mt.scale` camera/model transforms in `stage.js` so `motion` can move and scale the 3D scene smoothly across chapters (left/right/close-up), not just `rotY/rotX/explode`.
  - Disabled blocking `wheel` zoom capture on `stage "backdrop"` canvases so page scroll never gets trapped.
  - Added progressive-enhancement `html.sc-js` gate (with `1.5s` fallback) for `data-sc-reveal` so hero content is never stuck hidden if `app.js` loads slowly or fails.
  - Updated `maxel dev` rebuild log to print exact separate sizes (`stage.js`, `mini3d.js`, `shader.js`) matching `maxel build`.
  - Added brief post-shutdown socket drain in `maxel dev` / `maxel snap` HTTP handlers to further harden Windows `Connection: close` responses.

## v1.6.0 — 2026-12-24
- **UV texture mapping on procedural 3D shapes**: `shape (op: lathe | bevel | extrude, map: "assets/label.png", roughnessMap: "...", bumpMap: "...", bumpScale: 0.65)` adds cylindrical/planar UVs, cached `Image()` texture loading, and true-color vertex base when `map:` is set — real product labels without Blender.
- **Transparent full-page `stage "backdrop"`**: Supports `alpha: true`, `bg: transparent`, `env: light | studio | dark` (softbox reflections tuned for bright/colored backgrounds), and `hint: false | "text"`. Auto-defaults `grain: 0`, `vignette: 0`, `bloom: 0`, and `floor: void` when transparent. `COMP_FS` now preserves real alpha transparency.
- **Custom GLSL `shader` node**: Declarative WebGL2 fragment shader canvas (`shader ribbon (height: 240, alpha: true, speed: 1.4, color: state.col, frag: """...""")`) with `vUv`, `uTime`, `uScroll`, `uMouse`, `uResolution`, and live-reactive `uColor`. Emits `0 B` (`shader.js`) when unused.
- **Expanded `mini3d` primitives & light-theme adaptation**: Added 5 product primitives (`can`, `lid`, `bottle`, `box`, `swirl` / `ribbon`) alongside `orb`, `prism`, `ring`, `core`, `capsule`, plus `frame: false`, `bg:`, and brighter light-theme shading.
- **Scroll choreography primitives**: `section (full: true, pin: true, pinHeight: 200vh, horizontal: true, reveal: clip-up | clip-circle | fade)`, chapter-local `motion` `trigger: scroll("sectionId")`, and opt-in `meta { smooth: true }` inertia scroll (zero Lenis dependency, respects `prefers-reduced-motion`).
- **Clean modern 3D UI defaults**: `card (mode: 3d, expandable: false)` omits the `⤢` expand button; `heading (mode: 3d, style: clean | editorial, glow: none)` removes WordArt plastic extrusion/glow.
- **Bugfixes & CLI accuracy**:
  - `maxel build` now prints exact separate byte sizes (`stage.js` | `mini3d.js` | `shader.js`) instead of summing them under `stage.js`.
  - `maxel dev` & `maxel snap` now return `204 No Content` for missing `/favicon.ico`, add `.ico` MIME type, enable `TCP_NODELAY`, and `flush()` + `shutdown(Write)` before closing sockets to prevent Windows `ERR_SOCKET_NOT_CONNECTED`.
  - Fixed `aspect-ratio` quote stripping (`"4/3"` → `4/3`) on `mini3d` & `stage`, generic `width` prop emission, `position: relative; z-index: 2` on `section`, immediate above-the-fold `data-sc-reveal` trigger, and `Math.max(mtExplode, stExplode)` so interactive button `explode` and scroll `motion` work together.
- **New showcase**: `examples/promo_v16.maxel` + `examples/assets/can_label.png` (`163.8 KB` total uncompressed).
- **VS Code extension synced to v1.6.0**.

## v1.5.0 — 2026-12-24
- **One-line Light/Dark `theme_toggle`**: Accessible button with Sun/Moon icon persisted site-wide (`maxel:site:theme`), zero-flash boot script, and clean dark/light CSS overrides (header, footer, cards, prose, code blocks).
- **`for`/`each` loading skeletons & `empty:` states**: Automatic pulsing `.sc-for-skel` cards while `S[name + "_loading"]` is true, and centered `.sc-for-empty` message via `empty: "No items match."`.
- **Build-time Markdown file loader**: `prose (src: "assets/guide.md")` reads `.md` files directly during preprocessing and tracks them for live reload in `maxel dev`.
- **Upgraded demos**: `examples/docs_site.maxel` now loads `examples/assets/guide.md` and includes `theme_toggle`; `examples/crm.maxel` adds `empty:` state on search.
- **VS Code extension synced to v1.5.0** (`theme_toggle`).

## v1.4.0 — 2026-12-24
- **Multi-threaded `maxel dev` server**: Spawns a lightweight thread per connection (eliminates `ERR_SOCKET_NOT_CONNECTED` on parallel browser loads), reads HTTP headers until `\r\n\r\n`, shares SSE clients via `Arc<Mutex<_>>` with automatic dead-socket pruning, watches entry files + imported `.maxel` files + `assets/*`, and parses `--backend`.
- **Compile-time `import "relative/path.maxel"`**: Recursive file inclusion with cycle/duplicate prevention (canonical path set, depth cap 16) working across `check`, `stats`, `build`, `snap`, and `dev`.
- **Native XSS-safe Markdown `prose` / `markdown` blocks** + triple-quoted raw strings `"""..."""`: Pure-Rust zero-dependency Markdown renderer (headings, bold, italic, inline code, fenced code blocks, lists, blockquotes, horizontal rules, and `is_safe_url()` links) with `.sc-prose` light/dark typography.
- **New demo**: `examples/docs_site.maxel` + `examples/parts/cards.maxel` (editorial light theme, `0 B` WebGL).
- **VS Code extension synced to v1.4.0** (`import`, `prose`, `markdown`).

## v1.3.0 — 2026-12-24
- **Reusable compile-time `component` blocks**: `component StatCard(label, value, tone) { ... }` expands cleanly anywhere inside `page` or nested components (depth cap 8) with **zero runtime overhead**. Substitutes both `{param}` string interpolations and bare expression identifiers.
- **Native `if <cond> { ... } else { ... }` template blocks**: Compiles to `display: contents` wrappers (never breaks CSS Grid/Flexbox layouts) with reactive `show:` toggling.
- **Static initial `show:` evaluation (zero FOUC)**: `is_initially_false()` now evaluates `!state`, `==`, `!=`, `<`, `>`, `<=`, `>=` against initial state values (e.g. `show: count >= 1`, `show: !yearly`, `if yearly { ... } else { ... }`).
- **WASM Studio English default + `EN | RU` toggle**: Clean English default UI for international visitors with a 1-click `RU` switcher.
- **New example**: `examples/components.maxel` (pure 2D light theme, `0 B` WebGL).
- **VS Code extension synced to v1.3.0** (`component`, `if`, `else`).

## v1.2.1 — 2026-12-24
- Fixed `2D ↔ 3D` Studio slider (`maxel-depth` `postMessage` listener) and safe `toB64u` loop in `play/index.html`.
- Hardened `is_safe_url()` (strips control chars/whitespace; applied to `form action`, `meta` URLs, and `<maxel-app src>`), case-insensitive `</script>`/`</style>` escaping, and dual `cssIntegrity`/`jsIntegrity` for `bootstrap`/`leaflet`.
- Gated `form_success`/`form_error` on `AN_CFG.forms`, added `unsafe-route` warning, `.sc-th-sort` on 3D tables, and `.glb`/`.gltf`/`.jpg`/`.woff2` MIME types.

## v1.2.0 — 2026-12-24
- **`--target mcp-app` single-file widget output**: `maxel build app.maxel --target mcp-app -o widget.html` compiles any `.maxel` app into a self-contained HTML widget with `window.__MAXEL__.mcp.{send, notify}` JSON-RPC bridge for MCP hosts (Claude, Cursor, Antigravity, VS Code).
- **Strict opt-in analytics + provider adapters**: `track()` is now a complete no-op when no `analytics { ... }` block is declared (zero background writes or calls). Added 1-line opt-in adapters: `plausible`, `umami` (`umamiHost`), `fathom`, and `posthog` (`posthogHost`).
- **AI Agent Kit (`llms.txt` + `docs/mcp-app.md` + `docs/token-benchmark.md`)**: Compact single-fetch spec hosted at `https://meexss.github.io/maxel/llms.txt` plus real measured source-vs-output token comparisons.
- **Shareable Studio URLs (`play/index.html`)**: Native `CompressionStream('deflate-raw')` URL `#code=` sharing with UTF-8 fallback.
- **VS Code extension synced to v1.2.0**: Added `use`, `analytics`, `fetch`, `api`, `persist`, `for`/`each`, `icon`, `chart`, `alert`, `modal`, `drawer`, `tabs`/`tab`, `toast`, and `{u.field}` interpolation highlighting.

## v1.1.0 — 2026-12-24
Security hardening & P0 bugfix release driven by the 3-subagent audit ([audit-v1.0.md]):
- **Security:**
  - Fixed path traversal in `maxel dev` (`canonicalize()` + `..` rejection) and `page.route` sanitization.
  - Eliminated DOM XSS in Analytics Inspector (`escHtml` on all dynamic values) and `<maxel-product>` Web Component (safe DOM APIs + URL guard).
  - Escaped `</script>` and `</style>` in `compile_inline_html` (WASM) and HTML-escaped `<html lang="...">`.
  - Added `is_safe_url()` rejecting `javascript:`, `vbscript:`, `data:text/html`, and `data:image/svg`.
  - Applied `integrity` (SRI) across all 8 built-in CDN presets (`bootstrap`, `tailwind`, `lucide`, `chart.js`, `htmx`, `alpine`, `leaflet`, `bootstrap-icons`).
  - Added cycle detection & 500k vertex budget in the `.glb` loader (`stage.js`).
- **Critical bug fixes:**
  - `state ... persist` now uses a site-wide key (`maxel:site:<key>`) so carts/state persist across `/`, `/catalog/`, `/cart/`.
  - `on click` buttons inside `for`/`each` loops now fire reliably via document-level event delegation (`data-sc-click-id`).
  - `Chart.js` and `Lucide` initialization now retries reliably instead of a fragile `60ms` `setTimeout` race (and safely formats non-6-digit hex colors).
  - `class:` on `input`/`textarea`/`select` now attaches directly to the inner control so Bootstrap `class: "form-control"` renders properly.
  - Internal `link (href: "/404")` resolves to `404.html`; `modal` and `drawer` interpolate `{state}` in titles, emit initial `hidden` when closed, and handle `Escape` via a top-of-stack closer.
  - Fixed `theme.*` JS string escaping (`json_escape`), 3D `table` retaining `sortable`/`search`, `invalid-identifier` error on hyphenated state/fetch/api names, false warning on `form (state: prefix)`, `AN_CFG.forms` check, `outbound_click` protocol check, and `Escape` close on Analytics Inspector.
  - Upgraded `maxel snap` to serve from an ephemeral `127.0.0.1` HTTP server (so `fetch("assets/...")` works!), wait for async assets (`--virtual-time-budget=3500`), and exit `1` on failure.
  - Added `maxel --version` / `-V` / `-v`, strict `--template` validation in `maxel init`, proper exit `1` in `maxel stats` on semantic errors, and fixed `PRESETS.ecom` in `play/index.html` to valid v1.1 Maxel syntax.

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
