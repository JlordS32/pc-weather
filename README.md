<h1 align="center">
  <img src="assets/logo.svg" alt="PC Weather" width="420">
</h1>

<h4 align="center">Real weather on your desktop, driven by your PC.</h4>

<p align="center">
  A free, open source weather overlay and system monitor for Windows and Linux.<br>
  It rains when memory fills up. It storms when the processor is maxed out.<br>
  It snows when you walk away, and the snow piles up on your windows.
</p>

<p align="center">
  <a href="https://github.com/JlordS32/pc-weather/actions/workflows/test.yml"><img src="https://img.shields.io/github/actions/workflow/status/JlordS32/pc-weather/test.yml?branch=main&label=test&style=flat-square&labelColor=232A4D" alt="Test status"></a>
  <a href="https://github.com/JlordS32/pc-weather/releases/latest"><img src="https://img.shields.io/github/v/release/JlordS32/pc-weather?label=release&color=448EE8&style=flat-square&labelColor=232A4D" alt="Latest release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/licence-MIT-FFC83D?style=flat-square&labelColor=232A4D" alt="MIT licence"></a>
  <a href="https://www.rust-lang.org"><img src="https://img.shields.io/badge/made_with-Rust-F4962E?style=flat-square&labelColor=232A4D" alt="Made with Rust"></a>
  <a href="#install"><img src="https://img.shields.io/badge/Windows-10_%7C_11-5A70C8?style=flat-square&labelColor=232A4D" alt="Windows 10 and 11"></a>
  <a href="#install"><img src="https://img.shields.io/badge/Linux-X11-7AB256?style=flat-square&labelColor=232A4D" alt="Linux with X11"></a>
</p>

<p align="center">
  <a href="#every-weather">Weather</a> &bull;
  <a href="#snow-that-lands-on-your-windows">Snow</a> &bull;
  <a href="#it-tells-you-why">Why</a> &bull;
  <a href="#install">Install</a> &bull;
  <a href="#use-it">Use it</a> &bull;
  <a href="#questions">Questions</a>
</p>

<p align="center">
  <img src="docs/pictures/hero.png" alt="PC Weather drawing a storm, rain, snow, fog, sun and wind side by side on one desktop">
</p>

## Every weather

You never need to open a task manager to feel that something is up. Look at the sky.

<table>
<tr>
<td width="50%" valign="top">
<img src="docs/pictures/storm.png" alt="A storm on the desktop while the processor is maxed out">
<p align="center"><b>Storm</b><br>The processor is maxed out. 85% or more for about ten seconds.</p>
</td>
<td width="50%" valign="top">
<img src="docs/pictures/rain.png" alt="Rain on the desktop while memory fills up">
<p align="center"><b>Rain</b><br>Memory is filling up. More than 80%, and it pours harder as it climbs.</p>
</td>
</tr>
<tr>
<td width="50%" valign="top">
<img src="docs/pictures/snow.png" alt="Snow on the desktop while nobody uses the PC">
<p align="center"><b>Snow</b><br>You walked away. Five minutes without mouse or keyboard, on a quiet PC.</p>
</td>
<td width="50%" valign="top">
<img src="docs/pictures/wind.png" alt="Wind on the desktop during a big download">
<p align="center"><b>Wind</b><br>A big download or upload. 3 MB a second or more.</p>
</td>
</tr>
<tr>
<td width="50%" valign="top">
<img src="docs/pictures/fog.png" alt="Fog over a desktop">
<p align="center"><b>Fog</b><br>The disk is busy. 90% of the time or more.</p>
</td>
<td width="50%" valign="top">
<img src="docs/pictures/sun.png" alt="Sun over a desktop">
<p align="center"><b>Sun</b><br>All is calm. A short hello, then a clear screen.</p>
</td>
</tr>
<tr>
<td width="50%" valign="top">
<img src="docs/pictures/night.png" alt="Moon and stars over a desktop">
<p align="center"><b>Moon and stars</b><br>The same calm, between 7 in the evening and 6 in the morning.</p>
</td>
<td width="50%" valign="top">
<img src="docs/pictures/rainbow.png" alt="Rainbow over a desktop">
<p align="center"><b>Rainbow</b><br>A storm just passed.</p>
</td>
</tr>
</table>

Weather does not stay all day. Each kind has its turn and then rests, so your screen is mostly clear. If you want it to stay, untick **Take breaks**. The exact rules are in [how it works](docs/how-it-works.md).

## Snow that lands on your windows

Snow settles on top of your windows and along the bottom of the screen. Move a window and its snow falls off. Run the mouse through a pile to sweep it away before it melts.

<p align="center">
  <img src="docs/pictures/snow.webp" alt="A window is shaken until its snow falls off, then the mouse sweeps the bottom of the screen clear">
</p>

## It tells you why

When the sky turns, a small card says what did it. For rain, and for a storm with one clear culprit, it names the app. The tray icon says the same when you point at it.

<p align="center">
  <img src="docs/pictures/storm.webp" alt="A storm with a card that reads: kite is using 71% of the processor. The storm clears and leaves a rainbow" width="800">
