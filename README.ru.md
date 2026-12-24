# Maxel

**Простой, быстрый и AI-friendly язык для всего веба — от обычных сайтов на Bootstrap и Chart.js до опционального интерактивного 3D.**

> Один файл `.maxel` → один компилятор на Rust (0 зависимостей) → чистая статика `dist/` для любого браузера и хостинга. Без `node_modules`. **0 байт 3D**, пока ты сам его не подключишь.

**[Workspace (v0.13)](https://meexss.github.io/maxel/app/)** · **[Блог (2D)](https://meexss.github.io/maxel/blog/)** · **[Bootstrap 5](https://meexss.github.io/maxel/bootstrap/)** · **[Дашборд](https://meexss.github.io/maxel/dashboard/)** · **[SaaS-лендинг](https://meexss.github.io/maxel/saas/)** · **[Библиотеки (`use`)](docs/libraries.md)** · **[Гайд](docs/guide.md)** · **[Промпт для ИИ](docs/ai-prompt.md)** · **[Опциональный 3D E-Com](https://meexss.github.io/maxel/shop3d/)**

---

## Зачем нужен Maxel

Чтобы сделать даже обычный современный сайт, человеку и ИИ приходится жонглировать HTML, CSS, JavaScript, npm и сборщиками.

**Maxel** упрощает разработку веба в одном читаемом языке:
- **Обычные 2D-сайты из коробки** — светлые и деловые пресеты тем (`theme { preset: "light" | "editorial" | "corporate" | "bootstrap" }`), семантические теги, формы, таблицы, SEO и мультистраничность.
- **Любые привычные библиотеки одной строкой** — `use "bootstrap"`, `use "tailwind"`, `use "lucide"`, `use "chart.js"`, `use "htmx"`, `use "alpine"`, `use "leaflet"` или любой CDN/локальный файл + прямой проброс классов (`class: "btn btn-primary"`).
- **Полноценные веб-приложения без фреймворков** — `tabs`/`tab`, `modal`, `toast`, `state ... persist` (`localStorage`), `fetch ... from "..."` и XSS-безопасные циклы `for`/`each`.
- **Идеально для ИИ и вайбкодеров** — вся спецификация помещается в ~2 страницы (`SPEC.md`), сборка ~3–6 мс, строгие ошибки в JSON (`maxel check --json`) и SEO-отчёт (`maxel stats`).
- **Опциональный 3D-модуль** — если нужны 3D-карточки, `mini3d` или Blender `.glb`, всё уже встроено. Если не нужны — в `dist/` уходит **0 байт** 3D-кода.

## Быстрый старт

```bash
git clone https://github.com/Meexss/maxel.git
cd maxel

cargo test
cargo build --release

# Создать обычный сайт (или --template bootstrap | blog | 3d)
./target/release/maxel init my-site

# Проверка для ИИ / CI (JSON) и статистика SEO
./target/release/maxel check examples/bootstrap.maxel --json
./target/release/maxel stats examples/dashboard.maxel

# Сборка в dist/ и dev-сервер с SSE live-reload
./target/release/maxel build examples/blog.maxel -o dist
./target/release/maxel dev examples/dashboard.maxel -o dist -p 4173
```

## Инструменты и лицензия

- `editors/vscode/` — расширение для VS Code, Cursor и Windsurf (подсветка + сниппеты).
- `docs/libraries.md` — подключение Bootstrap, Tailwind, Lucide, Chart.js, HTMX и своих CSS/JS.
- Лицензия **MIT** © 2026 Maksim Pavlov ([NOTICE](NOTICE), [CONTRIBUTING.md](CONTRIBUTING.md), [SECURITY.md](SECURITY.md)).
