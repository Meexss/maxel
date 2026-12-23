# Руководство по Maxel (для людей, без ИИ)

Maxel создан так, чтобы один файл `.maxel` было легко писать и читать **руками** — без `npm`, `node_modules`, Webpack, Tailwind, Framer Motion и Three.js.

## 1. Структура файла

Любой проект состоит из трёх верхнеуровневых блоков:

```maxel
meta {
  title: "Мой сайт"
  lang: "ru"
  description: "Описание для SEO"
}

theme {
  bg: #070A12
  surface: #0F1626
  fg: #F5F8FF
  muted: #9AA6BF
  accent: #5EEAD4
  font: "Inter", system-ui, sans-serif
}

page "/" {
  state name = "Максим"
  // здесь секции, 3D-элементы и сцены
}
```

## 2. Реактивность и ввод (настоящий HTML в 3D)

```maxel
state headline = "MAXEL"
state role = "Builder"
state note = ""
state enabled = true
state count = 0

heading "{headline}" (mode: 3d, depth: 18, tilt: 12, glow: theme.accent)
input "Заголовок" (mode: 3d, depth: 10, bind: headline, placeholder: "Введи текст...")
select "Роль" (mode: 3d, depth: 10, bind: role, options: ("Builder", "Designer", "3D Artist"))
textarea "Заметка" (mode: 3d, depth: 10, rows: 3, bind: note)
toggle "Включить эффект" (mode: 3d, bind: enabled)
button "Кликов: {count}" (mode: 3d, depth: 9, on click { count += 1 })
```

- `{name}` подставляет текущее значение `state` в `heading`, `text`, `button` или ячейку таблицы.
- `bind: name` делает двустороннюю связь для `input`, `select`, `textarea` и `toggle`.

## 3. Таблицы и 3D-обложки картинок

```maxel
image "Обложка" (
  src: "assets/cover.svg",
  mode: 3d,
  depth: 18,
  tilt: 16,
  ratio: 4/3,
  radius: 24,
  animate: float
)

table (mode: 3d, depth: 14, tilt: 6, cols: ("Стек", "Сборка", "Вес")) {
  tr ("Maxel", "2 ms", "15 KB")
  tr ("React + Three.js", "3.4 s", "420 KB")
}
```

Любая папка `assets/` рядом с файлом `.maxel` автоматически копируется в `dist/assets/` при сборке `maxel build` и `maxel dev`.

## 4. Анимационный блок (появления, дуги, сжатие/растяжение)

Добавляется прямо в свойства **любого** элемента:

| Свойство | Значения | Что делает |
|---|---|---|
| `enter:` | `slide-up`, `slide-left`, `slide-right`, `fly-in`, `zoom-in`, `flip-in`, `arc-in`, `twist-arc` | Появление при прокрутке (включая изогнутые траектории дугой и 3D-поворот) |
| `delay:` | число в мс (например `140`) | Задержка перед появлением |
| `animate:` | `float`, `pulse`, `stretch`, `squeeze`, `orbit-arc` | Непрерывное живое движение |
| `axis:` | `x`, `y`, `z` | Ось для `stretch` / `squeeze` |

Все анимации автоматически уважают `prefers-reduced-motion` в системе пользователя.

## 5. Blender / Blender MCP и 3D-сцены

```maxel
stage fullscreen (env: "studio_night", exposure: 1.05) {
  camera (fov: 34, pos: (0, 1.35, 6.2))
  light.studio (intensity: 1.15)
  assembly "car" (paint: paint, lights: lights, spinning: spinning) {
    part "body" (metal: 0.88, roughness: 0.14)
    part "headlight*" (emissive: lights ? 3.2 : 0.0)
  }
  post { tone: agx, bloom: 0.28, grade: filter, vignette: 0.30, grain: 0.012 }
}
```

На живой странице можно **перетащить любой `.glb` из Blender / Blender MCP** прямо в окно — встроенный загрузчик сам считает иерархию нод и встроенные PBR-карты (`baseColor`, `normalMap`, `metallicRoughness`, `emissive`) и откроет панель `GLB PARTS`.

## 6. Команды CLI

```bash
maxel init my-site                  # создать стартовый проект
maxel check app.maxel --json        # проверить синтаксис (для людей и ИИ)
maxel dev app.maxel -p 4173         # локальный сервер с пересборкой за ~2 мс
maxel build app.maxel -o dist       # собрать статическую папку для любого хостинга
```
