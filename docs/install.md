# Установка и деплой Maxel (максимально просто)

## Вариант 1 — Одна команда (готовый бинарь, без Rust)

**Windows (PowerShell):**
```powershell
irm https://raw.githubusercontent.com/Meexss/maxel/main/scripts/install.ps1 | iex
```

**macOS / Linux:**
```bash
curl -fsSL https://raw.githubusercontent.com/Meexss/maxel/main/scripts/install.sh | sh
```

*(Скачивает свежий релиз из [GitHub Releases](https://github.com/Meexss/maxel/releases/latest) с проверкой контрольных сумм `SHA256SUMS.txt`.)*

## Вариант 2 — Из исходников (если есть Rust / Cargo)

```bash
cargo install --git https://github.com/Meexss/maxel
```

## Запуск проекта за 10 секунд

```bash
maxel init my-site
maxel dev my-site/app.maxel -p 4173
```

Откройте `http://127.0.0.1:4173/`. Любая правка в `app.maxel` пересобирается за **~2 мс**.

## Деплой на любой хостинг (бесплатно)

```bash
maxel build my-site/app.maxel -o dist
```

В папке `dist/` лежит обычная статика (`index.html`, `app.css`, `app.js`, опционально `stage.js` и `assets/`). Загружайте её куда угодно:
- **Cloudflare Pages** — перетащить папку `dist/` в браузер
- **Vercel / Netlify** — `dist` как output directory
- **GitHub Pages** — см. `.github/workflows/pages.yml` в этом репозитории
- **Локально** — открывается на любом nginx/CDN без Node.js и серверов
