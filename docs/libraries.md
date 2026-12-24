# Using External Libraries in Maxel (`use` & `class:`)

Maxel is a **general-purpose AI-native web language**. You do not need `npm`, Webpack, or Vite to use popular CSS/JS libraries — declare them with a single `use` line at the top of your `.maxel` file.

If you do **not** declare any `use` line, Maxel emits **0 extra bytes** of external dependencies.

## Built-in Presets

| Declaration | Loads |
|---|---|
| `use "bootstrap"` | Bootstrap 5.3.3 CSS + JS bundle |
| `use "bootstrap-icons"` | Bootstrap Icons 1.11.3 |
| `use "tailwind"` | Tailwind CSS Play CDN |
| `use "lucide"` | Lucide Icons + auto `lucide.createIcons()` |
| `use "chart.js"` (or `"charts"`) | Chart.js 4.4.4 + auto-init for `chart` nodes |
| `use "htmx"` | HTMX 2.0.3 |
| `use "alpine"` | Alpine.js 3.14.3 |
| `use "leaflet"` | Leaflet 1.9.4 CSS + JS |

## Custom CDN or Local Files

```maxel
use "https://cdn.example.com/lib.css"
use "https://cdn.example.com/lib.js" (integrity: "sha384-...")
use "assets/custom.css"
use "assets/widget.js"
```

Local files under `assets/` are automatically copied into `dist/assets/`.

## Passing Native Library Classes (`class:`)

Any Maxel node accepts `class: "..."` to apply Bootstrap, Tailwind, or custom CSS classes directly:

```maxel
use "bootstrap"

page "/" {
  button "Save changes" (class: "btn btn-primary btn-lg", on click { saved = true })
  card (class: "card shadow-sm p-4 bg-white") {
    heading "Clean 2D Card" (level: 3, class: "h5 fw-bold")
  }
}
```

## Theme Presets

Use ordinary, clean light themes with one line (3D is strictly optional):

```maxel
theme {
  preset: "light"        // or: "minimal" | "corporate" | "bootstrap" | "editorial" | "dark"
  accent: #2563EB        // override any token
}
```
