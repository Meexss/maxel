# Building MCP App Widgets with Maxel (`--target mcp-app`)

**Maxel v2.1** compiles any `.maxel` source file into a **single, self-contained HTML widget** with all CSS, JS, and optional WebGL2 runtimes inlined and `</script>`/`</style>` escaped.

This is built directly for **MCP Apps** — MCP servers that return interactive HTML widgets inside Claude, Cursor, Antigravity, or VS Code.

## 1. Compile a Single-File Widget

```bash
maxel build examples/dashboard.maxel --target mcp-app -o widget.html
```

Or check visually with headless Chrome:

```bash
maxel snap examples/dashboard.maxel -o widget-preview.png --json
```

## 2. Host Bridge (`window.__MAXEL__.mcp`)

Every compiled Maxel app exposes a lightweight JSON-RPC bridge so interactive buttons/forms can notify the parent MCP host:

```js
window.__MAXEL__.mcp.send("approve_order", { order_id: 42 });
window.__MAXEL__.mcp.notify("ui/resize", { height: 520 });
```

## 3. Example Python MCP Server Tool

```python
from pathlib import Path
import subprocess

def render_dashboard_widget(maxel_file: str) -> str:
    out = Path("/tmp/maxel_widget.html")
    subprocess.run(["maxel", "build", maxel_file, "--target", "mcp-app", "-o", str(out)], check=True)
    return out.read_text(encoding="utf-8")
```

## Why Maxel for MCP Apps?
- **Compact prompt surface** (`llms.txt` is ~5 KB) — LLMs write valid declarative `.maxel` UI/3D specs with far less boilerplate than a React + bundler setup.
- **Compiler-verified before rendering** (`maxel check --json` catches typos, missing state, and invalid identifiers in milliseconds).
- **Zero bundler / zero `node_modules`** — one pure-Rust binary (or `play/maxel.wasm` right in the browser).
- **Safe inline output** — escapes `</script>`/`</style>`, rejects `javascript:` URLs, escapes all HTML interpolations and Analytics Inspector strings.
