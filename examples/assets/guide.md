# Build Docs & Apps in One Readable Stack

Maxel v1.5 loads real Markdown files via **`prose (src: "assets/guide.md")`**, adds a one-line **persistent `theme_toggle` (Light / Dark)**, and gives every **`for` loop** automatic **loading skeletons & `empty:` states**.

> No MDX bundler. No Vite plugin chain. Pure Rust compiling clean static HTML in **~2 milliseconds**.

## Quick Start

```bash
cargo install maxel
maxel init my-docs --template blog
maxel dev my-docs/app.maxel -o dist -p 4173
```

## What's New in v1.5

- **`theme_toggle "Theme"`** — accessible Sun/Moon switcher persisted site-wide in `localStorage` (`maxel:site:theme`) with zero-flash boot script.
- **`for ... (empty: "Nothing matched.")`** — built-in pulsing loading skeleton while `fetch` runs and clean empty state when filters return 0 results.
- **`prose (src: "assets/guide.md")`** — author real `.md` files and watch them live-reload in `maxel dev`.
- **Previously in v1.4:** multi-file `import`, inline `prose` Markdown, and multi-threaded `maxel dev`.
