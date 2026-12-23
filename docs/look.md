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
| Deep rain | `#2E68CC` | streaks of rain |
| Drop rim | `#244896` | edge of near drops |

The named colours live in `src/canvas.rs`. Cloud and fog tones live beside their drawing code.

## Shapes

- Clouds are rows of round puffs that overlap like cut paper, with a darker back row, a deeper belly and a soft shadow underneath.
- Curves are round. The only sharp things are the bolt and the leaf tips.
- Light comes from the upper left.
- Snow is solid dots with a shadow, plus a few six-armed crystals. Never a hollow ring, it reads as a bubble.
- Snow piles are lumpy, with a blue lower band and an ink line where they sit.
- Fog is three low, thin rolling banks with scalloped crests. Work has to stay readable through it.
- Rain is deep blue so it shows on a white page. Near drops have a rim and one glint.
- Stars keep clear of the moon, also where its dark part is and where it slides down.
- The sun and moon hang low enough that no ray touches the top of the screen.
- The night tray icon is a cream crescent with a small gold star.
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

## The logo mark

A window with a title bar and three dots, and weather inside it: a sun behind a cloud. The frame is a middle blue, `#5A70C8`, so the edge holds on white and on a dark page. The sky in the window is `#5B98EC`.

At 16, 24 and 32 px the icon is drawn again for that size, with fewer lines on the pixel grid. `assets/icon.ico` holds those small drawings. `assets/icon.svg`, `assets/icon-256.png` and `assets/logo.svg` use the full one.

## Pictures

`cargo run --release --example pictures` redraws `docs/pictures` with the real sky over a made-up desktop. It needs `ffmpeg` and takes a few minutes. The logo and app icon are in `assets`. The logo letters are outlines from Nunito, see `assets/font/OFL.txt`.

| Picture | Shows |
| --- | --- |
| `hero.png` | six weathers side by side |
| `social.png` | 1280x640 card for link previews, uploaded by hand in the repository settings |
| eight weather pictures | one each, for the README grid |
| `snow.webp` | snow falling off a shaken window and swept by the mouse |
| `storm.webp` | a storm with its caption, then a rainbow |
| `menu.png` | the tray menu from `src/menu.rs` and every tray icon |

`storm.webp` stores whole frames, because updating only the changed parts leaves blocks behind when the rainbow fades.
