# Changes in this fork (Jarvis Pulseroom)

This repository is a fork of [EffectCraft](https://github.com/storytold/effectcraft) by the ArtCraft
team, used under MIT OR Apache-2.0. As Apache-2.0 section 4(b) asks, this file records how files
were changed. Every change is in git history (`git log upstream/main..`).

## Rename to Pulseroom

- The display name "EffectCraft" became "Pulseroom" in the Rust sources (`apps/`, `crates/`):
  window and dialog text, messages, the Windows product information, comments and tests.
- Programs: `pulseroom.exe` (the editor, from `apps/effectcraft`) and `pulseroom-cli.exe` (the
  headless engine and MCP server, from `apps/effectcraft-cli`). The MCP server calls itself
  `pulseroom`.
- Its own data, profile and launcher ids (`pulseroom`, `%APPDATA%\Pulseroom`, `PulseroomData`
  for portable copies), so it never shares settings with an installed EffectCraft.

Kept on purpose, so existing projects and tools keep working: crate names (`effectcraft-*`), module
paths, the project format (`.ecproj`, the `EffectCraftProject` XML root), templates (`.ectemplate`)
and the `EFFECTCRAFT_*` environment variables.

## Jarvis look

- `crates/ui-egui/src/theme.rs`: the Dark and Darker themes use the Jarvis palette (near-black ink
  surfaces, a cool blue accent). Light is unchanged.
- New app icon (`assets/app-icon/`): Jarvis's ring with a pulse line, in mint. See
  `assets/app-icon/LICENSE.txt`.

## Own links and updates

- Help, About and Home link to `github.com/Nikith5949/pulseroom` (source, releases, issues) and to
  Jarvis, with one "Credits: ArtCraft" link to the upstream project. The Home screen lists Jarvis's
  other apps (Stillroom, Frameroom).
- The header's Discord button is removed.
- The updater (`UPDATE_APP` in `crates/ui-egui/src/lib.rs`) checks only `Nikith5949/pulseroom`
  releases, as "Pulseroom" by Jarvis (`ai.jarvis.pulseroom`), so it can never replace the app with
  upstream EffectCraft.

## Fixes

- Sharpen and Unsharp Mask show in reduced previews (`sharpen_sigma` in `crates/effects/src/misc.rs`,
  CPU and GPU): at Half or Quarter resolution their small radius rounded to no blur at all, so the
  effect looked dead in the viewer but was in the final render. Full resolution is unchanged.
- Brush, Clone Stamp and Eraser say in the Composition panel that they paint in the Layer panel.

## Sharper text and icons

- Letters are hinted to whole pixels and start on whole pixels, so small text is not soft at 100% scaling (`crisp` in `crates/ui-egui/src/theme.rs`).
- Icons snap to the pixel grid (`crates/ui-egui/src/icons.rs`), and the mark is scaled once to its exact size.
- Dim labels and icons are brighter in the dark theme.
