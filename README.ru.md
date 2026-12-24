# Maxel

**Универсальный AI-friendly язык для всего веба — обычные сайты, дашборды, API, формы и встроенная аналитика без GTM в одном чистом файле. Плюс опциональное 3D.**

> Один файл `.maxel` → один компилятор на Rust (0 зависимостей) → чистая статика `dist/` для любого браузера и хостинга. Без `node_modules`. Без Google Tag Manager. **0 байт 3D**, пока ты сам его не подключишь.

**[Hub (v0.14)](https://meexss.github.io/maxel/crm/)** · **[Workspace (v0.13)](https://meexss.github.io/maxel/app/)** · **[Блог (2D)](https://meexss.github.io/maxel/blog/)** · **[Bootstrap 5](https://meexss.github.io/maxel/bootstrap/)** · **[Дашборд](https://meexss.github.io/maxel/dashboard/)** · **[API и аналитика](docs/api-analytics.md)** · **[Библиотеки (`use`)](docs/libraries.md)** · **[Промпт для ИИ](docs/ai-prompt.md)** · **[Опциональный 3D E-Com](https://meexss.github.io/maxel/shop3d/)**

---

## Как выглядит код на Maxel

```maxel
use "bootstrap"
use "lucide"

theme { preset: "light" }
analytics { storage: true, vitals: true, api: true, overlay: true }

page "/" {
  state query = ""
  state sent = 0 persist
  fetch users from "assets/users.json" (limit: 4)

  section main (maxWidth: 1040, pad: 40) {
    heading "Команда и заявки" (level: 1)
    input "Поиск" (type: search, bind: query)
    for u in users (cols: 2, search: query) {
      card (pad: 20) {
        heading "{u.name}" (level: 3)
        text "{u.email}"
      }
    }
    form (action: "https://api.example.com/leads", method: "POST", format: "json", on success { sent += 1 }) {
      input "Email" (type: email, name: "email", required: true)
      button "Отправить" (type: submit, class: "btn btn-primary")
    }
  }
}
```

## Зачем нужен Maxel

Чтобы сделать даже обычный современный сайт, человеку и ИИ приходится жонглировать HTML, CSS, JavaScript, npm, сборщиками и сторонними Tag Manager'ами.

**Maxel** упрощает разработку веба в одном читаемом языке:

- **Обычные 2D-сайты из коробки** — светлые, деловые и журнальные темы (`theme { preset: "light" | "editorial" | "corporate" | "bootstrap" }`), семантические теги, формы, таблицы, SEO, `sitemap.xml` и мультистраничность.
- **Простая работа с API и формами (v0.14)** — декларативные `fetch` и `api` с заголовками, query-параметрами, таймаутами, ретраями и `window.__MAXEL__.api`; отправка JSON-форм (`on success` / `on error`, `mock:/` для демо, валидация).
- **Встроенная аналитика без GTM и кук** — `analytics { ... }` отслеживает просмотры, UTM-метки, клики, вкладки, `drawer`/`modal`, формы, задержки API, глубину скролла, Core Web Vitals (`FCP`, `LCP`, `CLS`) и ошибки JS. Нажми **`Ctrl+Shift+A`** или открой **`?maxel-stats`** для живого инспектора с экспортом JSON/CSV.
- **Любые привычные библиотеки одной строкой** — `use "bootstrap"`, `"tailwind"`, `"lucide"`, `"bootstrap-icons"`, `"chart.js"`, `"htmx"`, `"alpine"`, `"leaflet"` или любой CDN/локальный файл + прямой проброс классов (`class: "btn btn-primary"`).
- **Живые веб-приложения без фреймворков** — `modal`, боковой `drawer`, `tabs`/`tab`, `toast`, `state ... persist` (`localStorage`), XSS-безопасные циклы `for`/`each`, живые `search` и `sort` для списков и таблиц.
- **Идеально для ИИ и вайбкодеров** — вся спецификация помещается в ~2 страницы ([SPEC.md](SPEC.md)), сборка ~3–6 мс, строгие ошибки в JSON (`maxel check --json`) и SEO-отчёт (`maxel stats`).
- **Опциональный 3D-модуль** — если нужны 3D-карточки, `mini3d` или Blender `.glb`, всё уже встроено. Если не нужны — в `dist/` уходит **0 байт** 3D-кода.

## Быстрый старт

```bash
# Установка одной командой из crates.io
cargo install maxel
maxel init my-site
maxel dev my-site/app.maxel -o dist -p 4173
```

Или сборка из исходников:

```bash
git clone https://github.com/Meexss/maxel.git
cd maxel

cargo test
cargo build --release

# Создать обычный сайт (или --template bootstrap | blog | 3d)
./target/release/maxel init my-site

# Проверка для ИИ / CI (JSON) и статистика SEO
./target/release/maxel check examples/crm.maxel --json
./target/release/maxel stats examples/dashboard.maxel

# Сборка в dist/ и dev-сервер с SSE live-reload
./target/release/maxel build examples/crm.maxel -o dist
./target/release/maxel dev examples/crm.maxel -o dist -p 4173
```

## Примеры

### Обычный 2D-веб (`0 B` WebGL)

- `examples/crm.maxel` — **API, Forms & Analytics Hub (v0.14):** `fetch`/`api`, JSON-форма в `drawer`, живой `search`/`sort`, сортируемая таблица и инспектор аналитики без GTM
- `examples/app.maxel` — **Workspace App (v0.13):** `tabs`/`tab`, `modal`, `toast`, `localStorage persist`, `fetch` + `for`
- `examples/dashboard.maxel` — светлый дашборд с `use "lucide"` и `use "chart.js"`
- `examples/bootstrap.maxel` — корпоративный сайт на Bootstrap 5 + Bootstrap Icons
- `examples/blog.maxel` — редакционный блог/дока с FAQ и формой подписки
- `examples/saas.maxel` — мультистраничный SaaS-лендинг (`/` + `/privacy/` + `sitemap.xml`)

### Опциональное 3D

- `examples/shop3d.maxel`, `examples/motion.maxel`, `examples/showroom.maxel`, `examples/reactor.maxel`, `examples/sculpture.maxel`

## Инструменты и лицензия

- `editors/vscode/` — расширение для VS Code, Cursor и Windsurf (подсветка + сниппеты).
- `docs/api-analytics.md` — работа с API, JSON-формами и встроенной аналитикой без GTM.
- `docs/libraries.md` — подключение Bootstrap, Tailwind, Lucide, Chart.js, HTMX и своих CSS/JS.
- Лицензия **MIT** © 2026 Maksim Pavlov ([NOTICE](NOTICE), [CONTRIBUTING.md](CONTRIBUTING.md), [SECURITY.md](SECURITY.md)).
