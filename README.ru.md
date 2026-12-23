# Maxel

**Быстрый, читаемый и AI-friendly язык для интерактивных 3D-сайтов, пружинной физики и пайплайна Blender / Blender MCP.**

> Один файл `.maxel` → один компилятор на Rust (~514 КБ, 0 зависимостей) → обычная статика `dist/` для любого браузера и хостинга. Без `node_modules`.

**[E-Com 3D (v0.10)](https://meexss.github.io/maxel/shop3d/)** · **[Студия 2D→3D](https://meexss.github.io/maxel/play/)** · **[SaaS-лендинг](https://meexss.github.io/maxel/saas/)** · **[Motion](https://meexss.github.io/maxel/motion/)** · **[E-Com гайд](docs/ecommerce.md)** · **[Шоурум (.glb)](https://meexss.github.io/maxel/)** · **[Гайд](docs/guide.md)** · **[Промпт для ИИ](docs/ai-prompt.md)**

---

## Зачем нужен Maxel

Чтобы сделать красивый интерактивный 3D-сайт сегодня, человеку и ИИ приходится жонглировать пятью разными моделями: HTML, CSS, JS, React/Framer Motion и Three.js.

**Maxel** собирает всё в одном читабельном языке:
- **Для программистов:** один бинарь на Rust, ноль `node_modules`, пересборка за ~2–4 мс, чистая папка `dist/`.
- **Для вайбкодеров и ИИ-агентов:** вся спецификация помещается в ~2 страницы контекста (`SPEC.md`), один канонический синтаксис и строгие ошибки в JSON (`maxel check --json`).
- **Для пользователей Blender и Blender MCP:** перетащите любой `.glb` прямо в окно (или соберите фигуру процедурно) — сцена автоматически получает студийные IBL-отражения, многопроходный Bloom, тонемаппинг AgX, цветовые фильтры, орбит-камеру и стеклянный UI.

## Архитектура

Компилятор намеренно разделяет сайт на два слоя:
1. **Семантический UI (`index.html`, `app.css`, `app.js`)** — настоящие заголовки, текст, кнопки, SEO, выделение текста, `clamp()`, адаптив и `prefers-reduced-motion`.
2. **Опциональный 3D и Post-FX слой (`stage.js`)** — WebGL2 PBR, аналитический Studio IBL, FBO Gaussian Bloom, AgX, 4 фильтра (`studio` / `cinematic` / `neon` / `noir`) и встроенный загрузчик glTF 2.0 (`.glb`).
   - Для чисто 2D-страниц код 3D-движка не генерируется (**0 байт**).

## Быстрый старт

Нужен Rust stable (1.88+, MSVC на Windows). Внешние зависимости Cargo не требуются.

```bash
git clone https://github.com/Meexss/maxel.git
cd maxel

cargo test
cargo build --release

# Проверка для ИИ / CI (JSON)
./target/release/maxel check examples/showroom.maxel --json

# Сборка в dist/ (~3 мс, ~40 КБ)
./target/release/maxel build examples/showroom.maxel -o dist

# Локальный dev-сервер с автопересборкой
./target/release/maxel dev examples/showroom.maxel -o dist -p 4173
```

Откройте `http://127.0.0.1:4173/` и попробуйте переключение цветов кузова, фильтры (`STUDIO` / `CINEMATIC` / `NEON` / `NOIR`), фары, вращение и **drag-and-drop своего `.glb` из Blender**.

## Деплой

Папка `dist/` — обычная статика. Её можно загрузить на Cloudflare Pages, Vercel, Netlify, GitHub Pages или любой nginx/CDN.

## Контрибьютинг и безопасность

Проект открыт под лицензией **MIT** — можно делать форки и присылать Pull Request'ы (см. [CONTRIBUTING.md](CONTRIBUTING.md)).
О найденных уязвимостях сообщайте приватно по инструкции в [SECURITY.md](SECURITY.md).

- `editors/vscode/` — расширение для VS Code, Cursor и Windsurf (подсветка + сниппеты `mx-app`, `mx-card3d`, `mx-table3d`, `mx-motion`).

© 2026 Maksim Pavlov · Подробности по имени/бренду в [NOTICE](NOTICE).
