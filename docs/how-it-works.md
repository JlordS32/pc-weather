# How it works

Docs are the only place explanations live. The code has no comments.

## When each weather appears

| Weather | Starts | Ends |
| --- | --- | --- |
| Storm | CPU averages 85% for several seconds | the average falls under 65% |
| Snow | no mouse or keyboard for 2 minutes, CPU under 25% | you come back, or CPU passes 40% |
| Rain | memory passes 80% | memory falls under 76% |
| Sun | nothing else applies | the sun sets after 20 seconds and the screen is left clear |

Storm beats snow, and snow beats rain. Rain gets heavier as memory goes from 80% to 95%. The gap between start and end stops the weather from flickering. All of this is in `src/forecast.rs`.

## Files

| File | Job |
| --- | --- |
| `src/forecast.rs` | turns readings into weather |
| `src/sky.rs` | moves and draws clouds, rain, lightning, snow and sun |
| `src/canvas.rs` | puts pixels into memory, premultiplied `0xAARRGGBB` as Windows expects |
| `src/icon.rs` | draws the tray icon |
| `src/windows/sensors.rs` | reads CPU, memory, idle time and screen size |
| `src/windows/overlay.rs` | the see-through window that ignores clicks |
| `src/windows/tray.rs` | the tray icon and its menu |
| `src/windows/mod.rs` | the main loop |
| `examples/preview.rs` | draws frames over a made-up desktop, on any system |
| `examples/cost.rs` | times one frame of each weather |

## Being a good guest

- The window never takes clicks or focus.
- Clouds fade when the mouse goes near the top of the screen.
- It hides while a fullscreen app or game is open.
- When nothing is on screen the window is hidden and the app only wakes once a second.
- Lightning lights up the clouds, never the whole screen, and strikes at least 4 seconds apart.
