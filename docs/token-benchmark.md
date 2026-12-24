# Token Efficiency Benchmark (Measured on Maxel v1.2.0)

Measured directly with `maxel build examples/<name>.maxel --target mcp-app` (`approx_tokens = bytes / 4`, standard rough English/code heuristic).

| Example App | `.maxel` Source | Est. Source Tokens | Compiled Single-File HTML | Est. Output Tokens | Expansion |
|---|---:|---:|---:|---:|---:|
| `blog.maxel` (editorial blog, FAQ, form, alert) | `4,092 B` | `~1,023` | `55,470 B` | `~13,868` | **13.6×** |
| `bootstrap.maxel` (Bootstrap 5 corporate site) | `4,275 B` | `~1,069` | `56,669 B` | `~14,167` | **13.3×** |
| `dashboard.maxel` (KPI cards, Lucide, Chart.js, table) | `4,585 B` | `~1,146` | `61,090 B` | `~15,272` | **13.3×** |
| `app.maxel` (tabs, modal, toast, persist, fetch, for) | `4,309 B` | `~1,077` | `60,854 B` | `~15,214` | **14.1×** |
| `crm.maxel` (API, JSON form, drawer, search/sort, analytics) | `6,512 B` | `~1,628` | `67,011 B` | `~16,753` | **10.3×** |

### Honest Methodology Note
- `single-file HTML` includes Maxel's full inlined CSS animations, reactive runtime, form/API helper, and (for `crm.maxel`) the opt-in Analytics Inspector.
- Note that this table measures **`.maxel` source vs. Maxel's own compiled self-contained HTML** (not vs. hand-written HTML, Alpine, Svelte, or React).
- All 5 examples emit **0 bytes of WebGL/3D**.
- Total compile time for `dashboard.maxel --target mcp-app`: **`1.75 ms`**.
- Reproduce locally:

```bash
maxel build examples/dashboard.maxel --target mcp-app -o widget.html
```

An LLM authoring `.maxel` writes **~1,000–1,600 tokens** for a complete, validated interactive app — and the zero-dependency Rust compiler deterministically handles HTML escaping, ARIA attributes, CSS rules, reactive bindings, `localStorage` persistence, and `</script>` safety.
