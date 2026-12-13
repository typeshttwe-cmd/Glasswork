# Glasswork Widget SDK

Custom widgets are made in **Dashboard › Widget Studio** or written by hand as JSON. A custom widget is **data, not code**: a list of elements placed on a canvas, filled from data sources that Glasswork provides. It cannot run scripts, read files, open network connections or reach other widgets. That rule is what makes it safe to install a widget someone else shared.

Every file is checked by `glasswork-core::studio::validate` (Rust) before it is saved, installed or drawn. The frontend renderer (`src/widgets/StudioView.svelte`) only draws elements that already passed that check.

## Files

| Where | What |
| --- | --- |
| `%APPDATA%\Glasswork\widgets\<id>.json` | Installed custom widgets (yours and shared ones) |
| `*.gwidget` | Sharing format: the same JSON, made with **Share File…** in the studio |

Install a shared widget with **Dashboard › Widgets › Custom & Shared › Install from File…**. Glasswork shows its name, author, description and the data it wants to read before anything is saved. Shared widgets open in the studio as a copy, so the original stays as its author made it.

## Format (version 1)

```json
{
  "format": 1,
  "id": "dot-clock",
  "name": "Dot Clock",
  "description": "A big clock with the day under it.",
  "author": "you",
  "version": "1.0",
  "width": 200,
  "height": 200,
  "background": "#101014,#2a2a40",
  "font": "mono",
  "style": "Dot-matrix",
  "elements": [
    { "type": "text", "x": 0, "y": 28, "w": 100, "h": 30, "text": "{time}", "size": 40, "weight": 700, "align": "center" },
    { "type": "text", "x": 0, "y": 62, "w": 100, "h": 12, "text": "{day}", "size": 13, "align": "center", "color": "#ff9f0a" },
    { "type": "ring", "x": 35, "y": 78, "w": 30, "h": 18, "bind": "cpu", "color": "#30d158" }
  ]
}
```

### Widget fields

| Field | Meaning | Rules |
| --- | --- | --- |
| `format` | Format version | A file with a newer format than this Glasswork knows is refused |
| `id` | File name and identity | Lowercase letters, digits and dashes; made from the name when empty |
| `name` | Shown in the gallery | Required, up to 60 characters |
| `description`, `author`, `version` | Shown in the gallery and install sheet | 300 / 60 / 16 characters |
| `width`, `height` | Default size in px | Clamped to 80–1600 × 60–1200 |
| `background` | `""` for glass, one color, or up to three colors separated by commas for a gradient | Hex colors only (`#rrggbb` or `#rrggbbaa`) |
| `font` | `""` (system), `rounded`, `serif`, `mono`, `condensed` | Anything else falls back to system |
| `style` | Label (Minimal, Glass, Dot-matrix, Terminal, Music, Clock, Game, Retro) | Informational |
| `elements` | Up to 64 elements, drawn in order (later on top) | See below |

### Element fields

Positions and sizes are **percent of the widget**, so a widget scales cleanly to any size.

| Field | Meaning | Rules |
| --- | --- | --- |
| `type` | `text`, `value`, `bar`, `ring`, `graph`, `image`, `art`, `shape`, `icon` | Unknown types refuse the file |
| `x`, `y`, `w`, `h` | Box in percent | Clamped to −50…150 (position) and 1…200 (size) |
| `text` | Text with `{tokens}` (text elements) | Up to 400 characters |
| `bind` | Data source (value, bar, ring, graph, text) | Must be one of the sources below |
| `color`, `background` | Hex colors | Anything else refuses the file |
| `size`, `weight` | Font size 6–200 px, weight 100–900 | Clamped |
| `align` | `left`, `center`, `right` | |
| `shape` | `rect`, `circle`, `line` (shape); icon name (icon); local picture path (image) | See image rules |
| `radius` | Corner radius in px | 0–200 |
| `opacity` | 0–1 | |
| `animation` | `pulse`, `spin`, `float`, `glow` or empty | Unknown names are dropped |

### Element types

- **text**: free text with tokens, e.g. `"CPU {cpu} · {time}"`.
- **value**: one data source as a big number with its unit.
- **bar**, **ring**: a percent source as a progress bar or ring.
- **graph**: a sparkline of the last minute of a source (cpu, gpu, memory, netDown, netUp).
- **image**: a picture file on this PC.
- **art**: the album cover of what is playing.
- **shape**: rectangle, circle or line, for frames and accents.
- **icon**: one of Glasswork's built-in icons by name.

## Data sources and permissions

Each source belongs to a permission group. The install sheet lists the groups a widget uses, so you can see what a shared widget will read before you install it.

| Source | Shows | Permission |
| --- | --- | --- |
| `time`, `date`, `day` | Clock and calendar | none |
| `cpu`, `gpu`, `memory`, `disk` | Load in percent | system |
| `netDown`, `netUp` | Network speed | system |
| `uptime` | Time since Windows started | system |
| `battery` | Charge in percent | battery |
| `track`, `artist`, `progress`, `art` | Now playing | music |
| `temperature`, `condition` | Weather for your city | weather |

Text tokens accept the same names, plus `{daypart}` (morning, afternoon, evening, night) and the aliases `{mem}`, `{ram}` and `{temp}`.

All data comes from Glasswork's shared services, the same ones the built-in widgets use. A custom widget adds no polling of its own.

## What a widget can never do

These are enforced in Rust when the file is saved or installed, not only in the editor:

- **No code.** There is no script field; unknown fields are ignored and unknown types refuse the file.
- **No network.** Images must be local `.png`, `.jpg`, `.jpeg`, `.webp`, `.gif` or `.bmp` files. `http(s)` addresses and `..` path segments are refused. Pictures are served through Glasswork's image handler, which only serves image file types.
- **No CSS injection.** Colors must be hex values, fonts come from a fixed list and animations from a fixed set.
- **Bounded size.** At most 256 KiB per file, 64 elements and 400 characters per text.

## Making a widget in the studio

1. **Dashboard › Widget Studio › New Widget**, or pick an example (Terminal Stats, Dot Clock, Music Card) to start from a copy.
2. Add elements from the palette. Drag to move, drag the corner to resize; positions snap to 0.5 % (hold Shift for free movement). The arrow keys nudge, Shift+arrow nudges further and Delete removes.
3. Set the data source, colors, font, radius, opacity and animation in the properties panel.
4. **Save**, then **Add to Desktop**. **Share File…** writes a `.gwidget` file for others.

A saved widget appears in **Widgets › Custom & Shared** and on the desktop like any other widget: it can be resized, styled, stacked and saved into desktop profiles.

## Tests

`cargo test -p glasswork-core studio` covers the samples, permission detection, refusals (remote images, unknown types, bad colors, oversize files) and clamping.
