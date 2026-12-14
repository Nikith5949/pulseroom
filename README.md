# Pulseroom

Pulseroom is Jarvis's motion graphics and visual effects app: compositions, layers, keyframes and
graph editing, shape and text animation, expressions, effects, tracking, Roto Brush, 3D layers and
cameras, and rendering. It runs as a desktop app (`pulseroom.exe`) and as a headless engine and MCP
server (`pulseroom-cli`), which is how [Jarvis](https://github.com/Nikith5949/jarvis-desktop-app)
and other agents drive it.

It sits beside Jarvis's other apps: [Stillroom](https://github.com/Nikith5949/stillroom) (photos)
and [Frameroom](https://github.com/Nikith5949/frameroom) (video editing).

## Credits and licence

Pulseroom is a fork of [EffectCraft](https://github.com/storytold/effectcraft) by the ArtCraft
team, used under MIT OR Apache-2.0, at your option (see `LICENSE-MIT` and `LICENSE-APACHE`).
`FORK-CHANGES.md` lists what this fork changes; the original README is in
`docs/UPSTREAM-README.md`.

## Build

    cargo build --release -p effectcraft -p effectcraft-cli

The programs are `target/release/pulseroom.exe` and `target/release/pulseroom-cli.exe`.
