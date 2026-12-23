# How it works

Docs are the only place explanations live. The code has no comments.

## When each weather appears

| Weather | Starts | Ends |
| --- | --- | --- |
| Storm | smoothed CPU reaches 85%, about 10 seconds of a fully busy PC | it falls under 65% |
| Snow | no mouse or keyboard for 5 minutes, CPU under 25% | you come back, or CPU passes 40% |
| Rain | memory passes 80% | memory falls under 76% |
| Fog | a disk is busy 90% of the time | it falls under 60% |
| Wind | one network connection moves 3 MB a second, both ways added up | it falls under 1.5 MB a second |
| Sun | nothing else applies | something else applies |

The table is in order: storm beats snow, snow beats rain, and so on. CPU, disk and network are smoothed over about 5 seconds, so a short spike does nothing. Rain gets heavier as memory goes from 80% to 95%, and wind gets stronger up to 20 MB a second. A storm that ends leaves a rainbow. From 7 in the evening to 6 in the morning the sun is a moon with stars. The gap between start and end stops the weather from flickering. All of this is in `src/forecast.rs`.

Weather does not stay all day:

- The sun shows for 20 seconds, at most once an hour.
- Rain lasts 3 minutes and then rests for 20, even if memory is still full. It returns early if memory climbs another 5 points.
- A storm lasts 3 minutes and then rests for 10.
- Fog lasts 90 seconds and rests for 20 minutes. Wind lasts 90 seconds and rests for 15.
- Rests are kept when the weather changes back and forth, so a busy day is still mostly clear.
- Snow falls for 5 minutes, then the pile lies still until you return, when it melts in about 20 seconds, long enough to sweep it. If the PC was locked, the snow that would have fallen is there when you unlock it.
- Time spent behind a fullscreen app does not count.
- Weather picked from the menu stays until you change it.
- With **Take breaks** off, nothing rests.

## How it knows why

When a storm or rain starts, the app looks at the running programs twice, a second apart. Programs with the same name are added up. The one that used the most processor time gets the storm, and the one holding the most memory gets the rain. A storm names an app only if it used at least 35% of the processor. When many small programs share the load, the card just says how busy the processor is. Names that mean nothing to most people, such as `svchost`, are shown as Windows. This is in `src/culprit.rs`, and the words are in `src/director.rs`.

## The tour

The first start shows every kind of weather in about a minute. It runs once, unless you start the app with a command or ask for it from the menu.

## How it is put together

Everything that decides and draws is shared: it knows nothing about Windows or Linux. Each system fills in two traits from `src/desk.rs`. A `Desk` answers questions such as "how busy is the processor" and "where are the windows". An `Overlay` is one see-through window that can be painted and hidden. `src/runner.rs` is the loop that asks, decides and paints.

## Files

| File | Job |
| --- | --- |
| `src/forecast.rs` | turns readings into weather |
| `src/canvas.rs` | puts pixels into memory, premultiplied `0xAARRGGBB` as Windows and X11 expect |
| `src/icon.rs` | draws the tray icons |
| `src/director.rs` | decides what the sky shows: the weather, the caption, the tour, the rainbow |
| `src/culprit.rs` | finds the app to blame |
| `src/ledges.rs` | works out which window tops snow and rain can land on |
| `src/settings.rs` | the settings and their text file |
| `src/order.rs` | commands, from the menu or typed |
| `src/menu.rs` | what the tray menu offers |
| `src/desk.rs` | what a system must provide |
| `src/runner.rs` | the weather loop: read, move, draw. It has its own thread so an open menu never freezes the rain |
| `src/shared.rs` | what the tray and the weather loop tell each other |
| `src/windows/mod.rs` | starts the app on Windows, one copy at a time |
| `src/windows/desktop.rs` | the Windows `Desk` |
| `src/windows/frames.rs` | finds the open windows |
| `src/windows/meters.rs` | reads disk and network |
| `src/windows/processes.rs` | lists running programs |
| `src/windows/store.rs` | keeps settings in `%APPDATA%\PC Weather` and starts the app at sign-in |
| `src/windows/sensors.rs` | reads CPU, memory, idle time and screen size |
| `src/windows/overlay.rs` | the see-through window that ignores clicks |
| `src/windows/tray.rs` | the tray icon and its menu |
| `src/windows/pacer.rs` | waits for the next frame with a precise timer, since normal waits are too coarse for 30 frames a second |
| `src/linux/mod.rs` | starts the app on Linux |
| `src/linux/desktop.rs` | the Linux `Desk` |
| `src/linux/display.rs` | the connection to X11, monitors, scaling and the mouse |
| `src/linux/frames.rs` | finds the open windows |
| `src/linux/overlay.rs` | the see-through window, painted through shared memory |
| `src/linux/phone.rs` | keeps one copy running and passes commands to it |
| `src/linux/processes.rs` | lists running programs from `/proc` |
| `src/linux/sensors.rs` | reads CPU, memory, disk and network from `/proc` |
| `src/linux/store.rs` | keeps settings in `~/.config/pc-weather` and starts the app at sign-in |
| `src/linux/tray.rs` | the tray icon and its menu, over D-Bus |
| `tests/on-windows.ps1` | runs the real app on Windows, checks it and takes screenshots |
| `tests/print-shots.ps1` | puts the Windows screenshots into the log of a test run started by hand, for places that cannot download them |
| `tests/on-linux.sh` | the same on Linux, on a hidden X11 desktop |
| `scripts/licences.sh` | gathers the licences of everything the download contains |
| `build.rs` | puts the icon and name into `pc-weather.exe` |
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
- It hides while a fullscreen app or game is open, and while the PC is locked. With two monitors, a film on one leaves the weather on the other. On Linux any unmanaged window that floats over a whole monitor counts as a lock screen.
- The window stops at the taskbar and never covers a whole screen. Windows treats a screen-sized window as a fullscreen app, which made the first version blink and hid the taskbar icons.
- When nothing moves nothing is drawn, and the app wakes four times a second to check for changes.
- Only the part of the window that changed is sent to the screen.
- Every monitor gets its own sky.
- Lightning lights up the clouds, never the whole screen, and strikes at least 4 seconds apart.

## Linux

The app needs X11 and a compositor, the part of the desktop that makes see-through windows possible. GNOME, KDE, Cinnamon and Xfce on X11 have one. On a bare window manager, run `picom`. Without a compositor the app says so and waits, because a window that is not see-through would cover the screen.

Some panels show no tray icons. GNOME needs an extension such as AppIndicator. The commands work without a tray.

Linux has no shared way to hide a window from screen sharing, so that choice is not in the menu there.

A program's name comes from its file, and from the script's name for Python and the like.

On Wayland the app starts through XWayland but has not been tested there.

## Windows

**Hide from screen sharing** needs Windows 10 version 2004 or later. Older versions may show a black area instead.

The program carries the C runtime inside it (`.cargo/config.toml`), so a clean Windows needs nothing else.

Five minutes without mouse or keyboard counts as being away, even with a video playing in a normal window. A fullscreen video hides the weather.

## Release

Run the Release workflow by hand to build the packages without publishing them. To publish, raise the version in `Cargo.toml`, add it to `CHANGELOG.md`, update `docs/release-notes.md`, and push a tag such as `v1.0.0`. `.github/workflows/release.yml` tests, builds and packs both systems and publishes the release with checksums.
