# API Calls, Forms & Built-in Analytics (v0.14)

Maxel v0.14 ships with zero-dependency primitives for real web apps — no Axios, no React Hook Form, no Google Tag Manager, and **0 bytes of 3D code**.

## 1. Loading Data (`fetch`)

```maxel
fetch users from "https://api.example.com/users" (
  limit: 20,
  method: "GET",
  headers: { "Accept": "application/json" },
  query: { role: "active" },
  timeout: 8000,
  cache: true
)
```

Auto-registered reactive states:
- `users` — array result (bound to `for u in users { ... }`)
- `users_loading` — boolean
- `users_error` — error message string
- `users_status` — HTTP status code (`200`, `404`, ...)
- `users_ms` — response latency in milliseconds

Trigger a manual refresh from any button:

```maxel
button "Refresh" (refresh: users)
```

## 2. Reusable Endpoints (`api`)

```maxel
api sendPing "https://api.example.com/health" (
  method: "GET",
  headers: { "X-Client": "maxel" },
  timeout: 5000,
  retries: 2
)

button "Ping" (call: sendPing)
```

Auto-registered states: `{name}_loading`, `{name}_error`, `{name}_status`, `{name}_ok`, `{name}_data`, `{name}_ms`.

JavaScript helper exposed on every page:

```js
await window.__MAXEL__.api.call("sendPing");
await window.__MAXEL__.api.post("/api/leads", { email: "hi@acme.com" });
await window.__MAXEL__.api.get("/api/items");
await window.__MAXEL__.api.put("/api/items/1", { name: "Updated" });
await window.__MAXEL__.api.patch("/api/items/1", { active: true });
await window.__MAXEL__.api.delete("/api/items/1");
```

## 3. Production Form Submission (`form`)

```maxel
form (
  action: "https://api.example.com/leads", // or "mock:/api/leads" for offline demos
  method: "POST",
  format: "json",                          // "json" | "form" (FormData)
  headers: { "X-Source": "landing" },
  reset: true,
  state: lead,                             // lead_loading, lead_ok, lead_error, lead_status, lead_ms
  track: "lead_form",
  on success { sent += 1 toast_open = true },
  on error { err_open = true }
) {
  input "Email" (type: email, name: "email", required: true)
  button "Send" (type: submit)
}
```

## 4. Built-in Zero-GTM Analytics (`analytics`)

Add one top-level block to replace Google Tag Manager / external analytics scripts for everyday telemetry:

```maxel
analytics {
  storage: true,            // localStorage ring buffer (0 cookies)
  endpoint: "/api/collect", // optional first-party collector (sendBeacon + keepalive)
  console: false,           // optional dev console logs
  vitals: true,             // Core Web Vitals (FCP, LCP, CLS)
  scroll: true,             // scroll depth milestones (25/50/75/100%)
  errors: true,             // JS errors & unhandled rejections
  forms: true,              // automatic form submit/success/error events
  api: true,                // automatic fetch/api status & latency tracking
  outbound: true,           // automatic outbound link clicks
  respectDnt: true,         // honors Do Not Track / Global Privacy Control
  overlay: true             // enables built-in live inspector (Ctrl+Shift+A or ?maxel-stats)
}
```

Open the built-in **Analytics Inspector** in any of 3 ways:
1. Press **`Ctrl+Shift+A`**
2. Visit the page with **`?maxel-stats`** in the URL
3. Click any button with **`analytics: open`** (or run `window.__MAXEL__.analytics.open()`)

Inside the inspector: live **Views**, **Events**, **Avg API ms**, **Scroll Depth**, **Web Vitals**, **Top Events** bar chart, **Live Feed**, **Export JSON**, **Export CSV**, and **Clear**.

## 5. Slide-over `drawer`, Live `search` & `sort`

```maxel
drawer "New Lead" (side: right, width: 400, show: open, on close { open = false }) { ... }

for u in users (cols: 2, search: query, sort: sort_by) { ... }

table (cols: ("Member", "Team", "Latency"), sortable: true, search: query) { ... }
```
