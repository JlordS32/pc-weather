# Plan for 1.0

The small version proves the idea. 1.0 is something people keep running, film and show to others.

What makes it different: other desktop weather apps ([Windhawk Desktop Weather](https://windhawk.net/mods/desktop-snowfall), [Let It Rain](https://github.com/riyasy/RainProject)) play the weather you pick. This one shows how your PC is doing.

## In 1.0

| Step | What | Why |
| --- | --- | --- |
| 1 | Weather touches your windows: snow settles on top of them, rain splashes off them, a moved window drops its snow | the part people will film |
| 2 | Your mouse sweeps snow away | fun, and it keeps the taskbar usable |
| 3 | It says why: "Storm: chrome is using 71% of the CPU" | turns a toy into something useful |
| 4 | More weather: wind follows your internet use, fog when the disk is busy, a rainbow after a storm, a moon and stars at night | healthy PCs get something too |
| 5 | A one minute tour on first start, and from the menu | most PCs are fine, so most people would never see a storm |
| 6 | Remembered settings: how much weather, how often, start with Windows, hide from screen sharing | keeps it running day after day |
| 7 | Linux on X11 | the same sky on a second system |
| 8 | An icon, a README with pictures, and a release that builds itself | ready to download |

## Not in 1.0

- macOS. The sky code would work there, but nobody here can see it run, so it would ship untested.
- Wayland on its own. It has no shared way to float over other windows. X11 desktops and XWayland are what step 7 covers.
- Sound. Thunder at random is the quickest way to get uninstalled.
- A settings window. The menu is enough.

## Rules for every step

- The app must never be the reason for the weather. Budget: under 15% of one processor core at 1080p while weather is moving, close to nothing when it is clear.
- It never takes a click, never takes focus, never covers a whole screen.
- Tested on a real Windows machine through GitHub, never on somebody's screen without asking.
- No comments in code. Docs hold every explanation.
