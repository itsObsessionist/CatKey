## Cat Key 2.25.16: lighter and smoother

**⬇ [Windows](https://github.com/itsObsessionist/CatKey/releases/latest/download/CatKey-Setup-x64.exe)** · **[Mac](https://github.com/itsObsessionist/CatKey/releases/latest/download/CatKey-mac.dmg)** · **[Linux (.deb)](https://github.com/itsObsessionist/CatKey/releases/latest/download/CatKey-linux-amd64.deb)** · [AppImage](https://github.com/itsObsessionist/CatKey/releases/latest/download/CatKey-linux-x86_64.AppImage). Already have Cat Key? Check for updates brings it, on each system.

Nothing is gone, nothing looks different, and none of your settings or shortcuts change: Cat Key just asks less of your processor.

**Lighter on the processor**
- **The settings window rests while you work elsewhere.** Its cats, the shiny chips and the pulsing dots made the whole page redraw itself 60 times a second, and with a page of cats that kept more than a whole processor core busy, even behind your other windows. Now everything in it holds still while another window is yours, and moves again the moment you come back. With the window behind others it uses no processor at all.
- **The island's music bars** grow by scale instead of being laid out again every frame: the same bars, for less.
- **The widgets** stop asking where your pointer is when no cat clock or eye is showing to follow it (they asked 11 times a second for nothing).

**Fixed**
- **Cat Spot never waits on Cat Key itself (Windows).** Listing your windows read the titles of Cat Key's own windows too, and each of those waits for Cat Key's window thread. While Cat Key was busy making a window, Cat Spot could take seconds to open. Cat Key's own windows are now left out before any title is read. The Cat Taskbar's list got the same fix.
- **Cat Key's log** no longer mixes two lines into one when two things happen at once.

**Checked on real Windows, Mac and Linux machines before release:** a new install with every part up, Copy text reading a wide line and a whole card, the keyboard, the MCP connection, and on Windows the full demo (the wave, the island, Cat Spot, Copy text and paste, the browser in two keys, the desktop, every wallpaper), with Cat Spot on screen in 86 to 281 ms on GitHub's slow build machine.
