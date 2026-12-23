# Spatial E-Commerce with Maxel v0.10

Maxel turns product grids into interactive spatial storefronts with **zero WebGL context limits**, **zero npm dependencies**, and **built-in conversion events**.

## 1. Multi-Viewport `mini3d` Inside Product Cards

Instead of spawning 12 separate `<canvas>` WebGL contexts (which crashes mobile browsers), Maxel renders **all** `mini3d` widgets on a single shared GPU context using `gl.scissor` / `gl.viewport`:

```maxel
card (mode: 3d, depth: 14, tilt: 12, hover: { scale: 1.06 }, glow: #5EEAD4) {
  badge "AUDIO · HIT" (radius: 999)
  mini3d (mesh: "orb", material: glass, color: #5EEAD4, follow: pointer, ratio: 16/10)
  heading "Aether Pod Pro" (level: 3, size: 22)
  button "Add to cart" (on click { cart += 1 })
}
```

Available meshes: `orb`, `prism`, `ring`, `core`, `capsule`.  
Available materials: `glass`, `gold`, `chrome`, `emissive`, `carpaint`.  
Available triggers: `follow: pointer | scroll | timer`.

Clicking `⤢` (or double-clicking any 3D card) expands the card **nearly fullscreen** (`92vw / 90vh`), and the live `mini3d` viewport automatically renders on top inside the modal.

## 2. Drop-in `<maxel-product>` Web Component

Works in **Shopify, WooCommerce, Tilda, Next.js, Vue, Svelte, or plain HTML**:

```html
<script src="https://your-cdn/maxel-embed.js" defer></script>
<maxel-product
  src="https://your-cdn/product.webp"
  title="Aether Pod Pro"
  price="24 990"
  currency="₽"
  accent="#5EEAD4"
  href="/checkout/aether-pod">
</maxel-product>
```

## 3. Built-in Zero-Tracker Analytics (`maxel:event`)

Maxel ships **zero external trackers**. It emits local DOM `CustomEvent("maxel:event")` events you can pipe straight into GA4, GTM, Plausible, or PostHog:

```js
window.addEventListener("maxel:event", ({ detail }) => {
  // detail = { name: "card_hover_ms" | "depth_change", data: {...}, ts: ... }
  console.log(detail);
});
```

## 4. Developer Tools

- `maxel dev app.maxel -p 4173` — live rebuild in ~5 ms with automatic **SSE hot reload** (`/__maxel/events`).
- `maxel stats app.maxel [--json]` — counts pages, states, nodes, 3D stages, `mini3d` widgets, and flags missing SEO metadata / `alt` text.
