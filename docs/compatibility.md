# Совместимость браузеров и 4-уровневый fallback (Maxel v0.8)

Maxel спроектирован так, чтобы **сайт открывался и работал на любом браузере и устройстве** — от мощного игрового ПК с RTX до iPhone, старого Android или корпоративного браузера без WebGL.

## Лестница деградации рендера

| Уровень | Что используется | Где включается | Поведение |
|---|---|---|---|
| **1** | **WebGPU** *(WGSL probe)* | Современные Chrome / Edge / Safari TP | Нативный следующий поколения API |
| **2** | **WebGL2 HDR FBO** *(Bloom + AgX + фильтры)* | Chrome, Edge, Firefox, Safari 15+ | Полный киношный пост-продакшн; проверяется `checkFramebufferStatus` |
| **3** | **WebGL2 Direct Pass** *(без FBO)* | Safari iOS / слабые мобильные GPU / VM / headless | Если `RGBA16F` или `RGBA8` FBO не собрался, рендерит **напрямую в экран** — никакого чёрного экрана |
| **4** | **Fallback 2D Mode** | Без WebGL / заблокированный GPU | Показывает аккуратную постер-заглушку; **весь HTML, `<h1>`, формы, таблицы и 3D CSS-UI работают на 100%** |

## Что было исправлено в v0.8 (почему раньше могло не открываться)

1. **`createFBO` без проверки статуса:** на части iOS Safari / Android / Firefox неполный `RGBA16F` FBO давал **чёрный экран** → теперь проверяем `FRAMEBUFFER_COMPLETE`, откатываемся на `RGBA8`, а при неудаче — на прямой рендер `WEBGL2-DIRECT`.
2. **Непроверенные шейдеры:** при ошибке компиляции/линковки `pBlur` / `pComp` на конкретном драйвере GPU рендер теперь безопасно переключается в прямой проход вместо падения.
3. **Умная палитра `swatch`:** `stage.js` теперь читает точные цвета из `data-sc-sw-color` прямо из DOM, так что любой `.maxel`-файл красит 3D-детали ровно в те цвета, которые объявлены в его `swatch`.
4. **Реальный 3D UI работает без WebGL:** страницы вроде `studio.maxel` и `ui3d.maxel` не требуют WebGL/WebGPU вообще — `stage.js` имеет размер **0 байт**.

## Поддержка фреймворков (без привязки!)

Maxel **не строится на React/Vue/Angular**, но спокойно работает **как без них, так и внутри них**. Каждая сборка `dist/` автоматически включает лёгкий Web Component `maxel-embed.js`:

```html
<!-- Обычный HTML / WordPress / Tilda / Webflow -->
<script src="https://meexss.github.io/maxel/reactor/maxel-embed.js" defer></script>
<maxel-app src="https://meexss.github.io/maxel/reactor/" height="600px" radius="20px"></maxel-app>
```

В **React / Next.js / Vue / Svelte / Angular** используется точно тот же тег `<maxel-app>` — ноль конфликтов зависимостей, ноль версий `three`/`react-three-fiber`.