</p>

## It never gets in your way

- **Clicks pass straight through.** It never takes a click or the keyboard.
- **It hides for fullscreen apps and games,** and on the lock screen.
- **It steps aside.** Clouds fade when your mouse comes near the top of the screen.
- **It is light.** About 6 to 13% of one core in the worst storm at 1080p and about 20 MB of memory, measured on a Windows machine at GitHub. Linux takes a bit more, about 14% of one core and 30 MB. A 4K screen takes about four times as much while weather moves, and **How much: Light** helps. A clear screen draws nothing.

## Private

PC Weather reads how busy the processor, memory, disk and network are, how long you have been away, the names of running programs, and where your windows and mouse are. That is how it knows what to draw and who to name. None of it leaves your PC. There is no account and it makes no network calls.

## Install

You need a 64-bit Intel or AMD computer. Get the newest build from the [Releases page](https://github.com/JlordS32/pc-weather/releases/latest).

**Windows 10 and 11**

1. Download `pc-weather-windows.zip`.
2. Unzip it.
3. Run `pc-weather.exe`.

The program is not signed, so Windows may show a SmartScreen warning. Choose **More info**, then **Run anyway**, if you trust it. You can also [build it yourself](#build-from-source).

**Linux**

1. Download `pc-weather-linux.tar.gz`.
2. Unpack it.
3. Run `pc-weather`.

You need an X11 desktop with a compositor, which most desktops have, and a system from 2022 or later (glibc 2.35, such as Ubuntu 22.04 or Debian 12). GNOME also needs an extension such as AppIndicator to show tray icons. [More about Linux](docs/how-it-works.md#linux).

The first start gives you a tour of about a minute, so you see every kind of weather without waiting for trouble.

## Use it

A small weather icon sits by the clock. On Windows it is sometimes behind the `^` arrow. It shows the current sky, and clicking it opens the menu.

<p align="center">
  <img src="docs/pictures/menu.png" alt="The tray menu, and the tray icon for each kind of weather" width="800">
</p>

<sub>The pictures on this page are the app's own drawing over a made-up desktop. The menu is drawn from the app's list of choices; yours takes your system's style.</sub>

You can also type commands. If PC Weather is already running, the running copy obeys. In the folder you unpacked, start them with `./` on Linux and `.\` in PowerShell.

| Command | What it does |
| --- | --- |
| `pc-weather` | start, following your PC |
| `pc-weather tour` | show every kind of weather |
| `pc-weather storm` | pick one: `sun`, `wind`, `fog`, `rain`, `storm` or `snow` |
| `pc-weather auto` | follow the PC again |
| `pc-weather pause` | hide the weather |
| `pc-weather resume` | bring it back |
| `pc-weather quit` | close it |

## Questions

<details>
<summary><b>I started it and nothing is happening. Is it broken?</b></summary>
<br>
Probably not. A healthy PC gets a short sun and then a clear screen. Choose <b>Show me around</b> or <b>Pick a weather</b> from the menu.
</details>

<details>
<summary><b>Can I have less of it? Or more?</b></summary>
<br>
Yes. <b>How much</b> offers Light, Normal and Heavy. <b>Take breaks</b> decides whether weather rests or stays.
</details>

<details>
<summary><b>Will people see it when I share my screen?</b></summary>
<br>
Yes, unless you tick <b>Hide from screen sharing</b>. Linux does not have that choice.
</details>

<details>
<summary><b>Does it work with two monitors?</b></summary>
<br>
Yes. Every monitor gets its own sky.
</details>

<details>
<summary><b>Can it start when I sign in?</b></summary>
<br>
Yes. Tick <b>Start when I sign in</b> in the menu.
</details>

<details>
<summary><b>How do I remove it?</b></summary>
<br>
Untick <b>Start when I sign in</b>, choose <b>Quit</b>, and delete the program. Your settings are in <code>%APPDATA%\PC Weather</code> on Windows and <code>~/.config/pc-weather</code> on Linux.
</details>

<details>
<summary><b>What about macOS or Wayland?</b></summary>
<br>
Not yet. The <a href="docs/plan.md">plan</a> says why.
</details>

## Build from source

You need [Rust](https://rustup.rs).

```
git clone https://github.com/JlordS32/pc-weather
cd pc-weather
cargo build --release
```

The program lands in `target/release`.

## Docs

- [How it works](docs/how-it-works.md): when each weather starts and ends, and what every file does
- [The look](docs/look.md): colours, shapes and motion
- [The plan](docs/plan.md): what is in 1.0 and what is not

## Star history

<p align="center">
  <a href="https://star-history.com/#JlordS32/pc-weather&Date">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=JlordS32/pc-weather&type=Date&theme=dark">
      <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=JlordS32/pc-weather&type=Date">
      <img src="https://api.star-history.com/svg?repos=JlordS32/pc-weather&type=Date" alt="Star history of JlordS32/pc-weather" width="700">
    </picture>
  </a>
</p>

## Licence

[MIT](LICENSE). The font is Nunito, under the [Open Font License](assets/font/OFL.txt).
