# Ánima app icon

**Figure:** Émile Cohl (1857–1938). His *Fantasmagorie* (1908), drawn frame by frame on paper,
is the first hand-drawn animated cartoon: the animator's craft Ánima is for.

**Style:** the figure in flat colours, head and shoulders, with skin, hair and clothes each in
their own tones and the features in a layer of ink, full colour, over one big drawing of its trade: fanned animation sheets with their peg holes. Pure vector:
no raster, no gradients. Nodalia icon family: one historical figure per app, one treatment per suite.

**Tile:** Ánima violet, `#4F35C8`; `viewBox="0 0 512 512"`,
a rounded square with `rx=112`, the artwork clipped to it. macOS adds Apple's transparent margin
(tile = 824/1024 of the canvas); Windows uses the tile edge to edge. Linux puts it on the Colloid
application grid, like the Nodalix icon theme around it: a 224 px tile in a 256 px canvas, a
51.5 px corner radius and a soft shadow 5 px below.

**Provenance:** the drawing is made after "Emile Cohl portrait.jpg" from
[Wikimedia Commons](https://commons.wikimedia.org/wiki/File:Emile_Cohl_portrait.jpg), a photograph
by an unidentified photographer from circa 1885 (public domain). It was redrawn in flat pieces
with nodalia-design's `tools/app-icon`. Licence: see `LICENSE.txt`.

## Files

| File | What | Used by |
|---|---|---|
| `anima.svg` | master: the vector drawing on the full-bleed tile (canonical) | source for everything below |
| `anima-1024.png` | full tile, 1024 px | docs, store listings |
| `anima-padded-1024.png` | tile with Apple's margin, 1024 px | landing pages, store listings, `Anima.icns` |
| `anima-macos-512.png` | tile with Apple's margin, 512 px | runtime Dock icon on macOS (`src/platform.rs`) |
| `anima.ico` | Windows icon, 16 to 256 px | `build.rs` (embedded in `anima.exe`) |
| `hicolor/scalable/apps/dev.danielmiguelt.Anima.svg` | the tile on the Colloid grid | Linux packaging, nodalix-icon-theme |
| `hicolor/<size>/apps/dev.danielmiguelt.Anima.png` | Linux theme icons, 16 to 512 px, rendered from the grid version; the 256 one is also the runtime icon on Windows and Linux, the 128 one the mark in Help › About (`src/app.rs`) | Linux packaging, README |

## How it reaches each OS

- **macOS:** the app sets the Dock / app-switcher icon at runtime (`ViewportBuilder::with_icon`),
  and `packaging/macos/package.sh` builds `Anima.icns` for the bundle from the tile.
- **Windows:** `build.rs` embeds `anima.ico` with `winresource` (taskbar, Start menu, Explorer,
  Alt-Tab); the runtime icon covers the title bar.
- **Linux:** the runtime icon covers the window; the packages install `hicolor/` to
  `share/icons/` for launchers.

## Regenerate

From a checkout of [nodalia-design](https://github.com/getnodalia/nodalia-design):

```sh
python3 tools/app-icon/apply.py anima PATH/TO/anima --old PATH/TO/anima/assets/app-icon/anima-1024.png
```

It writes every file here again, each in its own format, size and grid.
