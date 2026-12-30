## Cat Key 2.25.15 for Linux (beta): Cat Key comes to Linux

**⬇ [Download for Linux (.deb)](https://github.com/itsObsessionist/CatKey/releases/latest/download/CatKey-linux-amd64.deb)** for Linux Mint 22, Ubuntu 22.04 and 24.04 and Debian 12 · **[AppImage](https://github.com/itsObsessionist/CatKey/releases/latest/download/CatKey-linux-x86_64.AppImage)** for other systems · [Windows](https://github.com/itsObsessionist/CatKey/releases/latest/download/CatKey-Setup-x64.exe) · [Mac](https://github.com/itsObsessionist/CatKey/releases/latest/download/CatKey-mac.dmg). Already have Cat Key? Check for updates gets each system its own.

This is the first version for Linux; Windows stays on 2.25.13 and the Mac on 2.25.14, and neither is asked to update.

**New: Cat Key for Linux (beta)**
- **Cat Spot on the Super key** (the one with the Windows logo): your open windows with their numbers and your own letters, Copy text, Screenshot, Area shot, Draw, Desktop, Files, what's playing and the focus timer, and a search for apps, files and the web.
- **Copy text** reads the words in any part of your screen with Tesseract, the free text reader (the .deb brings it along; otherwise Cat Key installs it when you press Allow).
- **Your shortcuts and remapped keys** in every app, on X11 and on Wayland.
- **The Cat Island, CatGPT, the Shortcut Library and Trainer, the App Switcher's corners, Cat Finder, sounds and ambience.**
- **A welcome on the first start** that walks you through the one thing Linux asks: keyboard access. Installing the .deb gives it; the AppImage asks for your password once.
- **Best on Linux Mint 22 and Ubuntu 24.04.** On Ubuntu's default Wayland session, Cat Spot sees only the windows of X11 apps (GNOME doesn't let other apps see the rest): "Ubuntu on Xorg" at the login screen gives you all of them.
- **Coming to Linux later:** the Cat Taskbar, the live wallpaper, the widgets, Drift, the Shortcut Coach and screen recording.

### Also in 2.25.14 (Mac): a welcome that walks you through

