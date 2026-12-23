# How it works

Docs are the only place explanations live. The code has no comments.

## When each weather appears

| Weather | Starts | Ends |
| --- | --- | --- |
| Storm | smoothed CPU reaches 85%, about 10 seconds of a fully busy PC | it falls under 65% |
| Snow | no mouse or keyboard for 5 minutes, CPU under 25% | you come back, or CPU passes 40% |
| Rain | memory passes 80% | memory falls under 76% |
| Sun | nothing else applies | something else applies |

Storm beats snow, and snow beats rain. Rain gets heavier as memory goes from 80% to 95%. The gap between start and end stops the weather from flickering. All of this is in `src/forecast.rs`.

Weather does not stay all day:

- The sun shows for 20 seconds, at most once an hour.
- Rain lasts 3 minutes and then rests for 20, even if memory is still full. It returns early if memory climbs another 5 points.
- A storm lasts 3 minutes and then rests for 10.
- Rests are kept when the weather changes back and forth, so a busy day is still mostly clear.
- Snow falls for 5 minutes, then the pile lies still until you return, when it melts in under 10 seconds. If the PC was locked, the snow that would have fallen is there when you unlock it.
- Time spent behind a fullscreen app does not count.
- Weather picked from the menu stays until you change it.

## Files

| File | Job |
| --- | --- |
| `src/forecast.rs` | turns readings into weather |
| `src/canvas.rs` | puts pixels into memory, premultiplied `0xAARRGGBB` as Windows expects |
| `src/icon.rs` | draws the tray icon |
| `src/windows/sensors.rs` | reads CPU, memory, idle time and screen size |
| `src/windows/overlay.rs` | the see-through window that ignores clicks |
| `src/windows/tray.rs` | the tray icon and its menu |
| `src/windows/watcher.rs` | the weather loop: read, move, draw. It has its own thread so an open menu never freezes the rain |
| `src/windows/pacer.rs` | waits for the next frame with a precise timer, since normal waits are too coarse for 30 frames a second |
| `src/windows/shared.rs` | what the tray and the weather loop tell each other |
| `tests/on-windows.ps1` | runs the real app on Windows, checks it and takes screenshots |
| `src/sky/mod.rs` | holds the sky together: what is showing and in which order it is drawn |
| `src/sky/clouds.rs` | the cloud band |
| `src/sky/sprite.rs` | paints round puffs with a flat face, a shade and an edge |
| `src/sky/lights.rs` | sun, moon, stars and rainbow |
| `src/sky/rain.rs` | drops, splashes and ripples |
| `src/sky/lightning.rs` | bolts and the glow on the clouds |
| `src/sky/snow.rs` | falling snow, piles on the floor and on windows, sweeping and melting |
| `src/sky/flakes.rs` | the shapes of flakes |
| `src/sky/fog.rs` | the three fog banks |
| `src/sky/gusts.rs` | the white swooshes of wind |
| `src/sky/leaves.rs` | leaves blown by the wind |
| `src/sky/caption.rs` | the card that says why |
| `src/sky/space.rs` | the size of the sky, window ledges and easing |
| `src/sky/tests.rs` | tests for the whole sky |
| `examples/preview.rs` | draws frames over a made-up desktop, on any system |
| `examples/pictures.rs` | draws every picture in `docs/pictures` |
| `examples/desktop/mod.rs` | the made-up desktop |
| `examples/studio/mod.rs` | takes shots of the sky and saves them through `ffmpeg` |
| `examples/studio/menu.rs` | draws the tray menu picture |
| `examples/cost.rs` | times one frame of each weather |

## Being a good guest

- The window never takes clicks or focus.
- Clouds fade when the mouse goes near the top of the screen.
- It hides while a fullscreen app or game is open, and while the PC is locked.
- The window stops at the taskbar and never covers a whole screen. Windows treats a screen-sized window as a fullscreen app, which made the first version blink and hid the taskbar icons.
- When nothing moves nothing is drawn, and the app wakes four times a second to check for changes.
- Only the part of the window that changed is sent to Windows.
- Every monitor gets its own sky.
- Lightning lights up the clouds, never the whole screen, and strikes at least 4 seconds apart.
