# Интеграция с внешними 3D-движками: Sculta MCP и Blender MCP

**Maxel — не клон Blender и не CAD-ядро.**  
Задача Maxel — быть **языком сборки интерактивных 3D-сайтов и приложений**, который без боли соединяет готовую 3D-геометрию с реальным HTML, формами, таблицами, 3D-типографикой, анимациями, фильтрами и деплоем.

## Какие готовые Rust-инструменты стоит переиспользовать (а не переписывать)

| Проект | Лицензия | Роль | Как дружить с Maxel |
|---|---|---|---|
| **[Sculta](https://github.com/wrong-nebula/sculta)** *(бывший `forma`, ~36.6k ★)* | `GPL-3.0` | Быстрая pure-Rust альтернатива headless Blender с MCP-сервером (`box \| bevel \| cut` → `.glb`) | **Не встраивать в код** (`GPL-3.0`!). Использовать как **внешний генератор `.glb`** |
| **[Blender / Blender MCP](https://www.blender.org/)** | `GPL` | Сложные фотореалистичные модели, материалы, текстуры, риггинг | Экспорт в `.glb` → drag-and-drop или `assets/` в Maxel |
| **[csgrs](https://github.com/timschmidt/csgrs)** | `MIT` | Полигональный/exact-aware CSG в Rust | Кандидат в опциональный крейт `maxel-csg` |
| **[truck](https://github.com/ricosjp/truck)** | `Apache-2.0` | B-rep / NURBS CAD-ядро на чистом Rust | Кандидат в опциональный крейт для точного CAD/STEP |
| **`wgpu` + `gltf`** | `MIT / Apache-2.0` | Кроссплатформенный GPU-рендер (Vulkan/DX12/Metal/WebGPU) и glTF-парсер | Основа будущего `--target native` (отдельный крейт `maxel-native`) |

## Идеальный рабочий цикл (1 промпт для ИИ-агента)

```text
1. Агент вызывает Sculta MCP или Blender MCP
   → создаёт assets/product.glb (с именами деталей: body, glass, headlight_*, wheel_*)

2. Агент пишет один файл app.maxel (~40–60 строк)
   → stage fullscreen + PBR/IBL/Bloom/AgX + part-правила + 3D H1/input/select/table

3. maxel check app.maxel --json   (0 ошибок)
4. maxel build app.maxel -o dist  (~3 мс, готовая статика для любого хостинга)
```

## Использование внутри фреймворков (React / Vue / Svelte / Angular)

Если команда уже живёт на React/Next.js/Vue/WordPress, не нужно переписывать сайт на Maxel — просто встраивайте готовую 3D-сцену как независимый Web Component через `maxel-embed.js` (`<maxel-app src="..." height="560px"></maxel-app>`).