**New (Mac)**
- **A new install opens with a welcome:** everything is already on (Cat Spot on ⌘ Space, the island, the Cat Dock, your cat's live wallpaper, the widgets; typing sounds stay off), a button to try Cat Spot, and the two things your Mac asks you to allow for it all to work: Accessibility (your keys and Cat Spot in every app) and Screen Recording (Copy text, screenshots, window names), each with Allow beside it. Nothing changes for anyone who already has Cat Key.

**Fixed (Mac)**
- **A key you give an app in Cat Spot is saved on its own.** Cat Spot used to save its whole copy of your keys each time, so a copy from before a change elsewhere could undo it, and the settings window could too. Each key is now set or taken off by itself, and nothing else writes over your keys (Windows got this in 2.25.13).

### Also in 2.25.13 (Windows): your keys stay, and Copy text reads

**Fixed (Windows)**
- **Cat Spot keeps the keys you set.** A key was kept by the exact place of the app's program, and apps from the Microsoft Store (Claude, WhatsApp, Dia…) and apps that update themselves into a new folder (Discord, Wispr Flow, Slack…) move there with every update. After the app's next update its key found nothing: the app got a number instead, and the key opened nothing. And an app that was open and the same app pinned but closed were two places, so the key showed on one and a number on the other. Now a key follows the app, whatever its version, open or pinned, and keys and pins that pointed into an old version's folder move to the app itself the first time this version starts. No key you set is changed or dropped.
- **A key is saved on its own.** Cat Spot used to save its whole copy of your keys each time, so a copy from before a change elsewhere could undo it; the settings window could do the same. Each key is now set or taken off by itself, and nothing else writes over your keys.
- **Copy text reads a whole line, or a big part of the screen.** It made the picture two or three times bigger before reading it, and a wide line of text then came out bigger than Windows' reader takes, so it said “drag around less” instead of reading. It now makes the picture as big as the reader takes (and smaller when the area is bigger than that), reads the screen once the dimming is really gone, sees windows drawn in layers too, and when the reader of your Windows language finds nothing, tries the other languages Windows reads.

**New**
- **A new install opens with a welcome:** everything is already on (Cat Spot on the Windows key, the island, the Cat Taskbar, your cat's live wallpaper, the widgets; typing sounds stay off), a button to try Cat Spot, and the one thing Windows asks you to allow so it works in admin apps too.
### Also in 2.25.12: the Cat Spot page opens

**Fixed**
- **The Cat Spot settings page shows itself:** clicking Cat Spot in the sidebar showed your shortcuts instead (the page was there, but the shortcuts list stayed over it).
### Also in 2.25.11: Cat Spot remembers

**Cat Spot**
- **The keys you give things stay,** through restarts, updates and new installs, on Windows and on a Mac: they're kept in Cat Key's settings file now (the ones you'd already set come over by themselves).
- **Your own keys look different:** filled in your cat's colour. The rest are automatic: the pinned apps get 1, 2, 3… in the Cat Taskbar's order, then the other open ones; a key you set is never moved or used for anything else.
- **Cat Spot has its own settings page** (under Desktop): the key that opens it, a switch for each of its tools and cards (Copy text, Screenshot, Area shot, Record, Record area, Draw, Desktop, File Explorer or Finder, what's playing, the focus timer), and your own keys, each with Remove.
### Also in 2.25.10: updates that go through

**Fixed (Windows)**
- **Updating no longer gets stuck.** Right after the new version downloaded, Windows' virus check (Defender) was still reading it, and Cat Key gave up the moment it couldn't start it ("used by another process"), every time. It now waits for the check to finish and carries on, and each download has a name of its own. If you're on 2.25.8 or older, install this one by hand once (the download link above); updates go on by themselves from then on.
### Also in 2.25.9: your voice and the computer's sound, each on its own switch

**Recording (CatGPT)**
- **A headphones button beside the microphone,** on the recording's controls and on the island's card: the computer's own sound (what plays through your speakers or headphones: a video, a call, a game) goes into the recording, or doesn't. The microphone is your voice; the headphones are the computer. Each switches on or off by itself, even part way through a recording, and both are remembered for the next one.
- **On Windows the two are mixed together,** in step with the picture. On a Mac, macOS's own recorder can't take the computer's sound, so its headphones button says so (the microphone works as before).
### Also in 2.25.8: Cat Spot does it all, and every pin has its own icon

**Cat Spot** (the Windows key, or ⌘ Space)
- **Everything the island does, right on top:** copy text off the screen, a screenshot or an area shot, record the screen or an area (Stop while it records), draw, show the desktop (on a Mac too, now) and open File Explorer or Finder. Under them, what's playing with its controls (Windows) and the focus timer: 5, 15, 25 or 50 minutes, or pause and stop it.
- **Any of those can have a key of its own,** like an app: point at it, click the little key and press a letter.
- **Give anything you find a key, straight from the results:** an app that isn't open, a folder (Downloads, Documents…), a file. It's pinned to the Cat Taskbar at the same time, so there's no more opening an app first to pin it. Folders open in File Explorer or Finder.
- **Search finds actions and places too** ("ocr", "record", "downloads"), "timer 10" starts a 10-minute timer, and the last result is always **Search the web** (or **Go to** for an address), in your own browser.

**Fixed (Windows and Mac)**
- **Pinned apps show their real icon, and open:** apps that update themselves into a new version folder every time (Discord, Gemini, Slack…) left their pin pointing at a folder that's gone, with a blank icon. Pins now follow the app to its current version (and are mended when Cat Key starts). On a Mac, a pin that named the program inside an app shows the app's own icon.

**Fixed (Windows)**
- **Cat Finder never goes dead after a hiccup:** a window that was on its way out is made again, and one that didn't finish opening no longer blocks the button for good. The log says each step.
- **Windows' own Start no longer sneaks in with the Windows key** (from 2.25.6): if Windows ever stops asking Cat Key's keyboard hook, Cat Key still hears the key, closes that Start at once and opens Cat Spot.
### Also in 2.25.6: no stray Start, even in a slow moment

**Fixed (Windows)**
- **Windows' own Start no longer sneaks in when you press the Windows key for Cat Spot.** Once in a while Windows quietly stops asking Cat Key's keyboard hook (it does that when a key takes a hook too long, often right after a window opens), and the next Windows key went straight to its Start. Cat Key now also listens to the keyboard itself: if Start opens from a lone Windows key anyway, it closes at once (and again if it needs to) and Cat Spot opens, the way you meant. No more clicking around to get rid of it.
- **The log says which key was slow** in Cat Key's hook, so the moments Windows drops it can be pinned down and done away with.
### Also in 2.25.5: the island and the taskbar rest

**Lighter (Windows and Mac)**
- **The island and the Cat Taskbar stop redrawing all the time.** The cat's tail swish, the island's blink and the taskbar's CatGPT sparkle were endless animations, so the screen was redrawn on every frame all day (on a PC, about a tenth of a core each plus the graphics work). They now play once every few seconds, and nothing is drawn in between. They look the same.
- **The privacy dot holds steady** while an app uses the microphone or camera, instead of breathing (a call can hold the microphone for hours).
- **Those little moves no longer make the island re-measure its outline.**
### Also in 2.25.4: Cat Spot, and no more stray Start

**Cat Spot** (the wide panel in the middle of the screen that the Windows key or ⌘ Space brings up now has a name)
- **Its shadow falls whole,** soft all round, instead of being cut off in a straight line at the window's edge. A click anywhere around it puts it away.

**Fixed (Windows)**
- **The Windows key never opens Windows' own Start or Search as well as Cat Spot.** When it's Cat Key's key, Windows doesn't hear the press at all unless another key comes with it (then the Windows key goes first, so Win + E, Win + Shift + S and the rest work as always; Win + L locks the PC). Before, Windows heard the key go down and a slow moment let its Start open too, and closing that closed Cat Spot, which had to come up again.
### Also in 2.25.3: the switcher in the middle

**The paw switcher's own key (the Windows key, or ⌘ Space)**
- **It opens wide, right in the middle of the screen,** wherever the pointer is: a big search bar on top, your open apps as tiles with their keys, one line of hints below. Press an app's key, use the arrows and Enter, or just start typing to find apps, files, folders and settings. Moving the mouse no longer closes it; Esc, a click elsewhere or the key again does.

**Recording an area (Windows and Mac)**
- **Everything outside the area dims while it records,** with a thin ring just outside the area, so what's in the video is plain at a glance. The ring and the dim are never in the video, clicks go straight through, and the island and the recording controls stay bright.

**Fixed (Mac)**
- **Picking an area always starts from the whole screen again.** Screenshots and text grabs used macOS's own crosshair, which remembered the last area recorded and kept the next pick to it; every pick now uses Cat Key's own picker, the same one as on Windows. Area screenshots no longer have the pointer in them.
- **Grabbing text (OCR) works again,** reading a sharp picture of the area with macOS's own text recognition, and saying in the log why if it can't.

**Lighter (Windows)**
- **The usage note lists every page process and every window,** to pin down the one page process that keeps a core busy on some PCs.
### Also in 2.25.2: knowing what costs what

**Windows**
- **The usage note in Cat Key's log now names who's busy:** each busy web-view process by the window it draws (the island, the dock, the widgets, the wallpaper…) or as the graphics helper, and, when Cat Key itself is working hard, its busiest threads. It's what the next round of trimming is measured with.
### Also in 2.25.1: the tucked dock stays tucked

**Fixed (Mac)**
- **Pointing at the island (or anywhere but the bottom edge) no longer brings up a tucked-away Cat Dock.** Once a window has covered it, it stays away and comes up only while you touch the bottom edge, then goes away again.

**Lighter still**
- **Cat Key's windows measure their outline 30 times a second on a timer** while something on them moves, instead of waking on every frame of the screen.
- **The dock's edge watcher rests while the pointer rests.**
### Also in 2.25.0: lighter on your computer

**Faster and lighter, nothing given up**
- **Cat Key's little idle moves no longer keep the computer busy.** The cat's eye sniffing on the Cat Dock, Cat Finder's blink, the widgets' eye and clock tail, and the paw's tail now play as one short move every few seconds. Before, each ran as an endless animation that made its window recalculate every frame of the screen (120 a second on a ProMotion Mac), even through the still parts. They look the same.
- **The Cat Dock's moves wait while it's tucked away**, out of sight.
- **Mac: Cat Key watches the pointer closely only near what it draws, and rests when the pointer rests.** The widgets' window covers the whole screen, so the pointer was being read 120 times a second everywhere.
- **The widgets' eyes ask where the pointer is only while it moves** (17 times a second before, moving or not).
- **A living wallpaper wakes its window 30 times a second, not 120**.
- **Mac: the island no longer asks the menu bar for room every second** unless the eyes and clock beside the notch are on.
- The dock's edge watcher and the corner switcher look less often far from the screen's edges, and just as quickly near them.

**Fixed (Mac)**
- **A tucked-away Cat Dock comes up only when you touch the bottom edge**: not when another app comes forward, a window moves off it, or you use the island or the menu bar.
### Also in 2.24.4: small fixes

Small tidy-ups behind the scenes; nothing changes in how Cat Key works.

### Also in 2.24.2: tuck the Cat Taskbar away, your way

**New**
- **The Cat Taskbar has Tuck it away: Never, Over full windows or Always**, like the Mac's Cat Dock. Over full windows: while a maximized window is in front it slides away and that window gets the whole screen; point at the edge and it's back. Always: hidden until you point at the edge.
- **It comes and goes as quickly as the Mac's**: back the moment the pointer reaches the edge, gone a moment after it leaves the bar.

**Fixed**
- **No more coloured glow round the open island**, the CatGPT card included, and none on the glass look either (its tint, rim and the light under it were still in your colour).
### Also in 2.24.1: the Windows key is the paw's

**Fixed**
- **The Windows key opens only the paw switcher.** Cat Start no longer opens from it (the cat's eye on the Cat Taskbar opens Cat Start), and when Windows' own Start or Search tries to open anyway (a key press Windows kept from Cat Key for a moment), it's closed straight away, watched for every 25 ms right after the key, and the paw switcher comes up instead.
- **No more Windows Search popping up a moment after the switcher opened**: Windows could still think the Windows key was held, so the next key you typed was Win + that key. Cat Key now makes sure Windows lets go of it.
- **The paw switcher comes up faster**, and grows in quicker.
- **Mac: the auto-hide Cat Dock comes and goes quickly.** It shows as soon as the pointer reaches the edge, and goes about a seventh of a second after the pointer leaves the bar (it waited almost half a second, plus another two thirds). Sliding in and out is snappier, and Cat Key no longer waits on the Mac's main thread twenty times a second to check where the bar is, which made it lag.
### Also in 2.24.0: the paw switcher on a key

**New**
- **Press the Windows key (⌘ Space on a Mac) and the paw switcher pops up right beside the pointer**, on whichever side has more room, growing out of the pointer like the paws do. Press an app's letter or number and you're there, and it's gone. Give an app its own key for good from its row and that key stays locked to it. Move the pointer away, click somewhere else or press Esc and it goes.
- **Space searches, like a Start menu**: your open windows, then apps, settings, files and folders. A letter no app has starts a search too. Arrows and Enter open what you found.
- **Pick its key** in App Switcher → Bring it up with a key: the Windows key, Ctrl + Space, Alt + Space and more (⌘ Space, ⌥ Space, ⌃ Space on a Mac), or no key. Win + E and other combos still go to Windows, and the cat's eye on the Cat Taskbar still opens Cat Start.
- **The parts button sits right beside Awake** on your profile and glows: All parts on, Custom or All parts off, with how many are on. Click it and a drawer opens with every part's switch.

**Better**
- **Custom remembers your mix**: go All on or All off, then Custom, and your own mix comes back.
- **Flipping a part's switch no longer makes the page jump.**
- **Mac: the Cat Island rests exactly as wide as the notch**, so it never covers the menu bar. Want the eyes and clock beside it back? Cat Island → Eyes and clock beside the notch.

**Fixed**
- **The Cat Taskbar's wave no longer lifts the bar's ends** (it bent the corners on the Mac).
- **Mac: the Cat Dock's wave keeps up with the pointer** instead of stalling and catching up in jumps.
- **Mac: picking an area to record no longer sticks to the last area** or shows the whole screen picked for a moment.

**Gone**
- **The old cat ball on the screen's edge.** The island does everything it did: your shelf, your copies and the timer are all still there.
### Also in 2.23.0: every part on or off from your profile

**New**
- **Your profile has one switch for all of Cat Key.** All on, All off, or Custom. Open "Each part" under it and turn single parts on or off: the shortcut manager, the island, the taskbar, the switcher, Alt+Tab, Drift, widgets, the wallpaper, the cat ball, paw prints, the coach and the sounds. Each switch is the same one as on that part's own page, so they always agree. When some parts are on and some off, it says Custom.
- **Keep only the shortcut manager on** (or anything else): turn everything off, then turn back the one you want.
- **The Cat Taskbar and the Cat Dock have a Size slider** (70 % to 160 %), on Windows and Mac. Windows' room for the taskbar grows and shrinks with it.

**Better**
- **The three-finger swipe between apps is about twice as fast** on Windows: a short swipe now moves through your apps.

**Fixed (Mac)**
- **The auto-hide dock no longer lags or freezes**, and the wave follows the pointer again. Cat Key measures the dock away from the pointer's watch, keeps the dock open a little past its edge so it doesn't flicker, and re-measures when the dock moves.
- **The auto-hide dock hides when the pointer leaves** on Retina screens too (it waited for twice the distance).
### Also in 2.22.3: minimised windows come back

**Fixed**
- **Picking a minimised window brings it back** (Windows): from the paw's list in the corner, with its number or letter, from Cat Key's Alt+Tab row, and with a three-finger swipe. Cat Key used to ask the window to come back and, in the same breath, ask Windows to put it in front, which did nothing while it was still down in the taskbar. Now it waits until the window is really back, then brings it forward the way Windows' own switcher does, and tries a second way if the first is refused. What happened is written to the log.

### Also in 2.22.2: the island's corners, really fixed
**Fixed**
- **The resting island has its round corners back, for good.** The cause is found: a shape with fully round ends on a long box (the resting notch, the recording's little pieces beside it) was being cut out of the window as one wide oval, which shaved its bottom corners off flat a moment after it settled. It's cut as the pill it is now. This was Windows only; a Mac never cut it.
- **No glow on the CatGPT card.** The coloured glow around the open island on the CatGPT tab, and the wash of colour inside it, are gone: just the card.

### Also in 2.22.1: clearer liquid glass, a slow rolling wave, and a measured footprint
**Changed**
- **Liquid glass is clear glass now.** It was frosted: a heavy blur under a dark tint. Now what's behind the island and the taskbar stays readable through them, with only a light softening, and the rim bends the picture hard, which is what makes glass look thick. The open island keeps a little more smoke so its words stay easy to read over anything.
- **The taskbar's wave is wide and low.** The bar's edge rolls up gently over a few icons either side of the pointer and settles again, instead of standing up as a narrow peak.

**New**
- **Cat Key measures itself.** Every five minutes its log gets one line: how much of the processor Cat Key and its windows used, and how much memory. So "is it heavy?" has a real number, measured on your own computer.

### Also in 2.22.0: pause a recording, one smooth wave, and a tidier basket
**New**
- **Pause a recording** (Windows). A pause button sits with the recording's controls beside the island: press it and nothing more goes into the video, press it again and it carries on. The video has no gap, and the time stands still while it's paused.
- **Folder** on the island's CatGPT card opens the folder your screenshots, recordings and drawings are kept in (with only recordings picked, straight to the recordings).
- **All and None** are two buttons now, so one press lets everything go. The CatGPT page gets **Pick all** too.

**Fixed**
- **The island keeps its smooth round shape once it settles.** Windows cuts a window's outline on whole pixels with no soft edge, and Cat Key cut exactly along the island's curves, so a moment after closing its corners looked chewed. Every outline is now cut a touch wide, so the island's own smooth edge is what you see. The taskbar's corners, ears and tail gain the same.
- **The taskbar's wave is one wave.** Two icons growing side by side made two bumps with a step between them; now the bar's edge rises once and comes down once, wherever the pointer is. A stray dark sliver beside the wave is gone too.
- **OCR on Windows is sturdier**: it reads on a thread of its own, falls back to any reading language Windows has, tries again with more contrast (big pale letters over a picture), and says plainly when Windows has no text reading installed. What happens is written to Cat Key's log.

### Also in 2.21.3: three-finger swipes that stay Cat Key's, a clean island, a quicker wave
**Fixed**
- **Three-finger swipes stop bringing up Windows' big switcher.** Windows reads its swipe setting only when you sign in, and Cat Key used to hand the swipe back to Windows every time it quit or updated, so by your next sign-in Windows had it again. Now it stays with Cat Key until you turn the swipe off. Sign out of Windows and back in once, and every three-finger swipe brings up Cat Key's row alone; the island reminds you if Windows' switcher still shows.
- **The closed island keeps its clean rounded corners** after you open and close it: Windows could keep showing a sliver of the open island's black by its ears, so it looked like a club. The island now draws itself again once it has settled.
- **Picking an area opens fresh every time.** The picker could come back showing the last area you dragged, as if it were locked to it.
- **The taskbar's wave keeps up with the pointer.** It follows by time rather than by frames, so a slow frame never leaves it behind, and the window's outline no longer traces the swell on every frame.

### Also in 2.21.2: OCR on the island, and a smoother Mac
**New**
- **OCR** on the island's CatGPT card. Press it, drag around any text on the screen, and the words are on your clipboard, ready to paste. The reading happens on your computer, by the system's own text recognition (Windows' OCR in the languages you have in Windows, or macOS's Vision); nothing is sent anywhere.

**Fixed**
- **The Mac Dock's wave keeps up with the pointer.** Cat Key watches the pointer twice as often over the Dock, and the wave no longer makes the page lay itself out again for every icon on every frame.
- **Capturing an area on a Mac** uses macOS's own crosshair (with its loupe and sizes), smooth and instant.
- **Picking an area to record** is quicker to draw on big screens, and on a Mac the first press starts the drag and Esc works straight away.
- **Recordings on a Mac don't stutter**: the stills taken beside them for the AI come less often and at low priority.

### Also in 2.21.1: real liquid glass on the island and the taskbar, and the cat is whole again
**New**
- **Liquid glass you can see through** (Appearance › Background › Liquid glass, Windows). The island and the taskbar now show the screen just behind them, softly blurred, its colours lifted and bent at the rim the way thick glass bends what's behind it, with a lit edge and a breath of your cat's colour. The taskbar, its swell and the curved corners at the screen's edge are one piece of glass with one rim. To read the screen behind themselves without seeing themselves, the island and the taskbar stay out of screenshots, recordings and screen sharing while Liquid glass is on. On a Mac they are smoky glass for now.

**Fixed**
- **No more blurred box over the desktop.** 2.21.0 asked Windows to blur behind the island and the taskbar, and Windows blurred their whole window box, not just what they show. They draw their own glass now.
- **The cat's ears and tail are back** on the taskbar, the tail on the right where it belongs (2.21.0 pulled them into the row of icons).
- **A clicked app shakes where it stands** instead of jumping up and down.

### Also in 2.21.0: a taskbar that grows out of the screen's edge, and glass everywhere
**New**
- **The taskbar sits on the screen's edge like a notch** (the new default). It no longer floats: its side against the edge is square and its two corners curve outward into the edge, as if the screen's own frame flowed up into it. Prefer it floating? Pick **Island** under Shape on the Cat Taskbar page (and the Cat Dock page on a Mac).
- **The swell wave** (the new default). Point at an icon and the bar's own edge rises around it like a wave and settles as you move along, so an app grows inside the bar instead of jumping out of it. **Lift**, the wave from before, is one tap away under "How the wave moves".
- **Liquid glass reaches the island and the taskbar** (Appearance › Background › Liquid glass). The island, its shoulders, ears and tail, the taskbar, its corners and its swell all go see-through and blurred, with a sheen, a lit rim and your cat's colour glowing softly along the edge. The blur stays on even though neither is ever the active window. Black stays the default.
- **Future ideas are on the project page**: an animation speed slider, launcher extras in Cat Start, panels that grow out of the bar, and more glass.

**Fixed**
- **Switching cats changes the island's and the taskbar's colour again.** A colour picked by hand used to stay on every cat; now a new cat brings its own colour everywhere, and a note offers to keep the one you picked.

### Also in 2.20.1: three-finger swipes reach Cat Key's Alt+Tab
**Fixed**
- **Three-finger swipes on the trackpad now drive Cat Key's row** (Windows). Many trackpads send a three-finger touch in two reports, the second carrying on the first; Cat Key read the second one's empty slots as a finger lifting, so it never saw three fingers at once. It counts them right now.
- If Windows' own switcher still comes up with it, Windows hasn't taken the new swipe setting yet: sign out and back in once. Cat Key notes it in its log when that happens.

### Also in 2.20.0: Liquid glass, a smoother island, trackpad swipes through Alt+Tab
**New**
- **Liquid glass** (Settings › Appearance › Background). Your screen shows through Cat Key, blurred and lit like glass: the main window, Cat Start, the switcher and the Alt+Tab row. Windows uses its own Acrylic; a Mac uses Apple's Liquid Glass on macOS 26 and later. Heads-up: it's the look that costs the most to draw, so a slow or busy computer may feel it. With Windows' "Transparency effects" off, a nearly solid tint stands in.
- **How things open: Smooth or Springy** (Settings › Appearance › Motion). Smooth is new and the default: the island morphs out of its pill in a fifth of a second, settles with a breath of overshoot, and its inside comes into focus from a blur, the way a notch app does. Springy is the bouncy spring from before.
- **The privacy light** (Windows). When an app uses the microphone, the camera or captures the screen, the island says so once ("Snipping Tool is using the microphone") and shows which app and for how long, with an orange, green or purple light on its edge while it lasts.
- **Three fingers on the trackpad drive Cat Key's Alt+Tab** (Windows). Slide sideways and the row comes up and follows your fingers, one window per step; lift them and the one you're on comes to the front. While this is on, Windows' own three-finger swipe steps aside (three fingers up and down still show every window and the desktop), and it comes back when you turn this off or quit. Settings › App Switcher › Alt+Tab.
- **Alt+Tab has its own section** on the App Switcher page, with a clear choice: **Icons only** (one slim row) or **Icons and a preview** (a live look at the window above the row).
- **Right-click the Start button** on the Cat Taskbar for Windows' own Start (Shift and right-click for the menu of extras).

**Fixed**
- **The island is never cut off while it opens or closes.** Its window used to change shape on every frame of the animation, a beat behind it, so parts of the island vanished for a moment (most often when another app opened). The window now keeps its whole shape while the island moves, and works out the exact one only once it has settled: smoother, and less work for the computer.
- **Alt+Tab brings stubborn windows forward** (some apps, like Dia, refused): it asks the way Windows' own switcher does.

### Also in 2.19.12: Alt+Tab at once, with or without the peek, a glass row, and touchpad swipes (Windows)
**Better**
- **The Alt+Tab row is up the moment you press Tab.** It used to wait a beat first (so a quick flip showed nothing), and that read as lag.
- **The peek is yours to turn off**: Settings › App Switcher › A peek of the window. Off, the row is only the icons and the name.

**New**
- **Swipe through the row on a touchpad.** Windows' own three-finger swipe opens Windows' switcher, and nothing can take that over; but Windows lets a swipe press a shortcut. In Windows' touchpad settings › Advanced gestures, set three-finger swipe left to Ctrl+Alt+Shift+F11 and right to Ctrl+Alt+Shift+F12 (Settings › App Switcher has the button). Each swipe moves along Cat Key's row; hold still a moment and it switches.
- **Glass row** (off unless you turn it on): Settings › App Switcher › Glass row. The row becomes a sheet of frosted glass, your screen showing through it, blurred. It makes the graphics card work a little harder while the row is up, and needs "Transparency effects" on in Windows.

### Also in 2.19.10: Cat Key's own Alt+Tab, one small row with a live peek (Windows)
**New**
- **Cat Key's own Alt+Tab** (Windows). Hold Alt and press Tab: your open windows' icons in one compact row in the middle of the screen, the one you're on lit, its name underneath, and a live peek of that window above the row (Windows draws it straight from the window, so it costs next to nothing). Tab walks along it (Shift+Tab or ← walks back), let go of Alt to switch, Esc puts it away, or click an icon. A quick Alt+Tab flips straight to the window before, without showing anything. Rather keep Windows' own? Settings › App Switcher › Cat Key's own Alt+Tab.

**Fixed**
- **The Drift button goes away when it should** (Windows): once shown, it could stay on screen after a click or when the pointer left.
- **The paws never show among your apps in Alt+Tab** (Windows), in Cat Key's row or Windows' own. They were only marked as "not an app", and Windows could drop that mark for a moment. They now belong to an unseen window of Cat Key's, and Windows never lists a window that belongs to another. The same goes for the island, the Drift bubbles and Cat Key's other little windows.

### Also in 2.19.8: Cat Start finds every app, and your copy and paste work on the island
**Fixed**
- **Cat Start finds every app on your computer** (Windows). It only knew apps with a shortcut in the Start-menu folders, so Store apps (Media Player, Sticky Notes…) and some others never came up. It now reads the same list Windows' own Start shows, with their icons.
- **An app you just installed is there**: the list is read again each time Cat Start opens (it was read once, when Cat Key started).
- **Your own copy and paste shortcuts work in Cat Key's text boxes**: the island's web box, the little browser's address bar, Cat Start, CatGPT. Windows sometimes hands a key straight to the box, past Cat Key's keyboard listener, and Alt+C or Alt+V then did nothing there. The boxes now do the copy, paste, cut, select all, undo and redo themselves when that happens.

**Better**
- **Search forgives**: "notch pixel" finds NotchPixel, "code visual" finds Visual Studio Code, and a slip like "notpad" still finds Notepad. Up to eight apps show before files.
- **Not here? Look in Windows Start**: at the end of every search (Windows). It opens Windows' own Start this once, with what you typed already in it. The **Windows Start** button on Cat Start's first row still opens it empty.
- The log now says which key Windows kept from Cat Key and over which app, to find out why it happens.

### Also in 2.19.7: Drift, in beta: it works on Windows, and bubbles stay on top
**Fixed**
- **Drift works on Windows.** The Drift button and the bubbles were cut to nothing as they came up, so you couldn't see them or click them. They take their shape from Cat Key now, and they come up without taking the focus from the window you're in.
- **The Drift button drifts the window it sits on**, whatever has the focus.

**Better**
- **The Drift button is always there**, faded, on the top bar of the window you're in, and lights up when you point at it. Rather have it only when you point at the top bar? Settings › Drift › When the button shows.
- **Click a bubble and the window comes back where it was, at its size**, or next to the bubble on the side with the most room (smaller if that side is short, so it never covers the bubble): your pick in Settings › Drift › Clicking a bubble. Right-click a bubble for the other one.
- **Bubbles float over everything**, other always-on-top windows too.
- **Open the app any other way and its bubble goes by itself**: the taskbar or Alt+Tab on Windows (a window in a bubble keeps its taskbar button now), the Dock or Cmd+Tab on a Mac, Cat Key's switcher, or the app itself.
- **A new install starts with the live cat wallpaper**, synced with your cat, **and the typing sounds off** (the copy and paste clicks stay on). Already set up? Nothing changes.
- **Drift is marked Beta** while it settles in. Every release is now checked on Windows for each Drift step: into a bubble, back where it was, next to the bubble, from the Drift button, and gone when the window's opened another way.

### Also in 2.19.6: Drift you can find, and a line on every page
**Fixed**
- **The Drift page opens.** Clicking Drift in the sidebar left your shortcut list on screen; now its own page comes up.

**Better**
- **The Drift button shows on any window's top bar.** Point anywhere on the top of a window (its title, its tabs) and a small Drift button with a bubble comes up, just left of the window's own buttons. It used to need the pointer right on one spot, and it was three plain dots.
- **The Drift page starts with how to use it**: point at the top of a window, click Drift, click the bubble to get it back, with a little picture. The keys for it are at the bottom now, marked optional.
- **Every page says what it's for**: Your shortcuts and your profile got their line too.

### Also in 2.19.5: admin mode without Windows asking every time
**Better**
- **Admin mode asks once** (Windows). When you open Cat Key, or an update restarts it, it starts as administrator through a task of its own, and Windows' question doesn't come back each time. Windows asks when you first switch admin mode on (or once more, the first time after this update); switch admin mode off and the task goes.
- **Updates try again** when a download doesn't finish (right after a release, or on a shaky connection), up to four times, before giving up.

### Also in 2.19.4: drops on the island in admin mode, take two
**Fixed**
- **Dropping files and pictures on the island, on Windows in admin mode.** The window under the pointer on the island belongs to the web view, and Windows stopped the drop there. Now, while you drag something to the island, the island opens and a window of Cat Key's own lies over it to take the files.
- **The Record card no longer stays on "Recording" after you stop.** However a recording stops (the controls beside the island, a shortcut, the card, the time limit), the island hears about it.
- **A tucked-away Cat Dock or Cat Taskbar comes back when you point at its edge** (Mac and Windows), not just when you point at the island.

**Better**
- **The island closes sooner when you move away**: it waits 0.2 seconds instead of 0.4.

### Also in 2.19.3: the Mac version keeps its permissions from now on
**Better**
- **Mac: signed with Cat Key's own certificate.** This is the first Mac version signed the same way every time, so macOS knows every update after it is still Cat Key and keeps what you allowed. After this update, allow Cat Key's permissions one last time (Settings › Permissions in Cat Key shows which ones); from then on, updates leave them alone.

### Also in 2.19.2: drops on the island in admin mode, and Mac permissions that stay
**Fixed**
- **Dropping files on the island works on Windows when Cat Key runs as administrator** (admin mode). Windows lets no ordinary drag-and-drop reach an app that runs as administrator, so the island (and the Cat Taskbar) now take dropped files the older way Windows still allows then. Files and pictures come through; dragged text and links need admin mode off.
- **Check for updates finds a new version on the first click.** The check always asks GitHub for the newest note, never a stored copy, and tries once more if the network stumbles.

**Better**
- **Mac: permissions are getting ready to stay through updates.** The Mac versions after this one are signed with Cat Key's own certificate, so macOS knows each update is still Cat Key and keeps what you allowed (once more after the first signed one, then never again). The Permissions page says which kind your copy is.
- **Mac: one question at the start, not three.** Cat Key asks only for Accessibility, the one it needs. Input Monitoring and the others are on the Permissions page, asked for when you want them.

### Also in 2.19.1: smooth recordings, and Draw on a part of the screen
**Better**
- **Recordings are smooth now** (Windows): 30 frames a second instead of 8, at your screen's own size, sharp while things move, and timed by the clock, so a busy moment never makes the video run fast. The graphics card's video encoder does the work when your PC has one.
- **Draw: Screen or Area.** The Draw card has the two buttons too: Area lets you drag out a part of the screen, dims the rest, and keeps only that part when you save.

**Fixed**
- **Stopping a recording takes one click.** The whole card is the Stop button while it records, and a second click just after it stops no longer starts a new recording.
- **The cat's paws no longer show up in Alt+Tab** (Windows). When Windows drops the mark that keeps them out of it, they get it back straight away.
- **The Cat Taskbar's tooltips no longer show leftovers of a closed menu**: the bar now redraws a spot after it's let back in, not before.

### Also in 2.19.0: Drift, and your notifications on the island
**New**
- **Drift: any window as a bubble.** Click the three little dots at the top of a window (or press the keys you give it) and the window flies into a black glass bubble with its app's icon, in your cat's colour, floating on your screen. Drag it and it swims after the pointer on a soft spring; throw it and it glides on, slowing down as if in water, and bounces softly off the edges. Click it and the window flies back out. Size, how solid the bubbles are, the dots and your keys are in Settings › Drift. Quitting Cat Key brings every window back. (On a Mac, the whole app tucks away, the only way macOS allows.)
- **Notifications on the island.** A new tab with what your apps told you, newest first and grouped by app: click one to open its app, clear one or all. New ones pop up on the island as they come. (Windows: read from Windows' own list. Mac: once Cat Key has Full Disk Access.) Tip: turn on Do not disturb in Windows and they show only on the island.
- **Crop in the editor.** The new crop tool: drag the part to keep, then Crop (or Enter). Your drawings move with the picture, and Undo puts it back.
- **Screen or Area, right on the card.** Screenshot and Record each have two small buttons inside them: Screen or Area. Each takes it straight away, and the card remembers your pick. The CatGPT app has the same.
- **Cat Finder and CatGPT in the app switcher and on the Cat Taskbar**, like any app: switch to them, close them, pin them.

**Better**
- **The ambience rings are volume dials.** Each ring is that sound's own volume: drag round it to turn it (the number shows while you do), or scroll on it. A tap still switches the sound on and off, and playing sounds breathe.

**Fixed**
- **The volume bar now shows on the island over maximized windows** (the slim strip was hiding it), and so do the island's other notes.
- **The Cat Taskbar no longer shows bits of a closed menu** inside a tooltip (the tray menu's leftovers). Parts of the bar's window are now drawn empty before they're cut away.

### Also in 2.18.2
**Changed**
- Cat Key's maker is now **Obsessionist**: [X @itsObsessionist](https://x.com/itsObsessionist) · [GitHub @itsObsessionist](https://github.com/itsObsessionist). The app's Support Me and About pages, the website and GitHub all say so, with the new links.
- The website moved with the name: **[itsobsessionist.github.io/CatKey](https://itsobsessionist.github.io/CatKey/)**. Every link to it is fixed.
- Updates, the pack store and the leaderboard now come from the repo's new address (the old one still forwards).
- Ko-fi moved too: **[ko-fi.com/obsessionist](https://ko-fi.com/obsessionist)** (CryptoCoffee stays the same).

### Also in 2.18.0
**New**
- **The island's control centre, rebuilt.** Two tall sliders (brightness and volume; the microphone where your screen has no brightness to set), then tiles for Wi-Fi, Bluetooth, Sound, Microphone, Night light and Focus. Tap Wi-Fi, Bluetooth or the microphone to switch them on or off; the arrow opens a list:
  - **Play sound on**: every speaker, headset and screen. Pick one and everything plays there (Windows and Mac).
  - **Listen with**: every microphone, the same way, and a tap mutes the one in use.
  - **Wi-Fi**: networks nearby with their signal. A saved network joins in one click; a new one opens Windows' own list for its password. (macOS keeps its list to itself, so the Mac shows the network you're on and Wi-Fi on or off.)
  - **Bluetooth devices**: what's paired and what's connected (Windows).
- Device names read properly: "HyperX Cloud III" with "Headphones" under it, instead of one long cut-off line.

**Changed**
- **Windows: the Cat Taskbar's network and sound icon opens Windows' own quick settings**, like Windows' taskbar does. Right-click it for the island's control centre.

**Fixed**
- **Windows: the volume keys always show on the island.** Two things sent them to Windows' own box: keyboard software (and some knobs and headsets) that types the volume keys itself, and a slow check that made Windows skip Cat Key for a moment. Both are fixed.

### Also in 2.17.0
**New**
- **Windows: the volume keys show on the island.** Volume up, down and mute change the volume and show a bar on the island in your cat's colour, and Windows' own volume box stays away (no doubles). While the island is hidden for a game or a film, Windows shows its box as usual. Switch it off in Cat Island settings if you prefer Windows' box.

**Fixed**
- **Windows' own Start no longer opens in place of Cat Start.** If it ever opens by itself (a Windows key pressed over a window running as administrator, or a click that lands on Windows' hidden taskbar), Cat Key closes it at once and opens Cat Start instead. Win+S and Cat Start's own Windows Start button still open Windows' menus as asked.

### Also in 2.16.2
**Fixed**
- **Windows: you can always type on the island.** CatGPT's "Ask about it" box, the web address box and notes sometimes ignored the keyboard until Cat Key was restarted. Clicking any of them now gives the island the keyboard while you type, and gives it back to your app when you're done. The island also stays open while you're typing, even if the pointer wanders off.

### Also in 2.16.1
**New**
- **What's new** in About: every version of Cat Key, newest first, one tap to open each. After an update, Cat Key tells you once what changed.
- **Cat Start's eyes are proper cat eyes.** Round pupils that grow big when you point at something, go thin while you type, and glance left and right when you rest. On Windows and Mac.

### Also in 2.16.0
**New**
- **Cat Start searches Windows itself.** Type "control panel", "device manager", "uninstall", "wifi", "drivers" or "env" and it finds the right page: every Settings page, the classic Control Panel items, and tools like Command Prompt, Registry Editor, Services and Disk Management. On a Mac it finds System Settings' pages, Activity Monitor and Terminal.
- **Cat Start searches your files.** The files you opened lately show up straight away, then matches from the rest of your folders a moment later.
- **One click to the system.** Under the search box: Settings, Control Panel, File Explorer, Task Manager, and **Windows Start**, which opens Windows' own Start menu for anything Cat Start doesn't have yet. (On a Mac: System Settings, Finder, Activity Monitor and Terminal.)

**Fixed**
- Hovering a tray icon on the Cat Taskbar showed its name cut off at the edge. The whole name and status now show, every line, and always fully on screen.

### Also in 2.15.3
**Better**
- The **Support Me** button at the top of the sidebar no longer squeezes its words onto two lines: **Support Me** stands on its own, with **by Masterfully** neatly underneath and the heart in its own circle.

### Also in 2.15.2
**Better**
- The heart button at the top and the one in the sidebar now say **Support Me**, and so does the page they open.

### Also in 2.15.1
**New**
- **CatGPT on the Cat Dock and the Cat Taskbar opens the CatGPT app** (Cat Terminal, chats and what you made) straight away, without opening the island. Right-click it for CatGPT on the island.
- Mac: **Quit and reopen Cat Key**, a big button on the Permissions page and on the card that helps you allow Cat Key: macOS often only counts a permission you switched on once the app starts again.

**Better**
- The island's CatGPT card has room to breathe: even spacing, All / Copy / Clear in one row, and the bottom row off the edge.
- In the CatGPT app, the look button (colours, font, size) shows only with the terminals, the only place it changes.

### Also in 2.15.0
**New**
- **Area**: tick it and a screenshot or a recording takes just the part of the screen you drag around (the screen dims, you drag, let go; Esc calls it off). On the island, in the CatGPT app, on the CatGPT page and the wheel.
- **Edit a capture**: the pencil on a screenshot, drawing or recording opens it to draw and write on it (and trim a video).
- **Notes in the holder**: the **Aa+** tile (or **Note** in the CatGPT app) adds words of your own. A note shows its headline; click it and it opens to read and edit, and goes away (keeping what you wrote) when you move off it. Pick it like a picture and it goes with your send.
- **Copy**: copy the ones you picked and paste them anywhere: pictures and files as files, notes as words. On the island's CatGPT, in the CatGPT app, and on **the shelf** (click things on the shelf to pick them, then **Copy**).
- **Connect it first**: sending to an AI whose app isn't on this computer (and isn't set to the web) says so, with **Get the app** or **Use it on the web**. If the AI doesn't take the message (most often: not signed in), it says that too, with **Open it to sign in** and **Send again**. Every AI is in the menu, the ones still to set up marked "Connect it".
- **Support**: your tips first, then **Masterfully** to follow (X first), then **Cat Key's own pages** (on the way).

### Also in 2.14.2

**Fixed**
- Windows: **opening the CatGPT app froze Cat Key** (and made the PC lag until it was ended in Task Manager). Its window now opens the way Cat Finder's does, and the release check opens it and makes sure every page still answers before anything goes out.
- **CatGPT on the Cat Taskbar opens the island's CatGPT** whenever the island is on screen; the app opens when the island is off or out of sight (and on a right-click).
- Windows: when Explorer keeps knocking the live wallpaper or the taskbar's room out (while it starts over, say), Cat Key tries again less and less often instead of every two seconds, so it can't slow the PC down.

**New**
- **Wa Wa Wa sits right beside Khalid** in the cats on your profile, near the front.

### Also in 2.14.1
**New**
- **All 42 cats have their own painting now**, each one from its meme: Kuro swinging on the moon, Tora with a tiger for a shadow, Salad not impressed by the salad, Judge in his wig, Burrito wrapped up by the fire, Get In with the door open, and 26 more. With **Follows your cat** (or Sync wallpaper on your Profile) your wallpaper changes with your cat, and every cat's painting is in the list in the order the cats line up, with the four superhero ones at the end.
- On the website, every cat brings its own painting behind it, and the wallpaper section shows them all in the same order.

### Also in 2.14.0
**New**
- **The CatGPT app**, in its own window (like Cat Finder), on Windows and Mac. Open it from the CatGPT page, right-click CatGPT on the Cat Dock, or give it keys of its own.
  - **Terminals, made for reading.** Your own shell (zsh on a Mac, PowerShell on Windows, or the one you pick), with your tools, your PATH and your history. Soft colours that stay readable, Geist Mono or your system's font, the size, line spacing and cursor you like, four looks (Cat, Midnight, Ember, Paper). Links open with a click; drop files on it to type their paths.
  - **A sidebar of terminals**, grouped by folder, each with what it's doing (working, waiting, ended). Rename one with a double-click; restart or close it from the bar or a right-click. They keep running while the window is shut, and everything they printed is still there when it comes back.
  - **Claude Code and Codex in one click**, each in its own terminal, with a sign when they're working.
  - **What you made**: every screenshot, drawing, recording, note and file, in one place. Pick the ones to send (or none, and send just your words) to a new Claude, ChatGPT or Gemini chat, or the one that's open.
  - **Chats & AI apps**: the AI apps open right now (click to go to one), a new chat, the one that's open and your recent chats for each, and the agents running in your terminals.
  - Keys: **⌘T** a new terminal, **⌘W** closes it, **⌘K** clears it, **⌘1…9** and **⌘[ ⌘]** move between them (on Windows **Ctrl+Shift+T / W / K**, **Ctrl+Tab**; **Ctrl+C** copies when something is picked, **Ctrl+V** pastes).
  - **Cat Finder: Open a terminal here** (right-click a folder, a file or the empty space).
- **CatGPT on the island: you choose what goes.** Click the things you want to send (what you just made is picked for you); **All** or **None**; type and send, or send without typing. Nothing picked sends just a screenshot, as before. An eye on each one opens it to look at.
- **Clear** tidies the island's strip only: everything stays in the CatGPT app.
- The wallpapers on the website start with each cat's own painting, in the order the cats line up, with the big superhero paintings at the end (the same order in the app).

### Also in 2.13.6
**Fixed**
- Mac: **the settings pages open again** (App Switcher, Cat Island, Widgets and the rest). One row on the Cat Dock page (the keys that open Cat Start) tripped, and that stopped every settings page from opening. If a page ever trips again, it says so instead of leaving you stuck.

### Also in 2.13.5
**New**
- **Coming soon**: the paw pad now has ten keys, each with a little screen showing what it opens (your apps, and CatGPT on its own key), and the cat-tail ring is a slim titanium band with the tail running round the outside, flush. New concept renders of both; the old desk-cat concept is gone (the paw pad takes its place).

### Also in 2.13.4
**Fixed**
- **Updating takes one click.** The window now says how it's going (downloading, unpacking, opening the new version), and another click while it works just waits instead of failing and asking you to click again.
- Mac: **macOS's permission questions come to the front**, also the one Cat Key asks when it opens after an update (or a recording's Screen Recording question), instead of hiding behind Cat Key's window. System Settings only opens when no question came up.
- Mac: if an update can't put the new version in place, the Cat Key that opens tells you why (App Management), instead of nothing happening.

### Also in 2.13.3
**New**
- **Cat Finder: columns**, like the Finder's. Click a folder and it opens in the next column; ← and → walk them; the review pane beside it shows what you picked (Alt+P hides it).
- **Cat Finder: go to any path** with **⇧⌘G** (Mac) or **Ctrl+Shift+G** (Windows). Paste a path, or start typing one and the names come up (Tab finishes one); type part of a name and it finds the file under your home folder.
- **Cat Finder: drag files out** into any app, as real files: a chat in ChatGPT or Claude, an editor, a folder, the desktop. Drop files from other apps into Cat Finder and they're copied in; drop a folder on the side and it's pinned.
- **Cat Finder: little key hints** on Cut, Copy, Paste, Rename and Delete. On a Mac it uses the Finder's own keys: Return renames, ⌘↓ opens, ⌘↑ goes up.
- **The app switcher: a key of your own for any app.** Click the little key on its row and press a letter or a number; it's that app's, for good (pressed when the app isn't open, it opens it). The rest are numbered 1 to 0, then A, B, C…, skipping the ones you gave out.
- **The paw in the corner takes a bow** when you rest on it, and shows its red toe beans.
- **Cat Start and Cat Finder show the keys that open them**, or a button to give them some. Cat Finder can now be opened by a shortcut of its own.
- **Coming soon**, in the app and on the website: the cat-tail ring and the paw pad. And a **Showcase** on the website: the same afternoon in After Effects, Blender, Unreal Engine and Premiere Pro, the long way and the short way, with the research on how much time switching and hunting costs.

**Fixed**
- **The to-do widget no longer grows**: five lines, then it scrolls. A long to-do stays on one line; the arrow beside it shows all of it, with Copy.
- Mac: **Show Desktop puts Cat Key's own windows away too** (the app, Cat Finder), and brings them back with the rest.
- Mac: **macOS's own permission question comes first and stays in front**, instead of hiding behind System Settings. The card beside System Settings now shows where the **+** is.
- Mac: **Allow Microphone puts Cat Key in the Microphone list** (macOS only lists apps that have asked).
- Mac: **Files & Folders is now Full Disk Access (optional)**: with it, Cat Finder stops asking for each protected place; without it, macOS asks once for each.
- The Cat Dock's nose (Cat Start) is a soft cat-nose pink, mixed with your cat's colour.
