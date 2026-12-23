# The look

Enamel weather: every thing in the sky is a small flat object, like a pin or a sticker. It has a flat face, one hard-edged shade and an ink edge. The edge is what keeps it readable over a white document and a black editor alike.

## Palette

| Name | Hex | Used for |
| --- | --- | --- |
| Ink | `#232A4D` | caption, icons, leaf outlines |
| Edge | `#586CAA` | rims of snow, clouds, stars, wind |
| Mist | `#F4F7FF` | light faces, caption card |
| Frost | `#B8CAF2` | soft cool fill |
| Rain | `#448EE8` | drops, ripples |
| Spray | `#96CCFF` | far drops |
| Gold | `#FFC83D` | sun, bolt, ginkgo leaf |
| Glint | `#FFEC96` | highlight on the sun |
| Amber | `#F4962E` | shade on gold |
| Ember | `#AC5222` | edge of warm things |
| Coral | `#E85D4A` | maple leaf, rainbow |
| Fern | `#7AB256` | green leaf, rainbow |
| Plum | `#8A6CD6` | bolt glow, rainbow |
| Moon | `#FDF0C4` | moon, stars |

The named colours live in `src/canvas.rs`. Cloud and fog tones live beside their drawing code.

## Shapes

- Clouds are rows of round puffs that overlap like cut paper, with a darker back row, a deeper belly and a soft shadow underneath.
- Curves are round. The only sharp things are the bolt and the leaf tips.
- Light comes from the upper left.
- Snow is solid dots with a shadow, plus a few six-armed crystals. Never a hollow ring, it reads as a bubble.
- Snow piles are lumpy, with a blue lower band and an ink line where they sit.
- Fog is three rolling banks with scalloped crests.
- Wind is white swooshes that end in a curl, with three kinds of leaf.
- The caption is a card with the weather's own tray icon on it.

## Motion

- Things drift. Nothing shakes or blinks.
- Clouds slide down from the top and go back up.
- Rain leans further as the wind rises and leaves a ripple where it lands.
- Fog banks slide at different speeds, one of them the other way.
- Lightning strikes at least 4 seconds apart and fades in under a second.

## Rules

- Readable first: big areas stay see-through and clouds thin out after a while.
- Light up the clouds and the bolt, never the whole screen.
- Every shape must work on white and on black. Check both.
- Paint a `Picture` once and stamp it. Do per-pixel work only when the look changes.
- A frame at 1080p costs under 3 ms: `cargo run --release --example cost`.
- Icons must read at 16 px: few shapes, thick ink.

## Pictures

`cargo run --release --example pictures` redraws `docs/pictures` with the real sky over a made-up desktop. It needs `ffmpeg`. The logo and app icon are in `assets`. The logo letters are outlines from Nunito, see `assets/font/OFL.txt`.
